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
