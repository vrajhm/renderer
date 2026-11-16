//! Original hollow surface of revolution, intersected as short conical sections.
use crate::{Hit, Material, Ray, Shape, ShapeData};
use glam::{Mat4, Vec3};

pub const HEIGHT: f32 = 3.6;
const STEPS: usize = 180;
const THICKNESS: f32 = 0.085;

/// Baluster silhouette: foot, broad belly, narrow neck, and flared lip.
pub fn radius(y: f32) -> f32 {
    let profile = [
        (0.0, 0.62),
        (0.18, 0.66),
        (1.15, 1.12),
        (1.75, 1.06),
        (2.85, 0.43),
        (3.22, 0.43),
        (3.6, 0.62),
    ];
    for pair in profile.windows(2) {
        let [(a, ra), (b, rb)] = [pair[0], pair[1]];
        if y <= b {
            let t = ((y - a) / (b - a)).clamp(0.0, 1.0);
            return ra + (rb - ra) * t * t * (3.0 - 2.0 * t);
        }
    }
    0.62
}

struct Section {
    y0: f32,
    y1: f32,
    r0: f32,
    slope: f32,
    inner: bool,
}

pub struct Vase {
    data: ShapeData,
    sections: Vec<Section>,
}
impl Vase {
    pub fn new(transform: Mat4, material: Material) -> Self {
        let mut sections = Vec::new();
        for inner in [false, true] {
            let bottom = if inner { 0.12 } else { 0.0 };
            for i in 0..STEPS {
                let y0 = bottom + (HEIGHT - bottom) * i as f32 / STEPS as f32;
                let y1 = bottom + (HEIGHT - bottom) * (i + 1) as f32 / STEPS as f32;
                let inset = if inner { THICKNESS } else { 0.0 };
                sections.push(Section {
                    y0,
                    y1,
                    r0: radius(y0) - inset,
                    slope: (radius(y1) - radius(y0)) / (y1 - y0),
                    inner,
                });
            }
        }
        Self {
            data: ShapeData::new(transform, material),
            sections,
        }
    }
}
impl Shape for Vase {
    fn data(&self) -> &ShapeData {
        &self.data
    }
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let local = self.data.transform.local_ray(ray);
        let o = local.origin();
        let d = local.direction();
        let mut closest = t_max;
        let mut result = None;
        // Outer wall and recessed inner wall. The mouth remains open.
        // Reject rays outside the local bounding box before solving sections.
        let mut near = t_min.max(0.0);
        let mut far = t_max;
        for axis in 0..3 {
            let lo = if axis == 1 { 0.0 } else { -1.12 };
            let hi = if axis == 1 { HEIGHT } else { 1.12 };
            if d[axis] == 0.0 {
                if o[axis] < lo || o[axis] > hi {
                    return None;
                }
            } else {
                let a = (lo - o[axis]) / d[axis];
                let b = (hi - o[axis]) / d[axis];
                near = near.max(a.min(b));
                far = far.min(a.max(b));
                if near > far {
                    return None;
                }
            }
        }
        for &Section {
            y0,
            y1,
            r0,
            slope,
            inner,
        } in &self.sections
        {
            let r = r0 + slope * (o.y - y0);
            let dr = slope * d.y;
            let a = d.x * d.x + d.z * d.z - dr * dr;
            let b = 2.0 * (o.x * d.x + o.z * d.z - r * dr);
            let c = o.x * o.x + o.z * o.z - r * r;
            let roots = if a.abs() < 1e-10 {
                if b.abs() < 1e-10 {
                    continue;
                }
                [-c / b, -c / b]
            } else {
                let disc = b * b - 4.0 * a * c;
                if disc < 0.0 {
                    continue;
                }
                // Stable quadratic roots, including nearly tangent rays.
                let q = -0.5 * (b + disc.sqrt().copysign(b));
                if q == 0.0 {
                    [-b / (2.0 * a); 2]
                } else {
                    [q / a, c / q]
                }
            };
            for t in roots {
                let p = local.at(t);
                if t.is_finite() && t >= t_min.max(0.0) && t <= closest && p.y >= y0 && p.y <= y1 {
                    let delta = 0.001;
                    let smooth_slope = (radius((p.y + delta).min(HEIGHT))
                        - radius((p.y - delta).max(0.0)))
                        / ((p.y + delta).min(HEIGHT) - (p.y - delta).max(0.0));
                    let radial = Vec3::new(p.x, 0.0, p.z).normalize_or_zero();
                    let n = Vec3::new(radial.x, -smooth_slope, radial.z)
                        * if inner { -1.0 } else { 1.0 };
                    closest = t;
                    result = Some(self.data.hit_record(ray, t, n));
                }
            }
        }
        if d.y.abs() > 1e-8 {
            for (y, lo, hi, normal) in [
                (0.0, 0.0, radius(0.0), -Vec3::Y),
                (0.12, 0.0, radius(0.12) - THICKNESS, Vec3::Y),
                (HEIGHT, radius(HEIGHT) - THICKNESS, radius(HEIGHT), Vec3::Y),
            ] {
                let t = (y - o.y) / d.y;
                let p = local.at(t);
                let r = p.x.hypot(p.z);
                if t >= t_min.max(0.0) && t <= closest && r >= lo && r <= hi {
                    closest = t;
                    result = Some(self.data.hit_record(ray, t, normal));
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_mouth_inner_floor_and_outer_wall() {
        let vase = Vase::new(Mat4::IDENTITY, Material::lambert(Vec3::ONE));
        let floor = vase
            .hit(&Ray::new(Vec3::new(0.0, 5.0, 0.0), -Vec3::Y), 0.0, 10.0)
            .unwrap();
        assert!((floor.point.y - 0.12).abs() < 1e-5);
        let wall = vase
            .hit(&Ray::new(Vec3::new(0.0, 1.15, 4.0), -Vec3::Z), 0.0, 10.0)
            .unwrap();
        assert!((wall.point.z - radius(1.15)).abs() < 0.001);
        assert!(wall.normal.is_finite());
        assert!(
            vase.hit(&Ray::new(Vec3::new(2.0, 5.0, 0.0), -Vec3::Y), 0.0, 10.0)
                .is_none()
        );
    }
}
