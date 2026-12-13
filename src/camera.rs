use glam::Vec3;

use crate::Ray;

/// Pinhole camera with a viewplane one unit in front of the eye.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    eye: Vec3,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    half_width: f32,
    half_height: f32,
}

impl Camera {
    /// `aspect` is width / height; `vertical_fov_degrees` is in (0, 180).
    ///
    /// Panics for nonfinite inputs, coincident eye/target, invalid aspect/FOV,
    /// or an up hint parallel to the viewing direction (or zero).
    pub fn new(
        eye: Vec3,
        target: Vec3,
        up_hint: Vec3,
        aspect: f32,
        vertical_fov_degrees: f32,
    ) -> Self {
        assert!(eye.is_finite() && target.is_finite() && up_hint.is_finite());
        assert!(aspect.is_finite() && aspect > 0.0);
        assert!(vertical_fov_degrees > 0.0 && vertical_fov_degrees < 180.0);
        let forward = (target - eye)
            .try_normalize()
            .expect("eye must differ from target");
        let right = forward
            .cross(up_hint)
            .try_normalize()
            .expect("up must not be parallel to forward or zero");
        let up = right.cross(forward);
        let half_height = (vertical_fov_degrees.to_radians() / 2.0).tan();
        Self {
            eye,
            forward,
            right,
            up,
            half_width: aspect * half_height,
            half_height,
        }
    }

    /// Inverse of ray(), returning normalized coordinates and forward depth.
    pub fn project(&self, point: Vec3) -> Option<(f32, f32, f32)> {
        let offset = point - self.eye;
        let depth = offset.dot(self.forward);
        if depth <= 0.0 {
            return None;
        }
        Some((
            0.5 + offset.dot(self.right) / (2.0 * depth * self.half_width),
            0.5 + offset.dot(self.up) / (2.0 * depth * self.half_height),
            depth,
        ))
    }

    /// Generates a ray through normalized viewplane coordinates.
    /// (0, 0) is lower-left, (1, 1) is upper-right. Direction is not normalized.
    pub fn ray(&self, s: f32, t: f32) -> Ray {
        Ray::new(
            self.eye,
            self.forward
                + (2.0 * s - 1.0) * self.half_width * self.right
                + (2.0 * t - 1.0) * self.half_height * self.up,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: Vec3, expected: Vec3) {
        assert!(actual.abs_diff_eq(expected, 1e-5), "{actual} != {expected}");
    }

    #[test]
    fn projection_round_trip() {
        let eye = Vec3::new(3., 2., 6.);
        let camera = Camera::new(eye, Vec3::ZERO, Vec3::Y, 1.5, 44.);
        let ray = camera.ray(0.2, 0.7);
        let (s, t, d) = camera.project(eye + 5. * ray.direction()).unwrap();
        close(Vec3::new(s, t, d), Vec3::new(0.2, 0.7, 5.));
        assert!(camera.project(eye - ray.direction()).is_none());
    }

    #[test]
    fn center_points_at_target() {
        let eye = Vec3::new(2.0, 3.0, 4.0);
        let target = Vec3::new(-1.0, 0.0, 0.0);
        let ray = Camera::new(eye, target, Vec3::Y, 1.0, 60.0).ray(0.5, 0.5);
        assert_eq!(ray.origin(), eye);
        close(ray.direction(), (target - eye).normalize());
    }

    #[test]
    fn all_four_corners_match_square_viewplane() {
        let camera = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 1.0, 90.0);
        for (s, t, expected) in [
            (0.0, 0.0, Vec3::new(-1.0, -1.0, -1.0)),
            (1.0, 0.0, Vec3::new(1.0, -1.0, -1.0)),
            (0.0, 1.0, Vec3::new(-1.0, 1.0, -1.0)),
            (1.0, 1.0, Vec3::new(1.0, 1.0, -1.0)),
        ] {
            close(camera.ray(s, t).direction(), expected);
        }
    }

    #[test]
    fn aspect_changes_horizontal_extent() {
        let camera = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 2.0, 90.0);
        close(camera.ray(1.0, 1.0).direction(), Vec3::new(2.0, 1.0, -1.0));
    }

    #[test]
    fn rotated_camera_uses_corrected_up() {
        let camera = Camera::new(Vec3::ZERO, Vec3::X, Vec3::new(1.0, 2.0, 0.0), 1.0, 90.0);
        close(camera.ray(1.0, 1.0).direction(), Vec3::new(1.0, 1.0, 1.0));
    }

    #[test]
    #[should_panic(expected = "eye must differ")]
    fn rejects_coincident_eye_and_target() {
        Camera::new(Vec3::ZERO, Vec3::ZERO, Vec3::Y, 1.0, 60.0);
    }

    #[test]
    #[should_panic(expected = "up must not")]
    fn rejects_parallel_up() {
        Camera::new(Vec3::ZERO, Vec3::Y, Vec3::Y, 1.0, 60.0);
    }
}
