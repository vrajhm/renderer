use glam::{Mat4, Vec3};
use renderer::Ray;

fn main() {
    let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, -2.0));
    println!("{ray}");
    println!("Point at t = 0.5: {}", ray.at(0.5));

    let moved = ray.transform(Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0)));
    println!("Translated: {moved}");
}
