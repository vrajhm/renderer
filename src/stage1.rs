//! Preserved flat-color Stage 1 renderer and user scene experiments.
use glam::Vec3;

use crate::{Camera, Film, Sphere};

pub const BACKGROUND: [u8; 3] = [24, 29, 42];

/// Traces one ray through each pixel center and keeps its closest forward hit.
pub fn render(
    camera: &Camera,
    spheres: &[Sphere],
    width: u32,
    height: u32,
    background: [u8; 3],
) -> Film {
    let mut film = Film::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let s = (x as f32 + 0.5) / width as f32;
            // Film rows run downward; camera coordinates run upward.
            let t = 1.0 - (y as f32 + 0.5) / height as f32;
            let ray = camera.ray(s, t);
            let mut closest = f32::INFINITY;
            let mut color = background;
            for sphere in spheres {
                if let Some(hit) = sphere.intersect(&ray, 0.0, closest) {
                    closest = hit.t;
                    color = sphere.color();
                }
            }
            film.set_pixel(x, y, color);
        }
    }
    film
}

/// The same three separated spheres are used for every camera view.
pub fn demo_scene() -> [Sphere; 3] {
    [
        Sphere::new(Vec3::new(-1.15, -0.1, 0.5), 1.0, [25, 85, 205]),
        Sphere::new(Vec3::new(0.85, -0.05, -0.55), 1.0, [65, 100, 215]),
        Sphere::new(Vec3::new(0.0, 0.95, -2.15), 0.1, [245, 90, 65]),
    ]
}

pub fn demo_cameras(aspect: f32) -> [(&'static str, Camera); 3] {
    [
        ("front", Vec3::new(0.0, 1.0, 8.0)),
        ("right", Vec3::new(5.0, 2.5, 7.0)),
        ("left", Vec3::new(-4.0, 3.0, 7.0)),
    ]
    .map(|(name, eye)| {
        (
            name,
            Camera::new(eye, Vec3::new(0.0, 0.35, -0.7), Vec3::Y, aspect, 90.0),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closest_sphere_wins_in_either_scene_order() {
        let camera = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 1.0, 60.0);
        let near = Sphere::new(-3.0 * Vec3::Z, 1.0, [255, 0, 0]);
        let far = Sphere::new(-6.0 * Vec3::Z, 1.0, [0, 255, 0]);
        for spheres in [[near, far], [far, near]] {
            assert_eq!(
                render(&camera, &spheres, 1, 1, BACKGROUND).get_pixel(0, 0),
                near.color()
            );
        }
    }

    #[test]
    fn empty_scene_is_background() {
        let camera = demo_cameras(1.0)[0].1;
        let film = render(&camera, &[], 3, 3, BACKGROUND);
        for y in 0..3 {
            for x in 0..3 {
                assert_eq!(film.get_pixel(x, y), BACKGROUND);
            }
        }
    }

    #[test]
    fn upper_sphere_appears_in_top_row() {
        let camera = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 1.0, 90.0);
        let sphere = Sphere::new(Vec3::new(0.0, 2.0, -3.0), 0.4, [255, 0, 0]);
        let film = render(&camera, &[sphere], 3, 3, BACKGROUND);
        assert_eq!(film.get_pixel(1, 0), sphere.color());
        assert_eq!(film.get_pixel(1, 2), BACKGROUND);
    }

    #[test]
    fn every_demo_view_shows_all_spheres_and_occlusion() {
        // Fixed fixture: user experiments in demo_scene must not change this test.
        let spheres = [
            Sphere::new(Vec3::new(-1.15, -0.1, 0.5), 1.0, [235, 85, 75]),
            Sphere::new(Vec3::new(0.85, -0.05, -0.55), 1.0, [65, 185, 215]),
            Sphere::new(Vec3::new(0.0, 0.95, -2.15), 1.0, [245, 190, 65]),
        ];
        for (name, eye) in [
            ("front", Vec3::new(0.0, 1.0, 8.0)),
            ("right", Vec3::new(5.0, 2.5, 7.0)),
            ("left", Vec3::new(-4.0, 3.0, 7.0)),
        ] {
            let camera = Camera::new(eye, Vec3::new(0.0, 0.35, -0.7), Vec3::Y, 4.0 / 3.0, 42.0);
            let film = render(&camera, &spheres, 128, 96, BACKGROUND);
            let reversed = render(
                &camera,
                &[spheres[2], spheres[1], spheres[0]],
                128,
                96,
                BACKGROUND,
            );
            let mut visible = [0; 3];
            let mut overlapping = 0;
            for y in 0..96 {
                for x in 0..128 {
                    let color = film.get_pixel(x, y);
                    assert_eq!(
                        color,
                        reversed.get_pixel(x, y),
                        "scene order changed {name}"
                    );
                    for (i, sphere) in spheres.iter().enumerate() {
                        if color == sphere.color() {
                            visible[i] += 1;
                        }
                    }
                    let ray = camera.ray((x as f32 + 0.5) / 128.0, 1.0 - (y as f32 + 0.5) / 96.0);
                    let hits = spheres
                        .iter()
                        .filter(|sphere| sphere.intersect(&ray, 0.0, f32::INFINITY).is_some())
                        .count();
                    if hits > 1 {
                        overlapping += 1;
                    }
                }
            }
            assert!(
                visible.iter().all(|&count| count > 30),
                "missing sphere in {name}: {visible:?}"
            );
            assert!(
                overlapping > 30,
                "insufficient occlusion in {name}: {overlapping}"
            );
        }
    }
}
