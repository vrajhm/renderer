# Renderer — materials, lights, and shadows

A Rust CPU ray tracer with transformed spheres and infinite planes, Lambert and
Blinn–Phong materials, two point lights, and hard shadows. All five submission
images contain four spheres on a ground plane at **1024 × 768**.

## Run

```sh
cargo test
cargo run --release
```

The default command writes five PNGs to `renders/stage2/`. It replaces only those
Stage 2 outputs. Four regularly spaced samples per pixel smooth silhouette and
shadow boundaries; the point lights still produce hard geometric shadows.

```sh
cargo run --release -- --preview  # quick 256×192 images in renders/previews/
cargo run --release -- --stage1   # preserved experiments in renders/stage1/
cargo clippy --all-targets -- -D warnings
```

## Submission images

| File | Demonstration |
| --- | --- |
| `01_lambert.png` | Diffuse-only materials, warm key light and cool fill |
| `02_blinn_phong.png` | Same geometry, camera, and lights; specular highlights added |
| `03_warm_cool.png` | Lower warm light and blue light, stronger color and shadow contrast |
| `04_shininess.png` | Same blue diffuse/specular colors; powers 8, 24, 80, 256 from left to right |
| `05_evening.png` | Alternate camera and lower warm key light producing longer shadows |

The assignment describes four images but requests five files. The fifth image
covers the larger requested count. Every scene has exactly two point lights.
Scene parameters live in `src/demo.rs`. The ground has a matte material in all
five images. No image uses painted-in highlights, shadow textures, or AI artwork.

## Follow the code

1. `main.rs` selects full-size, preview, or legacy output and saves each Film.
2. `demo.rs` builds cameras, lights, four spheres, and a ground plane.
3. `render.rs` converts pixel sample locations into camera rays, finds the closest
   hit, calls `shade_pixel`, averages linear colors, then encodes display sRGB.
4. `scene.rs` stores `Vec<Box<dyn Shape>>`. Each boxed object can be a different
   concrete type while exposing the same `hit` operation. The closest ray
   parameter determines visibility, independent of scene order for distinct hits.
5. `shape.rs` defines the `Shape` trait, shared `ShapeData`, cached `Transform`,
   and `Hit`. A hit contains world point, unit normal, ray parameter, front/back
   face flag, and a copy of the material.
6. `sphere.rs` intersects a local unit sphere. `plane.rs` intersects local `y=0`.
   Each shape maps the incoming ray into object space with the inverse transform.
   Ray directions are **not normalized** during this step, preserving `t` across
   local and world space. Normals use inverse-transpose, then normalization.
7. `material.rs` implements `shade_pixel`; `light.rs` defines point lights.
   `film.rs`, `camera.rs`, and `ray.rs` retain the foundations from Stage 1.

## Lighting math

For world point P, unit normal N, unit direction V toward the eye, and each light:

```text
L = normalize(light.position - P)
H = normalize(L + V)
D = max(dot(N, L), 0)
S = max(dot(N, H), 0)^shininess
color = ambient * diffuse
      + sum(visible_light * intensity / distance² * (diffuse * D + specular * S))
```

The direct term is zero when `N·L <= 0`. Setting specular to `(0,0,0)` gives
Lambert shading. A larger exponent makes the specular highlight narrower.
`diffuse`, `specular`, light intensity, and ambient are linear RGB values.
The tiny ambient term is a deliberate constant fill, not global illumination.
The Blinn–Phong lobes are the conventional classroom form, not an energy-normalized
physically based BRDF. The scene values are chosen to limit output clipping;
values outside the display range are clamped before sRGB encoding.

For each light, `Scene::is_shadowed` offsets the hit point by `1e-4 * normal` and
traces toward that light. Any shape intersecting before the light blocks only
that light's contribution. Objects beyond the light do not count. The bias is
chosen for these scenes' world-unit scale; very differently scaled scenes may
need a different bias. Both sides of a plane are hittable, with normals oriented
toward the incident ray. Transparent materials and soft shadows are not included.

## Verification and learning

`cargo test` covers camera corner rays, ray transforms, PNG round trips, sphere
roots, transformed planes, nonuniform-scale normals, mixed-shape depth ordering,
Lambert values, Blinn–Phong highlights, inverse-square falloff, and shadow rays.
Scene tests check all four spheres remain visible and the shininess materials
vary only in exponent. Tests are beside the implementations.

Read `docs/video-script.md` for a three-minute recording guide. The earlier Ray
and Stage 1 teaching notes remain in `docs/stage1.md`; your latest Stage 1 scene
experiments are retained in `src/stage1.rs`.

## Package source files for submission

After generating the final images:

```sh
python3 scripts/package_submission.py
```

This writes `submission/source_code.zip`, containing the Rust source files at the
archive root, Cargo dependency files, and build instructions—no `.git`, `target`,
or IDE/project directory. It also copies the five final PNGs and the video script
to `submission/`. Record your own video using the script and add it to your upload.
The generated submission folder and preview renders are ignored by Git; the five
final Stage 2 PNGs are tracked with the source.
