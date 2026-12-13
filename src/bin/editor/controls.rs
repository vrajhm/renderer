use crate::{
    ACCENT, MUTED, PANEL,
    model::{Model, NAMES, camera},
};
use ::glam::Vec3 as V;
use macroquad::prelude::*;

fn screen(v: Rect, p: V) -> Vec2 {
    let (s, t, _) = camera().project(p).unwrap();
    vec2(v.x + s * v.w, v.y + (1. - t) * v.h)
}
fn ray(v: Rect, p: Vec2) -> renderer::Ray {
    camera().ray((p.x - v.x) / v.w, 1. - (p.y - v.y) / v.h)
}
fn pick(m: Model, v: Rect, p: Vec2) -> Option<usize> {
    if let Some(i) = (2..4).find(|&i| screen(v, m.pos[i]).distance(p) < 17.) {
        return Some(i);
    }
    let r = ray(v, p);
    m.scene()
        .shapes
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.hit(&r, 0., f32::INFINITY).map(|h| (i, h.t)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|a| a.0)
        .filter(|&i| i < 2)
}

#[derive(Default)]
pub struct Controls {
    selected: usize,
    drag: Option<(Vec2, V)>,
}

impl Controls {
    pub fn update(&mut self, m: &mut Model, v: Rect) {
        let p = Vec2::from(mouse_position());
        if is_mouse_button_pressed(MouseButton::Left) && v.contains(p) {
            if let Some(i) = pick(*m, v, p) {
                self.selected = i;
                self.drag = Some((p, m.pos[i]));
            }
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.drag = None;
        }
        if let Some((start, origin)) = self.drag {
            let depth = camera().project(origin).unwrap().2;
            let target = (screen(v, origin) + p - start).clamp(
                v.point() + Vec2::splat(10.),
                v.point() + vec2(v.w, v.h) - Vec2::splat(10.),
            );
            let r = ray(v, target);
            let mut pos = r.origin() + depth * r.direction();
            pos.y = pos.y.max([1., 0.75, 0.1, 0.1][self.selected]);
            m.pos[self.selected] = pos;
        }
    }

    pub fn draw(&self, m: Model, v: Rect) {
        for i in 2..4 {
            let p = screen(v, m.pos[i]);
            draw_circle(p.x, p.y, 11., BLACK);
            draw_circle(p.x, p.y, 7., if i == 2 { GOLD } else { SKYBLUE });
        }
        let center = screen(v, m.pos[self.selected]);
        draw_circle_lines(center.x, center.y, 16., 3., ACCENT);
        let x = screen_width() - PANEL + 24.;
        draw_text("INSPECTOR", x, 36., 18., MUTED);
        draw_text(NAMES[self.selected], x, 78., 30., WHITE);
        draw_text("Drag a sphere or light", x, 116., 20., MUTED);
    }
}

#[test]
fn pick_visible_handles_and_surfaces() {
    let m = Model::default();
    let v = Rect::new(20., 60., 900., 600.);
    for i in 0..4 {
        assert_eq!(pick(m, v, screen(v, m.pos[i])), Some(i));
    }
    assert_eq!(pick(m, v, vec2(24., 64.)), None);
}
