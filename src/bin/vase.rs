use glam::{Mat4, Vec2, Vec3};
use renderer::{
    Camera, Material, Plane, PointLight, Scene,
    render::render,
    texture::{CylindricalMap, Texture, TexturedShape},
    vase::{HEIGHT, Vase},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help") {
        println!(
            "cargo run --release --bin vase -- [--preview] [--grid] [--texture PATH.png] [--rotate DEGREES] [--animate]\nOutputs renders/vase/final.png or grid.png; previews have a preview_ prefix. Rotated renders add _rotate_DEGREES. --animate creates a continuously looping browser display."
        );
        return Ok(());
    }
    let mut preview = false;
    let mut animate = false;
    let mut grid = false;
    let mut path = None;
    let mut rotation = 0.0_f32;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--preview" => preview = true,
            "--animate" => animate = true,
            "--grid" => grid = true,
            "--rotate" => {
                i += 1;
                rotation = args
                    .get(i)
                    .ok_or("--rotate requires degrees")?
                    .parse()
                    .map_err(|_| "--rotate requires a number, such as 90 or -45")?;
                if !rotation.is_finite() {
                    return Err("--rotate requires finite degrees".into());
                }
                rotation = rotation.rem_euclid(360.0);
            }
            "--texture" => {
                i += 1;
                path = Some(args.get(i).ok_or("--texture requires a PNG path")?.clone());
            }
            _ => return Err(format!("unknown argument: {}", args[i]).into()),
        }
        i += 1;
    }
    let texture = Texture::load(path.as_deref().unwrap_or(if grid {
        "assets/vase/grid.png"
    } else {
        "assets/vase/pattern.png"
    }))?;
    let (w, h, n) = if preview || animate {
        (240, 300, 1)
    } else {
        (960, 1200, 2)
    };
    let camera = Camera::new(
        Vec3::new(0.0, 4.1, 8.8),
        Vec3::new(0.0, 1.8, 0.0),
        Vec3::Y,
        w as f32 / h as f32,
        33.0,
    );
    if animate {
        let folder = format!(
            "renders/vase/animation_{}",
            if grid { "grid" } else { "pattern" }
        );
        std::fs::create_dir_all(&folder)?;
        // One revolution, excluding the duplicate endpoint for a smooth loop.
        for frame in 0..72 {
            let degrees = rotation + frame as f32 * 5.0;
            let scene = vase_scene(texture.clone(), degrees);
            render(&camera, &scene, w, h, n).save_png(format!("{folder}/frame_{frame:03}.png"))?;
            println!("Rendered animation frame {}/72", frame + 1);
        }
        std::fs::write(
            format!("{folder}/index.html"),
            include_str!("vase-player.html"),
        )?;
        println!(
            "Open {folder}/index.html in your browser. It rotates continuously; Space pauses."
        );
        return Ok(());
    }
    let scene = vase_scene(texture, rotation);
    let film = render(&camera, &scene, w, h, n);
    std::fs::create_dir_all("renders/vase")?;
    let suffix = if rotation == 0.0 {
        String::new()
    } else {
        format!("_rotate_{rotation}")
    };
    let out = format!(
        "renders/vase/{}{}{}.png",
        if preview { "preview_" } else { "" },
        if grid { "grid" } else { "final" },
        suffix
    );
    film.save_png(&out)?;
    println!("Saved {out} ({w} x {h})");
    Ok(())
}

fn vase_scene(texture: Texture, rotation: f32) -> Scene {
    let mut scene = Scene::new();
    scene.ambient = Vec3::splat(0.13);
    scene.background = Vec3::new(0.025, 0.035, 0.05);
    scene.add(TexturedShape {
        shape: Vase::new(
            Mat4::IDENTITY,
            Material::new(Vec3::ONE, Vec3::splat(0.24), 96.0),
        ),
        texture,
        mapping: CylindricalMap::new(Vec2::ZERO, 0.0, HEIGHT).with_rotation(rotation),
    });
    scene.add(Plane::new(
        Mat4::IDENTITY,
        Material::new(Vec3::new(0.09, 0.115, 0.14), Vec3::splat(0.04), 32.0),
    ));
    scene.lights = vec![
        PointLight::new(Vec3::new(-3.5, 6.5, 5.0), Vec3::new(43.0, 40.0, 35.0)),
        PointLight::new(Vec3::new(4.0, 4.5, 2.0), Vec3::new(14.0, 19.0, 26.0)),
        PointLight::new(Vec3::new(0.5, 5.5, -3.0), Vec3::new(24.0, 29.0, 34.0)),
    ];
    scene
}
