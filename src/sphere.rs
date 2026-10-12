pub use crate::shape::Hit;
use crate::{Material, Ray, Shape, ShapeData};
use glam::{Mat4, Vec3};

/// Unit sphere in object space; the transform supplies position and scale.
#[derive(Debug, Clone, Copy)]
pub struct Sphere {
    data: ShapeData,
    color: [u8; 3],
}

impl Sphere {
    /// Stage 1 constructor retained for the flat-color demo.
    pub fn new(center: Vec3, radius: f32, color: [u8; 3]) -> Self {
        assert!(center.is_finite());
        assert!(
            radius.is_finite() && radius > 0.0,
            "radius must be positive and finite"
        );
        let material = Material::lambert(Vec3::from_array(color.map(|c| c as f32 / 255.0)));
        let mut sphere = Self::with_transform(
            Mat4::from_translation(center) * Mat4::from_scale(Vec3::splat(radius)),
            material,
        );
        sphere.color = color;
        sphere
    }

    pub fn with_transform(transform: Mat4, material: Material) -> Self {
        Self {
            data: ShapeData::new(transform, material),
            color: material
                .diffuse
                .to_array()
                .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8),
        }
    }

    pub fn color(&self) -> [u8; 3] {
        self.color
    }

    pub fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        self.hit(ray, t_min, t_max)
    }
}

impl Shape for Sphere {
    fn data(&self) -> &ShapeData {
        &self.data
    }

    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let local = self.data.transform.local_ray(ray);
        let offset = local.origin();
        let a = local.direction().length_squared();
        if !a.is_finite() || a <= 0.0 {
            return None;
        }
        let half_b = offset.dot(local.direction());
        let c = offset.length_squared() - 1.0;
        let discriminant = half_b * half_b - a * c;
        if !discriminant.is_finite() || discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        for t in [(-half_b - root) / a, (-half_b + root) / a] {
            if t.is_finite() && t >= 0.0 && t >= t_min && t <= t_max {
                return Some(self.data.hit_record(ray, t, local.at(t)));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sphere() -> Sphere {
        Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, [255, 0, 0])
    }

    #[test]
    fn nearest_hit_has_correct_parameter_and_point() {
        let hit = sphere()
            .intersect(&Ray::new(Vec3::ZERO, -Vec3::Z), 0.0, f32::INFINITY)
            .unwrap();
        assert_eq!(hit.t, 4.0);
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -4.0));
    }

    #[test]
    fn non_unit_direction_changes_parameter_not_hit_point() {
        let hit = sphere()
            .intersect(&Ray::new(Vec3::ZERO, -2.0 * Vec3::Z), 0.0, f32::INFINITY)
            .unwrap();
        assert_eq!(hit.t, 2.0);
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -4.0));
    }

    #[test]
    fn ray_inside_sphere_finds_exit() {
        let hit = sphere()
            .intersect(
                &Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::X),
                0.0,
                f32::INFINITY,
            )
            .unwrap();
        assert_eq!(hit.t, 1.0);
        assert_eq!(hit.point, Vec3::new(1.0, 0.0, -5.0));
    }

    #[test]
    fn tangent_is_a_hit() {
        let hit = sphere()
            .intersect(&Ray::new(Vec3::X, -Vec3::Z), 0.0, f32::INFINITY)
            .unwrap();
        assert_eq!(hit.point, Vec3::new(1.0, 0.0, -5.0));
    }

    #[test]
    fn misses_and_hits_behind_eye_are_rejected() {
        for direction in [Vec3::X, Vec3::Z, Vec3::ZERO] {
            assert!(
                sphere()
                    .intersect(&Ray::new(Vec3::ZERO, direction), 0.0, f32::INFINITY)
                    .is_none()
            );
        }
    }

    #[test]
    fn interval_can_exclude_near_root_or_both_roots() {
        let ray = Ray::new(Vec3::ZERO, -Vec3::Z);
        assert_eq!(sphere().intersect(&ray, 5.0, 7.0).unwrap().t, 6.0);
        assert!(sphere().intersect(&ray, 0.0, 3.0).is_none());
        assert!(sphere().intersect(&ray, 7.0, 8.0).is_none());
    }

    #[test]
    #[should_panic(expected = "radius must be positive")]
    fn rejects_zero_radius() {
        Sphere::new(Vec3::ZERO, 0.0, [0; 3]);
    }
}

#[cfg(test)]
mod transform_tests {
    use super::*;

    #[test]
    fn nonuniform_scale_preserves_world_parameter_and_normal() {
        let sphere = Sphere::with_transform(
            Mat4::from_scale(Vec3::new(2.0, 1.0, 1.0)),
            Material::lambert(Vec3::ONE),
        );
        let hit = sphere
            .hit(&Ray::new(Vec3::new(3.0, 0.6, 0.0), -Vec3::X), 0.0, 10.0)
            .unwrap();
        assert!((hit.t - 1.4).abs() < 1e-5);
        assert!(hit.point.abs_diff_eq(Vec3::new(1.6, 0.6, 0.0), 1e-5));
        assert!(
            hit.normal
                .abs_diff_eq(Vec3::new(0.4, 0.6, 0.0).normalize(), 1e-5)
        );
    }

    #[test]
    fn inside_hit_flips_normal_and_marks_back_face() {
        let sphere = Sphere::with_transform(Mat4::IDENTITY, Material::lambert(Vec3::ONE));
        let hit = sphere
            .hit(&Ray::new(Vec3::ZERO, Vec3::X), 0.0, 10.0)
            .unwrap();
        assert!(!hit.front_face);
        assert_eq!(hit.normal, -Vec3::X);
    }
}
