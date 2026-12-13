use glam::{Mat4, Vec3 as V};
use renderer::{Camera, Material, Plane, PointLight, Scene, Sphere};

pub const NAMES: [&str; 4] = ["Porcelain", "Terracotta", "Key light", "Fill light"];

#[derive(Clone, Copy, PartialEq)]
pub struct Model {
    pub pos: [V; 4],
    pub surface: [Material; 2],
    pub power: [f32; 2],
}
impl Default for Model {
    fn default() -> Self {
        Self {
            pos: [
                V::new(-0.85, 1., 0.),
                V::new(1.22, 0.75, 0.45),
                V::new(-1.7, 3.25, 1.8),
                V::new(2.4, 3., -0.7),
            ],
            surface: [
                Material::new(V::new(0.12, 0.48, 0.58), V::splat(0.65), 96.),
                Material::new(V::new(0.88, 0.21, 0.084), V::splat(0.25), 32.),
            ],
            power: [12., 8.],
        }
    }
}
pub fn camera() -> Camera {
    Camera::new(V::new(3.5, 3.9, 8.), V::new(0., 1.5, 0.), V::Y, 1.5, 36.)
}
impl Model {
    pub fn scene(self) -> Scene {
        let mut scene = Scene::new();
        scene.background = V::new(0.043, 0.057, 0.087);
        scene.ambient = V::splat(0.14);
        for (i, r) in [1., 0.75].into_iter().enumerate() {
            scene.add(Sphere::with_transform(
                Mat4::from_translation(self.pos[i]) * Mat4::from_scale(V::splat(r)),
                self.surface[i],
            ));
        }
        scene.add(Plane::new(
            Mat4::IDENTITY,
            Material::lambert(V::new(0.29, 0.32, 0.39)),
        ));
        for (i, color) in [V::new(1., 0.88, 0.75), V::new(0.63, 0.78, 1.)]
            .into_iter()
            .enumerate()
        {
            scene
                .lights
                .push(PointLight::new(self.pos[i + 2], color * self.power[i]));
        }
        scene
    }
}

#[test]
fn all_pivots_are_visible() {
    let m = Model::default();
    for p in m.pos {
        let (s, t, _) = camera().project(p).unwrap();
        assert!((0.03..0.97).contains(&s) && (0.03..0.97).contains(&t));
    }
    assert_eq!(m.scene().lights.len(), 2);
}
