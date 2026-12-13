use crate::{material::shade_pixel, Camera, Film, Scene};
use glam::Vec3;

/// Convert linear light to display sRGB only after averaging pixel samples.
pub fn linear_to_rgb(color: Vec3) -> [u8; 3] {
    color.to_array().map(|channel| {
        let channel = channel.clamp(0.0, 1.0);
        let srgb = if channel <= 0.0031308 {
            12.92 * channel
        } else {
            1.055 * channel.powf(1.0 / 2.4) - 0.055
        };
        (srgb * 255.0).round() as u8
    })
}

/// Regular n×n subpixel samples smooth silhouettes without softening shadows.
pub fn render(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    samples_per_axis: u32,
) -> Film {
    assert!(
        (1..=16).contains(&samples_per_axis),
        "samples per axis must be in 1..=16"
    );
    let mut film = Film::new(width, height);
    let n = samples_per_axis;
    for y in 0..height {
        for x in 0..width {
            film.set_pixel(x, y, pixel(camera, scene, width, height, x, y, n));
        }
    }
    film
}

/// Sample one pixel for either a full film or a cancellable preview.
pub fn pixel(
    camera: &Camera,
    scene: &Scene,
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    n: u32,
) -> [u8; 3] {
    let mut color = Vec3::ZERO;
    for sy in 0..n {
        for sx in 0..n {
            let s = (x as f32 + (sx as f32 + 0.5) / n as f32) / width as f32;
            let t = 1.0 - (y as f32 + (sy as f32 + 0.5) / n as f32) / height as f32;
            let ray = camera.ray(s, t);
            color += match scene.hit(&ray, 0.0, f32::INFINITY) {
                Some(hit) => shade_pixel(&hit, -ray.direction(), scene),
                None => scene.background,
            };
        }
    }
    linear_to_rgb(color / (n * n) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Material, Plane, Sphere};
    use glam::Mat4;

    #[test]
    fn srgb_conversion_handles_black_white_midgray_and_clipping() {
        assert_eq!(linear_to_rgb(Vec3::new(0.0, 1.0, 0.18)), [0, 255, 118]);
        assert_eq!(linear_to_rgb(Vec3::new(-1.0, 2.0, 0.003)), [0, 255, 10]);
    }

    #[test]
    fn background_is_encoded_for_every_pixel() {
        let mut scene = Scene::new();
        scene.background = Vec3::new(0.18, 0.0, 1.0);
        let camera = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 1.0, 60.0);
        let film = render(&camera, &scene, 3, 3, 2);
        for y in 0..3 {
            for x in 0..3 {
                assert_eq!(film.get_pixel(x, y), [118, 0, 255]);
            }
        }
    }

    #[test]
    fn mixed_shapes_render_identically_in_reverse_order() {
        let mut scene = Scene::new();
        scene.ambient = Vec3::ONE;
        scene.add(Plane::new(Mat4::IDENTITY, Material::lambert(Vec3::Y)));
        scene.add(Sphere::with_transform(
            Mat4::from_translation(Vec3::Y),
            Material::lambert(Vec3::X),
        ));
        let camera = Camera::new(Vec3::new(0.0, 3.0, 5.0), Vec3::Y, Vec3::Y, 1.0, 60.0);
        let first = render(&camera, &scene, 16, 16, 1);
        scene.shapes.reverse();
        let second = render(&camera, &scene, 16, 16, 1);
        for y in 0..16 {
            for x in 0..16 {
                assert_eq!(first.get_pixel(x, y), second.get_pixel(x, y));
            }
        }
    }
}
