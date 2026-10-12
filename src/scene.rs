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
