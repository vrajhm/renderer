# CS 116A Final Project — Interactive Ray Tracer

Drag a light and watch the shadow move. A Rust CPU ray tracer produces a small preview while you edit, then refines it when you pause. Macroquad handles window input, overlays and texture display.

![Jade mesh and terracotta sphere under two point lights](renders/studio/hero.png)

## Build and run

Use a current stable Rust toolchain with Cargo and a desktop session for the editor. Run these commands from the repository root. The first build downloads the locked dependencies. The scene is generated in Rust and needs no external assets.

```sh
cargo run --release --locked --bin editor
cargo test --release --locked
cargo run --release --locked --bin gallery
```

The gallery runs without a window. It overwrites the six main PNGs in `renders/studio/` and prints three timing runs to stdout. To save a new measurement separately, append `> timing-new.csv` to the gallery command.

## Controls

| Action | Input |
| --- | --- |
| Move an object or point light | Drag its surface or the gold or blue marker |
| Translate along one world axis | Drag a red X, green Y or blue Z handle |
| Rotate the jade mesh about Y | Drag the orange ring |
| Select through an overlap | Press 1 for jade, 2 for the sphere, 3 for key light or 4 for fill light |
| Edit the selected item | Drag the RGB, specular, shininess or light intensity sliders |
| Undo a gesture or reset the scene | Z or R, respectively |
| Save or load | S overwrites `studio.scene` in the current directory. L restores it. |

The floor and camera stay fixed. The wireframe and light markers are editor overlays.

## Progressive rendering

![Editor during a rotation](renders/studio/selection.png)

The original renderer waits for the entire image. The editor sends a versioned scene snapshot to a background thread. The worker finishes the small preview even during a drag so continuous input cannot cancel every preview. During larger passes it checks for new edits after each row. The window discards outdated refinements.

| First preview | Final pass |
| --- | --- |
| ![144 by 96 preview](renders/studio/preview.png) | ![1080 by 720 final image](renders/studio/after.png) |

The [blocking reference](renders/studio/before.png) and [progressive result](renders/studio/after.png) use the same camera and four samples per pixel. Their decoded RGB values matched exactly. The difference is how soon the first image becomes available. The [hero](renders/studio/hero.png) uses 2160 × 1440 and nine samples per pixel.

**Edge artifact.** One center sample per pixel produces visible steps along the sphere. A 2 × 2 sample grid averages four linear colors before conversion to sRGB. This reduces the steps without changing the geometry. Compare the [one-sample frame](renders/studio/aliasing.png) with the [four-sample frame](renders/studio/after.png). Both crops below start at pixel (590, 340) and measure 180 × 120.

| One sample | Four samples |
| --- | --- |
| ![Stepped silhouette](renders/studio/edge1.png) | ![Smoothed silhouette](renders/studio/edge4.png) |

## Measurements

Median elapsed time from sending the scene to receiving each image, over [three release runs](renders/studio/timing.csv) on a 2.3 GHz Intel Core i7 MacBook Pro. One render worker traced 32 triangles, one sphere and a plane under two point lights. Times are cumulative and exclude PNG encoding and display.

| Resolution | Samples per pixel | Time since request |
| --- | ---: | ---: |
| 144 × 96 | 1 | 9.80 ms |
| 432 × 288 | 1 | 94.36 ms |
| 1080 × 720 | 1 | 614.67 ms |
| 1080 × 720 | 4 | 2509.81 ms |

Run `cargo run --release --locked --bin editor -- --measure` to replay six pointer gestures. In a separate 360-frame run with capture disabled, 146 scene changes produced a median window frame interval of 16.67 ms and a 95th percentile of 17.52 ms. This measures window cadence. It does not measure input-to-display latency.

## Course topics and source map

- **Camera projection and picking** — [camera.rs](src/camera.rs) and [controls.rs](src/bin/editor/controls.rs) project handles, find the nearest visible hit and preserve forward depth during free dragging.
- **Mesh rendering** — [model.rs](src/bin/editor/model.rs) constructs two staggered octagons and their caps. [polymesh.rs](src/polymesh.rs) intersects indexed triangles after a bounding-box test.
- **Materials, lighting and shadows** — [material.rs](src/material.rs) evaluates Blinn–Phong shading. [scene.rs](src/scene.rs) offsets shadow rays to avoid self-intersection and stops them at the light.
- **Multithreading and sampling** — [worker.rs](src/bin/editor/worker.rs) schedules the passes. [main.rs](src/bin/editor/main.rs) polls completed frames. [render.rs](src/render.rs) shares the pixel sampler with the blocking renderer. [gallery.rs](src/bin/gallery.rs) reproduces the comparison.

## Research

1. B. Shneiderman. [Direct Manipulation: A Step Beyond Programming Languages](https://doi.org/10.1109/MC.1983.1654471). *Computer*, 1983. The editor gives visual feedback during a drag and reverses the full gesture with one undo.
2. G. M. Nielson and D. R. Olsen. [Direct Manipulation Techniques for 3D Objects Using 2D Locator Devices](https://doi.org/10.1145/319120.319134). *Workshop on Interactive 3D Graphics*, 1986. The editor resolves ambiguous mouse depth by constraining motion to a plane or a world axis.
3. L. Bergman, H. Fuchs, E. Grant and S. Spach. [Image Rendering by Adaptive Refinement](https://doi.org/10.1145/15886.15889). *SIGGRAPH*, 1986. The editor adopts early visual feedback with a fixed sequence of whole-image passes. It does not choose regions adaptively.

---

## Earlier coursework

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
