use crate::{Hit, Material, Ray, Shape, ShapeData};
use glam::{Mat4, Vec3};

/// Infinite local plane y = 0, with outward normal +Y.
#[derive(Debug, Clone, Copy)]
pub struct Plane {
    data: ShapeData,
}

impl Plane {
    pub fn new(transform: Mat4, material: Material) -> Self {
        Self {
            data: ShapeData::new(transform, material),
        }
    }
}

impl Shape for Plane {
    fn data(&self) -> &ShapeData {
        &self.data
    }

    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let local = self.data.transform.local_ray(ray);
        let denominator = local.direction().y;
        // Relative tolerance also supports non-unit ray directions.
        if denominator.abs() <= 1e-7 * local.direction().length() {
            return None;
        }
        let t = -local.origin().y / denominator;
        if !t.is_finite() || t < 0.0 || t < t_min || t > t_max {
            return None;
        }
        Some(self.data.hit_record(ray, t, Vec3::Y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn matte() -> Material {
        Material::lambert(Vec3::ONE)
    }

    #[test]
    fn downward_ray_hits_ground() {
        let plane = Plane::new(Mat4::IDENTITY, matte());
        let hit = plane
            .hit(
                &Ray::new(Vec3::new(2.0, 3.0, 4.0), -2.0 * Vec3::Y),
                0.0,
                10.0,
            )
            .unwrap();
        assert_eq!(hit.t, 1.5);
        assert_eq!(hit.point, Vec3::new(2.0, 0.0, 4.0));
        assert_eq!(hit.normal, Vec3::Y);
        assert!(hit.front_face);
    }

    #[test]
    fn parallel_behind_and_outside_interval_miss() {
        let plane = Plane::new(Mat4::IDENTITY, matte());
        for d in [Vec3::X, Vec3::Y, Vec3::ZERO] {
            assert!(plane.hit(&Ray::new(Vec3::Y, d), 0.0, 10.0).is_none());
        }
        assert!(plane.hit(&Ray::new(Vec3::Y, -Vec3::Y), 0.0, 0.5).is_none());
    }

    #[test]
    fn rotation_and_translation_transform_plane_and_normal() {
        let plane = Plane::new(
            Mat4::from_translation(Vec3::new(0.0, 0.0, -3.0))
                * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2),
            matte(),
        );
        let hit = plane
            .hit(&Ray::new(Vec3::ZERO, -Vec3::Z), 0.0, 10.0)
            .unwrap();
        assert!(hit.point.abs_diff_eq(-3.0 * Vec3::Z, 1e-5));
        assert!(hit.normal.abs_diff_eq(Vec3::Z, 1e-5));
    }

    #[test]
    fn underside_normal_faces_incident_ray() {
        let hit = Plane::new(Mat4::IDENTITY, matte())
            .hit(&Ray::new(-Vec3::Y, Vec3::Y), 0.0, 10.0)
            .unwrap();
        assert!(!hit.front_face);
        assert_eq!(hit.normal, -Vec3::Y);
    }
}
