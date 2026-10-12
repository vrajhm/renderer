use glam::Vec3;

/// RGB reflectance in linear color space, plus the Blinn-Phong exponent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
}

impl Material {
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        assert!(diffuse.is_finite() && diffuse.min_element() >= 0.0);
        assert!(specular.is_finite() && specular.min_element() >= 0.0);
        assert!(shininess.is_finite() && shininess > 0.0);
        Self {
            diffuse,
            specular,
            shininess,
        }
    }

    /// Zero specular reflectance reduces Blinn-Phong to Lambert diffuse shading.
    pub fn lambert(diffuse: Vec3) -> Self {
        Self::new(diffuse, Vec3::ZERO, 1.0)
    }
}

/// Blinn-Phong direct illumination in linear RGB. View points toward the eye.
/// Lambert is the same equation with material.specular = Vec3::ZERO.
pub fn shade_pixel(hit: &crate::Hit, view: Vec3, scene: &crate::Scene) -> Vec3 {
    let view = view.normalize_or_zero();
    let mut color = scene.ambient * hit.material.diffuse;
    for light in &scene.lights {
        let to_light = light.position - hit.point;
        let distance_squared = to_light.length_squared();
        if distance_squared <= 1e-12 {
            continue;
        }
        let light_direction = to_light / distance_squared.sqrt();
        let cosine = hit.normal.dot(light_direction).max(0.0);
        if cosine <= 0.0 || scene.is_shadowed(hit, light.position) {
            continue;
        }
        let half_vector = (light_direction + view).normalize_or_zero();
        let specular = hit
            .normal
            .dot(half_vector)
            .max(0.0)
            .powf(hit.material.shininess);
        color += light.intensity / distance_squared
            * (hit.material.diffuse * cosine + hit.material.specular * specular);
    }
    color
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Hit, PointLight, Scene};

    fn surface(material: Material) -> Hit {
        Hit {
            t: 1.0,
            point: Vec3::ZERO,
            normal: Vec3::Y,
            front_face: true,
            material,
        }
    }

    fn lit_scene(position: Vec3) -> Scene {
        let mut scene = Scene::new();
        scene.lights.push(PointLight::new(position, Vec3::ONE));
        scene
    }

    #[test]
    fn lambert_matches_cosine_and_inverse_square_falloff() {
        let hit = surface(Material::lambert(Vec3::new(0.8, 0.4, 0.2)));
        let color = shade_pixel(&hit, Vec3::Y, &lit_scene(2.0 * Vec3::Y));
        assert!(color.abs_diff_eq(Vec3::new(0.2, 0.1, 0.05), 1e-6));
        let angled = shade_pixel(&hit, Vec3::Y, &lit_scene(Vec3::new(0.0, 1.0, 1.0)));
        assert!(angled.abs_diff_eq(hit.material.diffuse * (0.5 / 2.0_f32.sqrt()), 1e-6));
    }

    #[test]
    fn aligned_half_vector_adds_specular_color() {
        let hit = surface(Material::new(Vec3::splat(0.2), Vec3::splat(0.5), 32.0));
        assert!(
            shade_pixel(&hit, Vec3::Y, &lit_scene(Vec3::Y)).abs_diff_eq(Vec3::splat(0.7), 1e-6)
        );
    }

    #[test]
    fn larger_exponent_narrows_highlight() {
        let scene = lit_scene(Vec3::new(0.0, 1.0, 1.0));
        let broad = surface(Material::new(Vec3::ZERO, Vec3::ONE, 4.0));
        let tight = surface(Material::new(Vec3::ZERO, Vec3::ONE, 128.0));
        assert!(shade_pixel(&broad, Vec3::Y, &scene).x > shade_pixel(&tight, Vec3::Y, &scene).x);
    }

    #[test]
    fn lights_behind_surface_do_not_add_diffuse_or_specular() {
        let hit = surface(Material::new(Vec3::ONE, Vec3::ONE, 8.0));
        assert_eq!(shade_pixel(&hit, Vec3::Y, &lit_scene(-Vec3::Y)), Vec3::ZERO);
    }

    #[test]
    fn two_lights_add_independently() {
        let hit = surface(Material::lambert(Vec3::ONE));
        let mut scene = lit_scene(Vec3::Y);
        scene
            .lights
            .push(PointLight::new(2.0 * Vec3::Y, Vec3::new(0.0, 4.0, 0.0)));
        assert_eq!(shade_pixel(&hit, Vec3::Y, &scene), Vec3::new(1.0, 2.0, 1.0));
    }
}

#[cfg(test)]
mod shadow_tests {
    use super::*;
    use crate::{Hit, PointLight, Scene, Sphere};

    #[test]
    fn shadow_removes_only_blocked_light_and_preserves_ambient() {
        let material = Material::lambert(Vec3::ONE);
        let hit = Hit {
            t: 1.0,
            point: Vec3::ZERO,
            normal: Vec3::Y,
            front_face: true,
            material,
        };
        let mut scene = Scene::new();
        scene.ambient = Vec3::splat(0.05);
        scene
            .lights
            .push(PointLight::new(4.0 * Vec3::Y, Vec3::new(16.0, 0.0, 0.0)));
        scene.lights.push(PointLight::new(
            Vec3::new(4.0, 4.0, 0.0),
            Vec3::new(0.0, 32.0, 0.0),
        ));
        let unblocked = shade_pixel(&hit, Vec3::Y, &scene);
        scene.add(Sphere::new(2.0 * Vec3::Y, 0.5, [255; 3]));
        let shadowed = shade_pixel(&hit, Vec3::Y, &scene);
        assert!((shadowed.x - 0.05).abs() < 1e-6);
        assert!((shadowed.y - unblocked.y).abs() < 1e-6);
        assert!((shadowed.z - 0.05).abs() < 1e-6);
        assert!(unblocked.x > shadowed.x);
    }
}
