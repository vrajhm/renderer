# Three-minute recording guide

Record your own screen and narration. Target 2:50 to stay within three minutes.

0:00–0:30 — Show renders/vase/final.png. Introduce the original hollow baluster
vase and cobalt/ivory/gold pattern. Show the texture image alongside the render.

0:30–1:00 — Run `cargo run --release --bin vase -- --preview --grid`.
Show that the numbers increase left to right and the arrows point upward.
The seam is behind the vase. Four colored bands run from top to bottom.

1:00–1:40 — Open src/texture.rs, CylindricalMap::uv. Explain:
- Use the hit in object space so transforms do not move the pattern.
- atan2(x,z) measures angle around the Y axis.
- u = 0.5 + angle/(2*pi), wrapped into [0,1).
- v = (y-bottom)/(top-bottom), clamped into [0,1].

1:40–2:10 — Show Texture::sample. u selects a column; 1-v selects the image
row because image files start at the top. Decode sRGB to linear light before
shading. The render converts back to sRGB only after averaging pixel samples.

2:10–2:35 — Show TexturedShape::hit. It replaces the diffuse color with the
sampled texel while retaining the specular color and shininess. Show the
existing Blinn-Phong shader in src/material.rs.

2:35–2:50 — Show the original profile in src/vase.rs, then the final render.
Mention that the neck compresses motifs because its circumference is smaller.
Show `cargo test` if time permits; stop recording before 3:00.

In the standalone packaged Source folder, omit `--bin vase` from commands
if desired; vase is the default executable there.

## Extra demonstration: rotate the texture

```sh
cargo run --release --bin vase -- --preview --grid
cargo run --release --bin vase -- --preview --grid --rotate 90
```

Compare `renders/vase/preview_grid.png` with
`renders/vase/preview_grid_rotate_90.png`. The vase and lighting stay in place
while the numbered texture shifts by a quarter turn. Use the grid because the
floral pattern repeats and can make a rotation harder to see.

Say: “I added a rotation control by adding degrees divided by 360 to u.
The remainder operation wraps the coordinate back into zero to one, so the
texture continues across the seam. v stays the same, so the height is unchanged.”

Try `--rotate -45` to shift the other way, or `--rotate 360` for a full turn.
The default remains zero degrees. Rotated images have a separate filename.

## Continuously rotating display

Run `cargo run --release --bin vase -- --animate` once to render a full turn.
Then open `renders/vase/animation_pattern/index.html` in a browser. The texture
rotates forever on the stationary vase. Pause, reverse, or adjust speed using
the controls. It works offline; keep the HTML beside its 72 PNG frames.

For the numbered texture, use `--animate --grid` and open
`renders/vase/animation_grid/index.html`. This makes the motion easier to explain.
Rendering happens once; the browser replays the frames without re-rendering them.
