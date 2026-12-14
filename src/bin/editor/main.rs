mod controls;
mod model;
mod worker;
use macroquad::prelude::*;

fn window() -> Conf {
    Conf {
        window_title: "Studio | Ray tracer".into(),
        window_width: 1240,
        window_height: 800,
        ..Default::default()
    }
}

const PANEL: f32 = 280.;
const ACCENT: Color = Color::from_hex(0x73e3c0);
const MUTED: Color = Color::from_hex(0xa4aec1);

fn viewport() -> Rect {
    let w = (screen_width() - PANEL - 40.)
        .min((screen_height() - 120.) * 1.5)
        .max(1.);
    Rect::new(
        (screen_width() - PANEL - w) * 0.5,
        (screen_height() - w / 1.5) * 0.5,
        w,
        w / 1.5,
    )
}

#[macroquad::main(window)]
async fn main() {
    let (request, frames) = worker::start();
    let mut controls = controls::Controls::default();
    let mut model = model::Model::default();
    let mut version = 1;
    request.send((version, model)).unwrap();
    let mut image = None;
    let mut status = "Tracing...".to_string();
    let capture = std::env::var_os("STUDIO_CAPTURE").map(std::path::PathBuf::from);
    let measure = std::env::args().any(|arg| arg == "--measure");
    let mut frame_no = 0;
    let mut intervals = Vec::new();
    let mut last = std::time::Instant::now();
    loop {
        clear_background(Color::from_hex(0x111419));
        let v = viewport();
        if v.w < 100. || screen_height() < 520. {
            draw_text("Enlarge the window", 10., 40., 22., WHITE);
            next_frame().await;
            continue;
        }
        draw_rectangle(v.x, v.y, v.w, v.h, BLACK);
        draw_text("STUDIO", 20., 34., 26., ACCENT);
        draw_text("RAY TRACER", 124., 33., 18., MUTED);
        draw_rectangle(
            screen_width() - PANEL,
            0.,
            PANEL,
            screen_height(),
            Color::from_hex(0x1c2028),
        );
        let before = model;
        let scripted = capture.is_some() || measure;
        let pointer = if scripted {
            controls::Pointer::replay(v, frame_no)
        } else {
            controls::Pointer::live()
        };
        controls.edit(&mut model, v, pointer);

        if before != model {
            version += 1;
            request.send((version, model)).unwrap();
            status = "Updating...".into();
        }
        if let Some(frame) = frames
            .try_iter()
            .filter(|f| f.version == version || u32::from(f.width) == worker::PASSES[0].0)
            .last()
        {
            let h = frame.width * 2 / 3;
            image = Some(Texture2D::from_rgba8(frame.width, h, &frame.rgba));
            status = format!(
                "{} x {}    /    {} spp    /    {}",
                frame.width,
                h,
                frame.samples,
                if frame.samples == 4 {
                    "Complete"
                } else {
                    "Refining"
                }
            );
        }
        if let Some(tex) = &image {
            draw_texture_ex(
                tex,
                v.x,
                v.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(v.w, v.h)),
                    ..Default::default()
                },
            );
        }
        controls.draw(model, v);
        draw_text(&status, v.x, screen_height() - 22., 19., MUTED);
        if scripted {
            draw_circle(
                pointer.p.x,
                pointer.p.y,
                7.,
                if pointer.down { YELLOW } else { WHITE },
            );
            draw_circle_lines(pointer.p.x, pointer.p.y, 9., 2., BLACK);
            if let Some(dir) = &capture {
                let path = dir.join(format!("{frame_no:04}.png"));
                get_screen_data().export_png(path.to_str().unwrap());
            }
            frame_no += 1;
        }
        next_frame().await;
        if scripted {
            intervals.push(last.elapsed().as_secs_f64() * 1000.);
            last = std::time::Instant::now();
            if frame_no == 360 {
                intervals.sort_by(f64::total_cmp);
                println!(
                    "360 frames, {} changes, median {:.2} ms, p95 {:.2} ms",
                    version - 1,
                    intervals[179],
                    intervals[341]
                );
                break;
            }
        }
    }
}

mod storage;
