# CS 116A Final Project — Interactive Ray Tracer

Drag a light and watch the shadow move. A Rust CPU ray tracer produces a small preview while you edit, then refines it when you pause. Macroquad handles window input, overlays and texture display.

![Jade mesh and terracotta sphere under two point lights](renders/studio/hero.png)

## Build and run

Use a current stable Rust toolchain with Cargo and a desktop session for the editor. Run these commands from the repository root. The first build downloads the locked dependencies. The scene is generated in Rust and needs no external assets.

```sh
cargo run --release --locked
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

The original renderer waits for the entire image. The editor sends a versioned scene snapshot to a background thread. The editor renders three passes. A coordinator distributes rows to up to six CPU threads. They finish the small preview even during a drag so continuous input cannot cancel every preview. During larger passes they check for new edits before claiming each row. The editor skips the full-resolution single-sample pass. The gallery renders it separately for the aliasing comparison. The window discards outdated refinements.

| First preview | Final pass |
| --- | --- |
| ![144 by 96 preview](renders/studio/preview.png) | ![1080 by 720 final image](renders/studio/after.png) |

The [blocking reference](renders/studio/before.png) and [progressive result](renders/studio/after.png) use the same camera and four samples per pixel. Their decoded RGB values matched exactly. The difference is how soon the first image becomes available. The [hero](renders/studio/hero.png) uses 2160 × 1440 and nine samples per pixel.

**Edge artifact.** One center sample per pixel produces visible steps along the sphere. A 2 × 2 sample grid averages four linear colors before conversion to sRGB. This reduces the steps without changing the geometry. Compare the [one-sample frame](renders/studio/aliasing.png) with the [four-sample frame](renders/studio/after.png). Both crops below start at pixel (590, 340) and measure 180 × 120.

| One sample | Four samples |
| --- | --- |
| ![Stepped silhouette](renders/studio/edge1.png) | ![Smoothed silhouette](renders/studio/edge4.png) |

## Measurements

Median elapsed time from sending the scene to receiving each image, over [three release runs](renders/studio/timing-parallel.csv) on a 2.3 GHz Intel Core i7 MacBook Pro. Six render threads traced 32 triangles, one sphere and a plane under two point lights. Times are cumulative and exclude PNG encoding and display.

| Resolution | Samples per pixel | Time since request |
| --- | ---: | ---: |
| 144 × 96 | 1 | 3.65 ms |
| 432 × 288 | 1 | 25.38 ms |
| 1080 × 720 | 4 | 514.92 ms |

The [original four-pass benchmark](renders/studio/timing.csv) used one rendering thread. It is retained for the poster and slides.

Run `cargo run --release --locked --bin editor -- --measure` to replay six pointer gestures. In a separate 360-frame run with capture disabled, 146 scene changes produced a median window frame interval of 16.73 ms and a 95th percentile of 21.84 ms. This measures window cadence. It does not measure input-to-display latency.

## Course topics and source map

- **Camera projection and picking** — [camera.rs](src/camera.rs) and [controls.rs](src/bin/editor/controls.rs) project handles, find the nearest visible hit and preserve forward depth during free dragging.
- **Mesh rendering** — [model.rs](src/bin/editor/model.rs) constructs two staggered octagons and their caps. [polymesh.rs](src/polymesh.rs) intersects indexed triangles after a bounding-box test.
- **Materials, lighting and shadows** — [material.rs](src/material.rs) evaluates Blinn–Phong shading. [scene.rs](src/scene.rs) offsets shadow rays to avoid self-intersection and stops them at the light.
- **Multithreading and sampling** — [worker.rs](src/bin/editor/worker.rs) schedules the passes. [main.rs](src/bin/editor/main.rs) polls completed frames. [render.rs](src/render.rs) shares the pixel sampler with the blocking renderer. [gallery.rs](src/bin/gallery.rs) reproduces the comparison.

## Research

1. B. Shneiderman. [Direct Manipulation: A Step Beyond Programming Languages](https://doi.org/10.1109/MC.1983.1654471). *Computer*, 1983. The editor gives visual feedback during a drag and reverses the full gesture with one undo.
2. G. M. Nielson and D. R. Olsen. [Direct Manipulation Techniques for 3D Objects Using 2D Locator Devices](https://doi.org/10.1145/319120.319134). *Workshop on Interactive 3D Graphics*, 1986. The editor resolves ambiguous mouse depth by constraining motion to a plane or a world axis.
3. L. Bergman, H. Fuchs, E. Grant and S. Spach. [Image Rendering by Adaptive Refinement](https://doi.org/10.1145/15886.15889). *SIGGRAPH*, 1986. The editor adopts early visual feedback with a fixed sequence of whole-image passes. It does not choose regions adaptively.
