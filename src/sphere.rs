use glam::Vec3;

use crate::Ray;

#[derive(Debug, Clone, Copy)]
pub struct Sphere {
    center: Vec3,
    radius: f32,
    color: [u8; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
}

impl Sphere {
    /// Panics for a nonfinite center or a nonpositive/nonfinite radius.
    pub fn new(center: Vec3, radius: f32, color: [u8; 3]) -> Self {
        assert!(center.is_finite());
        assert!(
            radius.is_finite() && radius > 0.0,
            "radius must be positive and finite"
        );
        Self {
            center,
            radius,
            color,
        }
    }

    pub fn color(&self) -> [u8; 3] {
        self.color
    }

    /// Returns the closest forward hit in the inclusive interval [t_min, t_max].
    /// Supports non-unit ray directions. A zero direction has no intersection.
    pub fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        // Substituting o + t*d into |p - center|² = radius² gives
        // a*t² + 2*half_b*t + c = 0.
        let offset = ray.origin() - self.center;
        let a = ray.direction().length_squared();
        if !a.is_finite() || a <= 0.0 {
            return None;
        }
        let half_b = offset.dot(ray.direction());
        let c = offset.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if !discriminant.is_finite() || discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        for t in [(-half_b - root) / a, (-half_b + root) / a] {
            if t.is_finite() && t >= 0.0 && t >= t_min && t <= t_max {
                return Some(Hit {
                    t,
                    point: ray.at(t),
                });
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
