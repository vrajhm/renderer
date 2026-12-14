use glam::{Mat4, Vec3 as V};
use renderer::{Camera, Material, Plane, PointLight, PolyMesh, Scene, Sphere, Triangle};

pub const NAMES: [&str; 4] = ["Jade", "Terracotta", "Key light", "Fill light"];

#[derive(Clone, Copy, PartialEq)]
pub struct Model {
    pub yaw: f32,
    pub pos: [V; 4],
    pub surface: [Material; 2],
    pub power: [f32; 2],
}
impl Default for Model {
    fn default() -> Self {
        Self {
            yaw: 0.18,
            pos: [
                V::new(-1.12, 1., 0.),
                V::new(1.31, 0.75, 0.45),
                V::new(-1.7, 3.02, 1.8),
                V::new(2.4, 2.85, -0.7),
            ],
            surface: [
                Material::new(V::new(0.038, 0.40, 0.37), V::splat(0.65), 96.),
                Material::new(V::new(0.94, 0.22, 0.055), V::splat(0.25), 32.),
            ],
            power: [13., 10.],
        }
    }
}
pub fn camera() -> Camera {
    Camera::new(V::new(3.2, 3.65, 7.), V::new(0., 1.23, 0.), V::Y, 1.5, 36.)
}
impl Model {
    // Two staggered octagons form a twisted, flat-shaded antiprism.
    pub fn mesh(self) -> PolyMesh {
        let mut vertices = vec![V::Y, -V::Y];
        let mut faces = Vec::new();
        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::FRAC_PI_4;
            for (a, y, r) in [
                (angle, 0.56, 0.87),
                (angle + std::f32::consts::PI / 8., -0.64, 1.16),
            ] {
                vertices.push(V::new(r * a.cos(), y, r * a.sin()));
            }
            let a = 2 + i * 2;
            let b = 2 + ((i + 1) % 8) * 2;
            for vertices in [
                [0, b, a],
                [a, b, a + 1],
                [a + 1, b, b + 1],
                [1, a + 1, b + 1],
            ] {
                faces.push(Triangle {
                    vertices,
                    normals: None,
                });
            }
        }
        let transform = Mat4::from_translation(self.pos[0]) * Mat4::from_rotation_y(self.yaw);
        PolyMesh::new(vertices, vec![], faces, transform, self.surface[0]).unwrap()
    }

    pub fn scene(self) -> Scene {
        let mut scene = Scene::new();
        scene.background = V::new(0.0182, 0.0217, 0.0308);
        scene.ambient = V::splat(0.14);
        scene.add(self.mesh());
        scene.add(Sphere::with_transform(
            Mat4::from_translation(self.pos[1]) * Mat4::from_scale(V::splat(0.75)),
            self.surface[1],
        ));
        scene.add(Plane::new(
            Mat4::IDENTITY,
            Material::lambert(V::new(0.13, 0.155, 0.22)),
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
