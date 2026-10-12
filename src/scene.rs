use crate::{Hit, PointLight, Ray, Shape};
use glam::Vec3;

/// Trait objects allow different concrete shapes in one collection.
#[derive(Default)]
pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<PointLight>,
    /// Small constant fill; not a simulation of indirect illumination.
    pub ambient: Vec3,
    pub background: Vec3,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    /// A finite shadow segment: objects beyond the light cannot block it.
    pub fn is_shadowed(&self, hit: &Hit, light_position: Vec3) -> bool {
        // Our scenes use world units near one. Offset avoids self-intersection
        // caused by rounding a surface hit back into the same shape.
        const BIAS: f32 = 1e-4;
        let origin = hit.point + BIAS * hit.normal;
        let to_light = light_position - origin;
        let distance = to_light.length();
        if distance <= BIAS {
            return false;
        }
        let ray = Ray::new(origin, to_light / distance);
        self.shapes
            .iter()
            .any(|shape| shape.hit(&ray, 0.0, distance - BIAS).is_some())
    }

    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest = t_max;
        let mut result = None;
        for shape in &self.shapes {
            if let Some(hit) = shape.hit(ray, t_min, closest) {
                closest = hit.t;
                result = Some(hit);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Material, Plane, Sphere};
    use glam::{Mat4, Vec3};

    #[test]
    fn mixed_scene_returns_nearest_material_in_either_order() {
        for reverse in [false, true] {
            let mut scene = Scene::new();
            scene.add(Plane::new(Mat4::IDENTITY, Material::lambert(Vec3::Y)));
            scene.add(Sphere::with_transform(
                Mat4::from_translation(Vec3::Y),
                Material::lambert(Vec3::X),
            ));
            if reverse {
                scene.shapes.reverse();
            }
            let hit = scene
                .hit(&Ray::new(4.0 * Vec3::Y, -Vec3::Y), 0.0, f32::INFINITY)
                .unwrap();
            assert_eq!(hit.t, 2.0);
            assert_eq!(hit.material.diffuse, Vec3::X);
        }
    }

    #[test]
    fn empty_scene_misses() {
        assert!(
            Scene::new()
                .hit(&Ray::new(Vec3::ZERO, Vec3::Z), 0.0, f32::INFINITY)
                .is_none()
        );
    }
}

#[cfg(test)]
mod shadow_tests {
    use super::*;
    use crate::{Material, Plane, Sphere};
    use glam::Mat4;

    fn surface() -> Hit {
        Plane::new(Mat4::IDENTITY, Material::lambert(Vec3::ONE))
            .hit(&Ray::new(Vec3::Y, -Vec3::Y), 0.0, 10.0)
            .unwrap()
    }

    #[test]
    fn blocker_between_surface_and_light_casts_shadow() {
        let mut scene = Scene::new();
        scene.add(Sphere::new(2.0 * Vec3::Y, 0.5, [255; 3]));
        assert!(scene.is_shadowed(&surface(), 4.0 * Vec3::Y));
    }

    #[test]
    fn object_beyond_light_does_not_cast_shadow() {
        let mut scene = Scene::new();
        scene.add(Sphere::new(6.0 * Vec3::Y, 0.5, [255; 3]));
        assert!(!scene.is_shadowed(&surface(), 4.0 * Vec3::Y));
    }

    #[test]
    fn surface_does_not_shadow_itself() {
        let mut scene = Scene::new();
        scene.add(Plane::new(Mat4::IDENTITY, Material::lambert(Vec3::ONE)));
        assert!(!scene.is_shadowed(&surface(), Vec3::new(2.0, 4.0, 0.0)));
        let sphere = Sphere::new(Vec3::ZERO, 1.0, [255; 3]);
        let hit = sphere
            .hit(&Ray::new(3.0 * Vec3::Y, -Vec3::Y), 0.0, 10.0)
            .unwrap();
        scene.add(sphere);
        assert!(!scene.is_shadowed(&hit, Vec3::new(2.0, 4.0, 0.0)));
    }

    #[test]
    fn transformed_plane_can_cast_shadow() {
        let mut scene = Scene::new();
        scene.add(Plane::new(
            Mat4::from_translation(2.0 * Vec3::Y),
            Material::lambert(Vec3::ONE),
        ));
        assert!(scene.is_shadowed(&surface(), 4.0 * Vec3::Y));
    }
}
