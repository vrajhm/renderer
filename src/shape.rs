use crate::{Material, Ray};
use glam::{Mat4, Vec3, Vec4};

/// Cached object-to-world, world-to-object, and normal transformations.
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    matrix: Mat4,
    inverse: Mat4,
    normal_matrix: Mat4,
}

impl Transform {
    /// Accepts finite, invertible affine transforms. Panics on invalid input.
    pub fn new(matrix: Mat4) -> Self {
        assert!(matrix.is_finite(), "transform must be finite");
        assert!(
            matrix.row(3).abs_diff_eq(Vec4::W, 1e-6),
            "transform must be affine"
        );
        let inverse = matrix.inverse();
        assert!(inverse.is_finite(), "transform must be invertible");
        Self {
            matrix,
            inverse,
            normal_matrix: inverse.transpose(),
        }
    }

    pub fn matrix(&self) -> Mat4 {
        self.matrix
    }

    pub fn local_ray(&self, ray: &Ray) -> Ray {
        // Do not normalize: local and world rays must share the same t.
        ray.transform(self.inverse)
    }

    pub fn world_normal(&self, local_normal: Vec3) -> Vec3 {
        self.normal_matrix
            .transform_vector3(local_normal)
            .normalize()
    }
}

/// Common state shared by all concrete shapes.
#[derive(Debug, Clone, Copy)]
pub struct ShapeData {
    pub transform: Transform,
    pub material: Material,
}

impl ShapeData {
    pub fn new(transform: Mat4, material: Material) -> Self {
        Self {
            transform: Transform::new(transform),
            material,
        }
    }

    pub fn hit_record(&self, ray: &Ray, t: f32, local_normal: Vec3) -> Hit {
        let outward = self.transform.world_normal(local_normal);
        let front_face = ray.direction().dot(outward) < 0.0;
        Hit {
            t,
            point: ray.at(t),
            normal: if front_face { outward } else { -outward },
            front_face,
            material: self.material,
        }
    }
}

/// World-space information needed by the shader. Normal faces the incident ray.
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub front_face: bool,
    pub material: Material,
}

pub trait Shape {
    fn data(&self) -> &ShapeData;
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_transpose_keeps_normal_perpendicular_under_scale() {
        let transform = Transform::new(Mat4::from_scale(Vec3::new(2.0, 1.0, 3.0)));
        let normal = transform.world_normal(Vec3::new(1.0, 1.0, 0.0).normalize());
        let tangent = transform
            .matrix()
            .transform_vector3(Vec3::new(1.0, -1.0, 0.0));
        assert!(normal.dot(tangent).abs() < 1e-6);
        assert!((normal.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    #[should_panic(expected = "invertible")]
    fn rejects_singular_transform() {
        Transform::new(Mat4::from_scale(Vec3::new(1.0, 0.0, 1.0)));
    }

    #[test]
    #[should_panic(expected = "affine")]
    fn rejects_projection_transform() {
        Transform::new(Mat4::perspective_rh(1.0, 1.0, 0.1, 100.0));
    }
}
