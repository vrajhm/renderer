use std::path::Path;

use image::{ImageFormat, ImageResult, Rgb, RgbImage};

/// An RGB image. Pixel (0, 0) is the top-left; channels range from 0 to 255.
pub struct Film {
    pixels: RgbImage,
}

impl Film {
    /// Creates a black film. Panics if either dimension is zero.
    pub fn new(width: u32, height: u32) -> Self {
        assert!(width > 0 && height > 0, "film dimensions must be positive");
        Self {
            pixels: RgbImage::new(width, height),
        }
    }

    pub fn width(&self) -> u32 {
        self.pixels.width()
    }
    pub fn height(&self) -> u32 {
        self.pixels.height()
    }

    /// Panics if the coordinates are outside the film.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 3]) {
        self.pixels.put_pixel(x, y, Rgb(color));
    }

    /// Panics if the coordinates are outside the film.
    pub fn get_pixel(&self, x: u32, y: u32) -> [u8; 3] {
        self.pixels.get_pixel(x, y).0
    }

    /// Writes PNG data and returns any encoding or filesystem error.
    pub fn save_png(&self, path: impl AsRef<Path>) -> ImageResult<()> {
        self.pixels.save_with_format(path, ImageFormat::Png)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_start_black_and_can_be_changed_independently() {
        let mut film = Film::new(3, 2);
        assert_eq!((film.width(), film.height()), (3, 2));
        assert_eq!(film.get_pixel(2, 1), [0, 0, 0]);
        film.set_pixel(2, 1, [10, 20, 30]);
        assert_eq!(film.get_pixel(2, 1), [10, 20, 30]);
        assert_eq!(film.get_pixel(1, 1), [0, 0, 0]);
    }

    #[test]
    fn png_round_trip_preserves_dimensions_colors_and_orientation() {
        let mut film = Film::new(3, 2);
        for y in 0..2 {
            for x in 0..3 {
                film.set_pixel(x, y, [x as u8 * 80, y as u8 * 120, 37]);
            }
        }
        let path = std::env::temp_dir().join(format!("renderer-film-{}.png", std::process::id()));
        film.save_png(&path).unwrap();
        let decoded = image::open(&path).unwrap().to_rgb8();
        std::fs::remove_file(path).unwrap();
        assert_eq!(decoded.dimensions(), (3, 2));
        for y in 0..2 {
            for x in 0..3 {
                assert_eq!(decoded.get_pixel(x, y).0, film.get_pixel(x, y));
            }
        }
    }

    #[test]
    #[should_panic]
    fn rejects_out_of_bounds_pixel() {
        Film::new(2, 2).set_pixel(2, 0, [255; 3]);
    }

    #[test]
    #[should_panic(expected = "dimensions must be positive")]
    fn rejects_empty_film() {
        Film::new(0, 2);
    }
}
