use std::fmt;

use glam::{Mat4, Vec3};

/// A parametric ray: `origin + t * direction`.
///
/// Direction is preserved as supplied, without normalization.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self { origin, direction }
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    /// Evaluates the ray at `t`, including negative values.
    /// `t` is a distance only when direction has unit length.
    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    /// Returns a transformed copy using an affine matrix (translation, rotation,
    /// scale, or shear). Perspective projection matrices are not supported.
    /// Direction is not normalized, preserving the ray's parameter `t`.
    pub fn transform(&self, matrix: Mat4) -> Self {
        Self::new(
            matrix.transform_point3(self.origin),
            matrix.transform_vector3(self.direction),
        )
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Ray {{ origin: ({}, {}, {}), direction: ({}, {}, {}) }}",
            self.origin.x,
            self.origin.y,
            self.origin.z,
            self.direction.x,
            self.direction.y,
            self.direction.z
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_vec_close(actual: Vec3, expected: Vec3) {
        assert!(
            actual.abs_diff_eq(expected, 1e-5),
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn identity_preserves_ray() {
        let ray = Ray::new(Vec3::new(1.0, -2.0, 3.0), Vec3::new(4.0, 5.0, -6.0));
        assert_eq!(ray.transform(Mat4::IDENTITY), ray);
    }

    #[test]
    fn nonuniform_scale_changes_origin_and_direction() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, -1.0, 4.0));
        let scaled = ray.transform(Mat4::from_scale(Vec3::new(2.0, 3.0, 4.0)));
        assert_eq!(scaled.origin(), Vec3::new(2.0, 6.0, 12.0));
        assert_eq!(scaled.direction(), Vec3::new(4.0, -3.0, 16.0));
    }

    #[test]
    fn rotation_turns_origin_and_direction() {
        let ray = Ray::new(Vec3::X, Vec3::Y);
        let rotated = ray.transform(Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2));
        assert_vec_close(rotated.origin(), Vec3::Y);
        assert_vec_close(rotated.direction(), -Vec3::X);
    }

    #[test]
    fn transforming_ray_preserves_point_parameter() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, -1.0, 4.0));
        let matrix = Mat4::from_translation(Vec3::new(5.0, -3.0, 2.0))
            * Mat4::from_rotation_z(0.7)
            * Mat4::from_scale(Vec3::new(2.0, 3.0, 4.0));
        for t in [-2.0, 0.0, 0.5, 3.0] {
            assert_vec_close(
                ray.transform(matrix).at(t),
                matrix.transform_point3(ray.at(t)),
            );
        }
    }

    #[test]
    fn constructor_and_accessors_preserve_inputs() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(0.0, 2.0, -4.0);
        let ray = Ray::new(origin, direction);
        assert_eq!(ray.origin(), origin);
        assert_eq!(ray.direction(), direction);
    }

    #[test]
    fn at_zero_returns_origin() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::Y);
        assert_eq!(ray.at(0.0), ray.origin());
    }

    #[test]
    fn at_positive_parameter_follows_direction() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, -4.0, 6.0));
        assert_eq!(ray.at(0.5), Vec3::new(2.0, 0.0, 6.0));
    }

    #[test]
    fn at_negative_parameter_goes_backwards() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, -4.0, 6.0));
        assert_eq!(ray.at(-1.0), Vec3::new(-1.0, 6.0, -3.0));
    }

    #[test]
    fn translation_moves_only_origin() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, -4.0, 6.0));
        let moved = ray.transform(Mat4::from_translation(Vec3::new(5.0, -2.0, 1.0)));
        assert_eq!(moved.origin(), Vec3::new(6.0, 0.0, 4.0));
        assert_eq!(moved.direction(), ray.direction());
        assert_eq!(ray.origin(), Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn display_includes_origin_and_direction() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, -1.0, 2.0));
        assert_eq!(
            ray.to_string(),
            "Ray { origin: (1, 2, 3), direction: (0, -1, 2) }"
        );
    }
}
