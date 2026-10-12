use renderer::{demo::demos, render::render, stage1};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "cargo run --release                  Render five 1024x768 Stage 2 PNGs (4 samples/pixel)\ncargo run --release -- --preview     Render five 256x192 previews\ncargo run --release -- --stage1      Render the preserved Stage 1 scene"
        );
        return Ok(());
    }
    if args.len() > 1
        || args
            .iter()
            .any(|arg| arg != "--preview" && arg != "--stage1")
    {
        return Err("expected no arguments, --preview, or --stage1; use --help".into());
    }
    if args.iter().any(|arg| arg == "--stage1") {
        std::fs::create_dir_all("renders/stage1")?;
        for (name, camera) in stage1::demo_cameras(4.0 / 3.0) {
            let film = stage1::render(
                &camera,
                &stage1::demo_scene(),
                1024,
                768,
                stage1::BACKGROUND,
            );
            film.save_png(format!("renders/stage1/{name}.png"))?;
        }
        println!("Saved preserved Stage 1 views to renders/stage1/");
        return Ok(());
    }
    let preview = args.iter().any(|arg| arg == "--preview");
    let (width, height, samples, folder) = if preview {
        (256, 192, 1, "renders/previews")
    } else {
        (1024, 768, 2, "renders/stage2")
    };
    std::fs::create_dir_all(folder)?;
    for demo in demos(width as f32 / height as f32) {
        let started = std::time::Instant::now();
        let film = render(&demo.camera, &demo.scene, width, height, samples);
        let path = format!("{folder}/{}.png", demo.name);
        film.save_png(&path)?;
        println!(
            "Saved {path} ({width} x {height}, {:.2}s)",
            started.elapsed().as_secs_f32()
        );
    }
    Ok(())
}
