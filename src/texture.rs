//! Image textures: normalized UVs, horizontal wrapping, and linear-light samples.
use glam::{Vec2, Vec3};
use image::RgbImage;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Texture {
    pixels: RgbImage,
}

impl Texture {
    pub fn load(path: impl AsRef<Path>) -> image::ImageResult<Self> {
        Ok(Self::new(image::open(path)?.to_rgb8()))
    }

    pub fn new(pixels: RgbImage) -> Self {
        assert!(pixels.width() > 0 && pixels.height() > 0);
        Self { pixels }
    }

    /// Nearest texel. u repeats at the seam; v=0 is the bottom of the image.
    pub fn sample(&self, uv: Vec2) -> Vec3 {
        assert!(uv.is_finite());
        let x = (uv.x.rem_euclid(1.0) * self.pixels.width() as f32) as u32;
        let y = ((1.0 - uv.y.clamp(0.0, 1.0)) * self.pixels.height() as f32) as u32;
        let rgb = self.pixels.get_pixel(
            x.min(self.pixels.width() - 1),
            y.min(self.pixels.height() - 1),
        );
        Vec3::from_array(rgb.0.map(|c| {
            let s = c as f32 / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orientation_wrap_clamp_and_linear_color() {
        let pixels =
            RgbImage::from_raw(2, 2, vec![255, 0, 0, 0, 255, 0, 0, 0, 255, 128, 128, 128]).unwrap();
        let t = Texture::new(pixels);
        assert_eq!(t.sample(Vec2::new(0.0, 1.0)), Vec3::X);
        assert_eq!(t.sample(Vec2::new(0.75, 1.0)), Vec3::Y);
        assert_eq!(t.sample(Vec2::new(0.0, 0.0)), Vec3::Z);
        assert_eq!(t.sample(Vec2::new(1.0, 2.0)), Vec3::X);
        assert_eq!(
            t.sample(Vec2::new(-0.25, -1.0)),
            t.sample(Vec2::new(0.75, 0.0))
        );
        assert!(
            t.sample(Vec2::new(0.75, 0.0))
                .abs_diff_eq(Vec3::splat(0.21586), 1e-5)
        );
    }
}

/// Local Y is the cylinder axis. The seam is at -Z; +Z is image center.
#[derive(Debug, Clone, Copy)]
pub struct CylindricalMap {
    pub center: Vec2,
    pub bottom: f32,
    pub top: f32,
    rotation_turns: f32,
}

impl CylindricalMap {
    pub fn new(center: Vec2, bottom: f32, top: f32) -> Self {
        assert!(center.is_finite() && bottom.is_finite() && top.is_finite() && top > bottom);
        Self {
            center,
            bottom,
            top,
            rotation_turns: 0.0,
        }
    }

    /// Shift the sampled image around the vase; 360 degrees is one full turn.
    pub fn with_rotation(mut self, degrees: f32) -> Self {
        assert!(degrees.is_finite(), "texture rotation must be finite");
        self.rotation_turns = degrees.rem_euclid(360.0) / 360.0;
        self
    }

    pub fn uv(&self, point: Vec3) -> Vec2 {
        let angle = (point.x - self.center.x).atan2(point.z - self.center.y);
        Vec2::new(
            (0.5 + angle / std::f32::consts::TAU + self.rotation_turns).rem_euclid(1.0),
            ((point.y - self.bottom) / (self.top - self.bottom)).clamp(0.0, 1.0),
        )
    }
}

/// Replaces only diffuse reflectance; geometry, shadows, and specular are retained.
pub struct TexturedShape<S> {
    pub shape: S,
    pub texture: Texture,
    pub mapping: CylindricalMap,
}

impl<S: crate::Shape> crate::Shape for TexturedShape<S> {
    fn data(&self) -> &crate::ShapeData {
        self.shape.data()
    }

    fn hit(&self, ray: &crate::Ray, t_min: f32, t_max: f32) -> Option<crate::Hit> {
        let mut hit = self.shape.hit(ray, t_min, t_max)?;
        let local = self
            .data()
            .transform
            .matrix()
            .inverse()
            .transform_point3(hit.point);
        hit.material.diffuse = self.texture.sample(self.mapping.uv(local));
        Some(hit)
    }
}

#[cfg(test)]
mod mapping_tests {
    use super::*;
    use crate::{Material, Ray, Shape, Sphere};
    use glam::Mat4;

    #[test]
    fn cardinal_points_height_and_seam() {
        let m = CylindricalMap::new(Vec2::ZERO, -1.0, 1.0);
        for (p, u) in [(Vec3::Z, 0.5), (Vec3::X, 0.75), (-Vec3::X, 0.25)] {
            assert!(m.uv(p).abs_diff_eq(Vec2::new(u, 0.5), 1e-6));
        }
        assert_eq!(m.uv(Vec3::Y).y, 1.0);
        assert_eq!(m.uv(-Vec3::Y).y, 0.0);
        let a = m.uv(Vec3::new(1e-5, 0.0, -1.0)).x;
        let b = m.uv(Vec3::new(-1e-5, 0.0, -1.0)).x;
        assert!(a > 0.999 && b < 0.001);
    }

    #[test]
    fn rotation_shifts_columns_wraps_and_preserves_height() {
        let base = CylindricalMap::new(Vec2::ZERO, -1.0, 1.0);
        let point = Vec3::new(0.0, 0.5, 1.0);
        for (degrees, u) in [
            (0.0, 0.5),
            (90.0, 0.75),
            (180.0, 0.0),
            (-90.0, 0.25),
            (360.0, 0.5),
            (450.0, 0.75),
        ] {
            let uv = base.with_rotation(degrees).uv(point);
            assert!(uv.abs_diff_eq(Vec2::new(u, 0.75), 1e-6));
        }
    }

    #[test]
    fn transformed_object_uses_local_point_and_keeps_specular() {
        let transform = Mat4::from_translation(Vec3::new(3.0, 2.0, 1.0))
            * Mat4::from_rotation_y(0.8)
            * Mat4::from_scale(Vec3::new(2.0, 3.0, 1.0));
        let material = Material::new(Vec3::ZERO, Vec3::splat(0.4), 64.0);
        let shape = TexturedShape {
            shape: Sphere::with_transform(transform, material),
            texture: Texture::new(RgbImage::from_raw(2, 1, vec![255, 0, 0, 0, 255, 0]).unwrap()),
            mapping: CylindricalMap::new(Vec2::ZERO, -1.0, 1.0),
        };
        let ray = Ray::new(
            transform.transform_point3(3.0 * Vec3::Z),
            transform.transform_vector3(-Vec3::Z),
        );
        let hit = shape.hit(&ray, 0.0, 10.0).unwrap();
        assert_eq!(hit.material.diffuse, Vec3::Y);
        assert_eq!(hit.material.specular, material.specular);
        assert_eq!(hit.material.shininess, 64.0);
    }
}
