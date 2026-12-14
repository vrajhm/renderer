use crate::model::{Model, camera};
use glam::Vec3;

pub fn encode(m: Model) -> String {
    let mut out = format!("studio-v1 {} {} {}\n", m.yaw, m.power[0], m.power[1]);
    for p in m.pos {
        out += &format!("{} {} {}\n", p.x, p.y, p.z);
    }
    for mat in m.surface {
        let d = mat.diffuse;
        out += &format!(
            "{} {} {} {} {}\n",
            d.x, d.y, d.z, mat.specular.x, mat.shininess
        );
    }
    out
}

pub fn decode(s: &str) -> Option<Model> {
    let mut words = s.split_whitespace();
    if words.next()? != "studio-v1" {
        return None;
    }
    let mut read = |lo: f32, hi: f32| {
        words
            .next()?
            .parse::<f32>()
            .ok()
            .filter(|v| (lo..=hi).contains(v))
    };
    let mut m = Model {
        yaw: read(-1e6, 1e6)?,
        ..Model::default()
    };
    for power in &mut m.power {
        *power = read(0., 30.)?;
    }
    for (p, min_y) in m.pos.iter_mut().zip([1., 0.75, 0.1, 0.1]) {
        *p = Vec3::new(read(-30., 30.)?, read(min_y, 30.)?, read(-30., 30.)?);
        let (s, t, d) = camera().project(*p)?;
        if !(0.0..=1.).contains(&s) || !(0.0..=1.).contains(&t) || !(2.9..=18.1).contains(&d) {
            return None;
        }
    }
    for mat in &mut m.surface {
        mat.diffuse = Vec3::new(read(0., 1.)?, read(0., 1.)?, read(0., 1.)?);
        mat.specular = Vec3::splat(read(0., 1.)?);
        mat.shininess = read(1., 200.)?;
    }
    words.next().is_none().then_some(m)
}
#[test]
fn round_trip_and_reject_invalid_files() {
    let mut m = Model {
        yaw: -1.2,
        ..Model::default()
    };
    m.power[0] = 0.;
    let s = encode(m);
    assert!(decode(&s) == Some(m));
    assert!(decode(&s.replace("-1.2", "NaN")).is_none());
    assert!(decode(&s[..15]).is_none());
}
