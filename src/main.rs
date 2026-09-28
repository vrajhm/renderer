use renderer::render::{BACKGROUND, demo_cameras, demo_scene, render};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (width, height) = (1024, 768);
    let spheres = demo_scene();
    std::fs::create_dir_all("renders")?;
    for (name, camera) in demo_cameras(width as f32 / height as f32) {
        let film = render(&camera, &spheres, width, height, BACKGROUND);
        let path = format!("renders/{name}.png");
        film.save_png(&path)?;
        println!("Saved {path} ({width} x {height})");
    }
    Ok(())
}
