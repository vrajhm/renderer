//! Five submission scenes. Positions use world units; colors are linear RGB.
use crate::{Camera, Material, Plane, PointLight, Scene, Sphere};
use glam::{Mat4, Vec3};

pub struct Demo {
    pub name: &'static str,
    pub camera: Camera,
    pub scene: Scene,
}

fn studio(lambert: bool) -> Scene {
    let mut scene = Scene::new();
    scene.ambient = Vec3::splat(0.035);
    scene.background = Vec3::new(0.025, 0.035, 0.055);
    scene.add(Plane::new(
        Mat4::IDENTITY,
        Material::lambert(Vec3::new(0.24, 0.28, 0.34)),
    ));
    for (center, radius, color) in [
        (
            Vec3::new(-2.6, 0.95, 0.35),
            0.95,
            Vec3::new(0.65, 0.12, 0.065),
        ),
        (
            Vec3::new(-0.9, 0.85, -0.95),
            0.85,
            Vec3::new(0.035, 0.32, 0.46),
        ),
        (
            Vec3::new(0.95, 1.05, 0.35),
            1.05,
            Vec3::new(0.65, 0.49, 0.24),
        ),
        (Vec3::new(2.7, 0.8, -0.95), 0.8, Vec3::new(0.065, 0.4, 0.22)),
    ] {
        let material = if lambert {
            Material::lambert(color)
        } else {
            Material::new(color, Vec3::splat(0.5), 64.0)
        };
        scene.add(Sphere::with_transform(
            Mat4::from_translation(center) * Mat4::from_scale(Vec3::splat(radius)),
            material,
        ));
    }
    scene.lights = vec![
        PointLight::new(Vec3::new(-3.0, 7.0, 5.0), Vec3::new(95.0, 85.0, 72.0)),
        PointLight::new(Vec3::new(5.0, 4.0, -3.0), Vec3::new(25.0, 34.0, 48.0)),
    ];
    scene
}

fn shininess_scene() -> Scene {
    let mut scene = Scene::new();
    scene.ambient = Vec3::splat(0.035);
    scene.background = scene.ambient * Vec3::new(0.22, 0.25, 0.3);
    scene.add(Plane::new(
        Mat4::IDENTITY,
        Material::lambert(Vec3::new(0.22, 0.25, 0.3)),
    ));
    for (x, exponent) in [(-3.45, 8.0), (-1.15, 24.0), (1.15, 80.0), (3.45, 256.0)] {
        // Only the exponent differs: identical diffuse, specular, and radius.
        let material = Material::new(Vec3::new(0.035, 0.22, 0.42), Vec3::splat(0.65), exponent);
        scene.add(Sphere::with_transform(
            Mat4::from_translation(Vec3::new(x, 1.0, 0.0)),
            material,
        ));
    }
    scene.lights = vec![
        PointLight::new(Vec3::new(0.0, 6.0, 6.0), Vec3::splat(85.0)),
        PointLight::new(Vec3::new(0.0, 4.0, 8.0), Vec3::splat(18.0)),
    ];
    scene
}

pub fn demos(aspect: f32) -> Vec<Demo> {
    let camera = Camera::new(
        Vec3::new(4.0, 5.5, 12.0),
        Vec3::new(0.0, 0.6, -0.2),
        Vec3::Y,
        aspect,
        30.0,
    );
    let mut dramatic = studio(false);
    dramatic.ambient = Vec3::splat(0.012);
    dramatic.lights = vec![
        PointLight::new(Vec3::new(-4.0, 3.5, 3.0), Vec3::new(80.0, 29.0, 12.0)),
        PointLight::new(Vec3::new(4.0, 5.0, -3.0), Vec3::new(18.0, 55.0, 110.0)),
    ];
    let mut evening = studio(false);
    evening.ambient = Vec3::new(0.025, 0.03, 0.05);
    evening.lights = vec![
        PointLight::new(Vec3::new(-5.0, 3.0, 4.0), Vec3::new(78.0, 53.0, 28.0)),
        PointLight::new(Vec3::new(3.0, 6.0, -4.0), Vec3::new(19.0, 29.0, 52.0)),
    ];
    vec![
        Demo {
            name: "01_lambert",
            camera,
            scene: studio(true),
        },
        Demo {
            name: "02_blinn_phong",
            camera,
            scene: studio(false),
        },
        Demo {
            name: "03_warm_cool",
            camera,
            scene: dramatic,
        },
        Demo {
            name: "04_shininess",
            camera: Camera::new(
                Vec3::new(0.0, 4.1, 13.0),
                Vec3::new(0.0, 0.9, 0.0),
                Vec3::Y,
                aspect,
                39.0,
            ),
            scene: shininess_scene(),
        },
        Demo {
            name: "05_evening",
            camera: Camera::new(
                Vec3::new(-2.5, 6.0, 12.0),
                Vec3::new(0.0, 0.7, -0.2),
                Vec3::Y,
                aspect,
                32.0,
            ),
            scene: evening,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Ray, render::render};

    #[test]
    fn each_demo_has_ground_four_visible_spheres_and_two_lights() {
        for demo in demos(4.0 / 3.0) {
            assert_eq!(demo.scene.shapes.len(), 5);
            assert_eq!(demo.scene.lights.len(), 2);
            let mut visible = [0; 5];
            let mut shadowed = 0;
            for y in 0..96 {
                for x in 0..128 {
                    let ray = demo
                        .camera
                        .ray((x as f32 + 0.5) / 128.0, 1.0 - (y as f32 + 0.5) / 96.0);
                    let mut best = f32::INFINITY;
                    let mut index = None;
                    for (i, shape) in demo.scene.shapes.iter().enumerate() {
                        if let Some(hit) = shape.hit(&ray, 0.0, best) {
                            best = hit.t;
                            index = Some(i);
                        }
                    }
                    if let Some(i) = index {
                        visible[i] += 1;
                    }
                    if let Some(hit) = demo.scene.hit(&ray, 0.0, f32::INFINITY)
                        && demo
                            .scene
                            .lights
                            .iter()
                            .any(|light| demo.scene.is_shadowed(&hit, light.position))
                    {
                        shadowed += 1;
                    }
                }
            }
            assert!(
                visible.iter().all(|&n| n > 50),
                "{}: visibility {visible:?}",
                demo.name
            );
            assert!(shadowed > 50, "{} has no visible shadows", demo.name);
        }
    }

    #[test]
    fn shininess_scene_changes_only_exponent_between_spheres() {
        let scene = shininess_scene();
        let exponents = [8.0, 24.0, 80.0, 256.0];
        let first = scene.shapes[1].data().material;
        for (shape, expected) in scene.shapes[1..].iter().zip(exponents) {
            let material = shape.data().material;
            assert_eq!(material.diffuse, first.diffuse);
            assert_eq!(material.specular, first.specular);
            assert_eq!(material.shininess, expected);
        }
    }

    #[test]
    fn lambert_and_phong_share_geometry_and_lights_but_change_image() {
        let demos = demos(4.0 / 3.0);
        let matte = &demos[0];
        let glossy = &demos[1];
        for (a, b) in matte.scene.shapes.iter().zip(&glossy.scene.shapes) {
            assert_eq!(a.data().transform.matrix(), b.data().transform.matrix());
            assert_eq!(a.data().material.diffuse, b.data().material.diffuse);
            assert_eq!(a.data().material.specular, Vec3::ZERO);
        }
        let a = render(&matte.camera, &matte.scene, 64, 48, 1);
        let b = render(&glossy.camera, &glossy.scene, 64, 48, 1);
        let mut differences = 0;
        for y in 0..48 {
            for x in 0..64 {
                if a.get_pixel(x, y) != b.get_pixel(x, y) {
                    differences += 1;
                }
            }
        }
        assert!(differences > 10);
    }

    #[test]
    fn ground_supports_all_four_spheres() {
        let scene = studio(false);
        for shape in &scene.shapes[1..] {
            let center = shape.data().transform.matrix().transform_point3(Vec3::ZERO);
            let ray = Ray::new(center, -Vec3::Y);
            let hit = shape.hit(&ray, 0.0, f32::INFINITY).unwrap();
            assert!(hit.point.y.abs() < 1e-5);
        }
    }
}
