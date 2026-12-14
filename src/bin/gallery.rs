//! Reproduce the editor passes without requiring a window or graphics context.
#[path = "editor/model.rs"]
mod model;
#[path = "editor/worker.rs"]
mod worker;
use model::{Model, camera};
use std::{fs, time::Instant};
fn main() {
    fs::create_dir_all("renders/studio").unwrap();
    let m = Model::default();
    eprintln!(
        "{}: {} triangles",
        model::NAMES[0],
        m.mesh().triangles().len()
    );
    eprintln!("{} render threads", worker::render_threads());
    let (send, recv) = worker::start();
    let mut images = Vec::new();
    println!("run,preview_ms,medium_ms,final_ms");
    for run in 1..=3 {
        let start = Instant::now();
        send.send((run, m)).unwrap();
        let mut times = Vec::new();
        for _ in worker::PASSES {
            let frame = recv.recv().unwrap();
            times.push(start.elapsed().as_secs_f64() * 1000.);
            assert_eq!(frame.version, run);
            if run == 1 {
                images.push(frame);
            }
        }
        println!("{run},{:.2},{:.2},{:.2}", times[0], times[1], times[2]);
    }
    for (name, f) in ["preview", "medium", "after"].into_iter().zip(images) {
        let w = u32::from(f.width);
        eprintln!("{name}: {w}px, {} spp", f.samples);
        image::save_buffer(
            format!("renders/studio/{name}.png"),
            &f.rgba,
            w,
            w * 2 / 3,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
    let scene = m.scene();
    // Keep the single-sample comparison out of the interactive render path.
    renderer::render::render(&camera(), &scene, 1080, 720, 1)
        .save_png("renders/studio/aliasing.png")
        .unwrap();
    // The original blocking renderer provides a same-camera reference.
    renderer::render::render(&camera(), &scene, 1080, 720, 2)
        .save_png("renders/studio/before.png")
        .unwrap();
    renderer::render::render(&camera(), &scene, 2160, 1440, 3)
        .save_png("renders/studio/hero.png")
        .unwrap();
}
