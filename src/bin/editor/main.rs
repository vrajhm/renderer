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
    loop {
        clear_background(Color::from_hex(0x111419));
        let v = viewport();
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
        next_frame().await;
    }
}
