# Interactive ray tracer

Run `cargo run --release --bin editor` from the project root. The window opens on a fixed camera looking at two spheres on a ground plane. The colored light markers and translation handles are viewport overlays.

## Demo walkthrough

1. Drag the teal sphere upward by its surface. The cursor moves it parallel to the camera plane. Objects stop at the floor.
2. Drag the red X, green Y or blue Z arm to move along a single world axis. Watch the shadow move with the object.
3. Drag the gold key light or the blue fill light. Change **Intensity** in the inspector to isolate each light's effect.
4. Select the terracotta sphere. Adjust the linear RGB sliders, raise **Specular**, then increase **Shininess** to narrow the highlight.
5. Pause and watch the resolution and samples per pixel (spp) at the bottom of the window. Press **Z** to undo one gesture or **R** to reset the scene. Reset can also be undone.

Use **1** and **2** to select the spheres and **3** and **4** to select the key and fill lights, even when they overlap. The scene is held in memory for the current session.

## Rendering and input

The main thread projects handles with the same pinhole camera used for rendering. A click tests light markers and traces a single ray for the nearest visible surface. The floor participates in visibility but stays fixed.

Each edit sends a versioned scene snapshot to a background thread. It finishes a 144 × 96 preview even during continuous dragging. Larger passes check for newer work every scanline and skip queued intermediate edits. The window displays the latest available preview and accepts refinements only for the current version.

The preview progresses to 432 × 288, then 1080 × 720, then a 2 × 2 subpixel grid at 1080 × 720. All passes share the CLI pixel sampler, including shadow rays, Blinn–Phong shading and sRGB conversion.

Run `cargo test --release --bin editor` to check picking, translation, cancellation and refinement.
