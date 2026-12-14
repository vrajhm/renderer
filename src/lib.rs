pub mod camera;
pub mod film;
pub mod ray;
pub mod render;
pub mod sphere;

pub use camera::Camera;
pub use film::Film;
pub use ray::Ray;
pub use sphere::Sphere;

pub mod material;
pub mod plane;
pub mod scene;
pub mod shape;
pub use material::Material;
pub use plane::Plane;
pub use scene::Scene;
pub use shape::{Hit, Shape, ShapeData, Transform};

pub mod stage1;

pub mod light;
pub use light::PointLight;

pub mod demo;

pub mod polymesh;
pub use polymesh::{PolyMesh, Triangle, TriangleHit};

pub mod texture;
pub mod vase;
