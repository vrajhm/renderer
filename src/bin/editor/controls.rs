use crate::{
    ACCENT, MUTED, PANEL,
    model::{Model, NAMES, camera},
};
use ::glam::Vec3 as V;
use macroquad::prelude::*;
use renderer::Shape;

fn screen(v: Rect, p: V) -> Vec2 {
    let (s, t, _) = camera().project(p).unwrap();
    vec2(v.x + s * v.w, v.y + (1. - t) * v.h)
}
fn ray(v: Rect, p: Vec2) -> renderer::Ray {
    camera().ray((p.x - v.x) / v.w, 1. - (p.y - v.y) / v.h)
}
fn pick(m: Model, v: Rect, p: Vec2) -> Option<usize> {
    if let Some(i) = (2..4)
        .rev()
        .filter(|&i| screen(v, m.pos[i]).distance(p) < 17.)
        .min_by(|&a, &b| {
            screen(v, m.pos[a])
                .distance(p)
                .total_cmp(&screen(v, m.pos[b]).distance(p))
        })
    {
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

const AXES: [(V, Color, &str); 3] = [(V::X, RED, "X"), (V::Y, LIME, "Y"), (V::Z, SKYBLUE, "Z")];
fn arm(v: Rect, origin: V, axis: V) -> Vec2 {
    (screen(v, origin + axis * 0.1) - screen(v, origin)).normalize_or_zero() * 68.
}

// Invert perspective along a world axis using the cursor's projected displacement.
fn constrained(v: Rect, origin: V, axis: V, delta: Vec2) -> Option<V> {
    let depth = camera().project(origin)?.2;
    let step = axis * 0.1;
    let next_depth = camera().project(origin + step)?.2;
    let span = screen(v, origin + step) - screen(v, origin);
    let ratio = delta.dot(span) / span.length_squared();
    let denom = next_depth - ratio * (next_depth - depth);
    if denom <= 0.01 {
        return None;
    }
    let pos = origin + step * (ratio * depth / denom);
    let d = camera().project(pos)?.2;
    ((3.0..18.).contains(&d) && v.contains(screen(v, pos))).then_some(pos)
}

#[derive(Default)]
pub struct Controls {
    pointer: Pointer,
    selected: usize,
    notice: String,
    history: Vec<Model>,
    snapshot: Option<Model>,
    rotation: Option<(Vec2, f32)>,
    axis: Option<V>,
    slider: Option<usize>,
    drag: Option<(Vec2, V)>,
}

impl Controls {
    pub fn edit(&mut self, m: &mut Model, v: Rect, pointer: Pointer) {
        self.pointer = pointer;
        if self.pointer.pressed {
            self.snapshot = Some(*m);
        }
        self.update(m, v);
        self.sliders(m);
        if !self.pointer.down {
            if let Some(previous) = self.snapshot.take().filter(|old| old != m) {
                self.history.push(previous);
            }
            if is_key_pressed(KeyCode::S) {
                self.notice = if std::fs::write("studio.scene", crate::storage::encode(*m)).is_ok()
                {
                    "Saved studio.scene"
                } else {
                    "Save failed"
                }
                .into();
            }
            if is_key_pressed(KeyCode::L) {
                if let Some(saved) = std::fs::read_to_string("studio.scene")
                    .ok()
                    .and_then(|s| crate::storage::decode(&s))
                {
                    self.history.push(*m);
                    *m = saved;
                    self.notice = "Loaded studio.scene".into();
                } else {
                    self.notice = "Missing or invalid scene".into();
                }
            }
            if is_key_pressed(KeyCode::Z) {
                if let Some(previous) = self.history.pop() {
                    *m = previous;
                }
            } else if is_key_pressed(KeyCode::R) && *m != Model::default() {
                self.history.push(*m);
                *m = Model::default();
            }
            for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4]
                .iter()
                .enumerate()
            {
                if is_key_pressed(*key) {
                    self.selected = i;
                }
            }
        }
    }

    fn sliders(&mut self, m: &mut Model) {
        let x = screen_width() - PANEL + 24.;
        let w = PANEL - 48.;
        let p = self.pointer.p;
        if !self.pointer.down {
            self.slider = None;
        }
        let mut slider = |i: usize, name: &str, value: &mut f32, min: f32, max: f32| {
            let y = 182. + i as f32 * 58.;
            if self.pointer.pressed && Rect::new(x - 8., y - 14., w + 16., 28.).contains(p) {
                self.slider = Some(i);
            }
            if self.slider == Some(i) {
                *value = min + ((p.x - x) / w).clamp(0., 1.) * (max - min);
            }
            let end = x + w * (*value - min) / (max - min);
            draw_text(name, x, y - 16., 20., WHITE);
            draw_text(format!("{:.2}", *value), x + w - 60., y - 16., 18., MUTED);
            draw_line(x, y, x + w, y, 4., DARKGRAY);
            draw_line(x, y, end, y, 4., ACCENT);
            draw_circle(end, y, 6., WHITE);
        };
        if self.selected < 2 {
            let mat = &mut m.surface[self.selected];
            for (i, name) in ["Red", "Green", "Blue"].iter().enumerate() {
                slider(i, name, &mut mat.diffuse[i], 0., 1.);
            }
            slider(3, "Specular", &mut mat.specular.x, 0., 1.);
            mat.specular = V::splat(mat.specular.x);
            slider(4, "Shininess", &mut mat.shininess, 1., 200.);
        } else {
            slider(0, "Intensity", &mut m.power[self.selected - 2], 0., 30.);
        }
    }

    fn update(&mut self, m: &mut Model, v: Rect) {
        let p = self.pointer.p;
        if self.pointer.pressed && v.contains(p) {
            let origin = m.pos[self.selected];
            let offset = p - screen(v, origin);
            self.axis = AXES.iter().map(|a| a.0).find(|&axis| {
                let dir = arm(v, origin, axis).normalize_or_zero();
                (19.0..78.).contains(&offset.dot(dir)) && offset.perp_dot(dir).abs() < 9.
            });
            if self.selected == 0 && (offset.length() - 94.).abs() < 8. {
                self.rotation = Some((offset, m.yaw));
            } else if self.axis.is_some() {
                self.drag = Some((p, origin));
            } else if let Some(i) = pick(*m, v, p) {
                self.selected = i;
                self.drag = Some((p, m.pos[i]));
            }
        }
        if !self.pointer.down {
            self.rotation = None;
            self.drag = None;
        }
        if let Some((initial, yaw)) = self.rotation {
            let offset = p - screen(v, m.pos[0]);
            if offset.length() > 1. {
                m.yaw = yaw - initial.perp_dot(offset).atan2(initial.dot(offset));
            }
            return;
        }
        if let Some((start, origin)) = self.drag {
            if p == start {
                m.pos[self.selected] = origin;
                return;
            }
            if let Some(axis) = self.axis {
                if let Some(pos) = constrained(v, origin, axis, p - start)
                    && pos.y >= [1., 0.75, 0.1, 0.1][self.selected]
                {
                    m.pos[self.selected] = pos;
                }
                return;
            }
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
        if self.selected == 0 {
            let mesh = m.mesh();
            let transform = mesh.data().transform.matrix();
            for tri in mesh.triangles() {
                let points = mesh
                    .triangle_vertices(tri)
                    .map(|p| screen(v, transform.transform_point3(p)));
                for i in 0..3 {
                    let a = points[i];
                    let b = points[(i + 1) % 3];
                    draw_line(a.x, a.y, b.x, b.y, 1.1, Color::new(1., 0.53, 0.12, 0.65));
                }
            }
            let c = screen(v, m.pos[0]);
            draw_circle_lines(c.x, c.y, 94., 4., ORANGE);
        }
        for i in 2..4 {
            let p = screen(v, m.pos[i]);
            draw_circle(p.x, p.y, 11., BLACK);
            draw_circle(p.x, p.y, 7., if i == 2 { GOLD } else { SKYBLUE });
        }
        let center = screen(v, m.pos[self.selected]);
        for (axis, color, label) in AXES {
            let end = center + arm(v, m.pos[self.selected], axis);
            draw_line(center.x, center.y, end.x, end.y, 6., BLACK);
            draw_line(center.x, center.y, end.x, end.y, 3., color);
            draw_circle(end.x, end.y, 9., color);
            draw_text(label, end.x - 4., end.y + 5., 16., BLACK);
        }
        draw_circle_lines(center.x, center.y, 16., 3., ACCENT);
        let x = screen_width() - PANEL + 24.;
        draw_text(
            "1-4 Select   Z Undo   R Reset",
            x,
            screen_height() - 26.,
            16.,
            MUTED,
        );
        if screen_height() > 565. {
            draw_text("S Save    L Load", x, screen_height() - 53., 18., MUTED);
            draw_text(&self.notice, x, screen_height() - 82., 18., ACCENT);
        }
        draw_text("INSPECTOR", x, 36., 18., MUTED);
        draw_text(NAMES[self.selected], x, 78., 30., WHITE);
        draw_text(
            if self.selected == 0 {
                "Orange ring rotates Y"
            } else {
                "Drag surface or light"
            },
            x,
            116.,
            20.,
            MUTED,
        );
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

#[test]
fn dragging_each_axis_recovers_world_translation() {
    let v = Rect::new(20., 60., 900., 600.);
    let origin = Model::default().pos[0];
    for (axis, _, _) in AXES {
        let expected = origin + axis * 0.6;
        let delta = screen(v, expected) - screen(v, origin);
        assert!(
            constrained(v, origin, axis, delta)
                .unwrap()
                .abs_diff_eq(expected, 0.0001)
        );
    }
}

#[test]
fn overlapping_lights_pick_closest_marker() {
    let mut m = Model::default();
    let v = Rect::new(0., 0., 900., 600.);
    m.pos[3] = m.pos[2] + V::X * 0.04;
    assert_eq!(pick(m, v, screen(v, m.pos[3])), Some(3));
    assert_eq!(pick(m, v, screen(v, m.pos[2])), Some(2));
}

#[derive(Default, Copy, Clone)]
pub struct Pointer {
    pub p: Vec2,
    pub pressed: bool,
    pub down: bool,
}
impl Pointer {
    pub fn live() -> Self {
        Self {
            p: mouse_position().into(),
            pressed: is_mouse_button_pressed(MouseButton::Left),
            down: is_mouse_button_down(MouseButton::Left),
        }
    }
    // Fixed pointer path for a repeatable screen recording at 12 frames per second.
    pub fn replay(v: Rect, frame: usize) -> Self {
        let m = Model::default();
        let tick = frame % 60;
        let t = ((tick as f32 - 6.) / 24.).clamp(0., 1.);
        let slider = |y| vec2(screen_width() - PANEL + 24. + 232. * (0.25 + t * 0.67), y);
        let p = match frame / 60 {
            0 => screen(v, m.pos[0]) + 94. * Vec2::from_angle(1.7 * t),
            1 => screen(v, m.pos[1]) + vec2(25., -112.) * t,
            2 => slider(240.),
            3 => screen(v, m.pos[2]) + vec2(290., 62.) * t,
            4 => slider(182.),
            _ => screen(v, m.pos[0]) + arm(v, m.pos[0], V::Y) + vec2(0., -70.) * t,
        };
        Self {
            p,
            pressed: tick == 6,
            down: (6..=30).contains(&tick),
        }
    }
}

#[test]
fn drag_preserves_depth_and_returns_to_origin() {
    let v = Rect::new(20., 60., 900., 600.);
    for i in 0..4 {
        let mut m = Model::default();
        let mut controls = Controls::default();
        let start = screen(v, m.pos[i]);
        controls.pointer = Pointer {
            p: start,
            pressed: true,
            down: true,
        };
        controls.update(&mut m, v);
        let before = m;
        let target = start + vec2(20., -6.);
        controls.pointer = Pointer {
            p: target,
            pressed: false,
            down: true,
        };
        controls.update(&mut m, v);
        assert!(screen(v, m.pos[i]).distance(target) < 0.01);
        assert!(
            (camera().project(before.pos[i]).unwrap().2 - camera().project(m.pos[i]).unwrap().2)
                .abs()
                < 0.001
        );
        controls.pointer.p = start;
        controls.update(&mut m, v);
        assert!(before == m);
    }
}
#[test]
fn front_sphere_occludes_the_mesh() {
    let v = Rect::new(20., 60., 900., 600.);
    let mut m = Model::default();
    let p = screen(v, m.pos[0]);
    let r = ray(v, p);
    m.pos[1] = r.at(5.);
    assert_eq!(pick(m, v, p), Some(1));
}
