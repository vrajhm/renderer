# Renderer: flat-color spheres

Run `cargo test` to execute the 31 unit tests. Run `cargo run` from the project
directory to generate three 1024×768 PNGs in `renders/` (existing outputs are
replaced). `cargo run --release` renders the same scene with compiler optimization.

## Stage 1 submission

- `src/camera.rs`: pinhole camera, basis construction, and viewplane ray tests.
- `src/film.rs`: RGB pixel storage, accessors, PNG export, and PNG round-trip test.
- `src/sphere.rs`: sphere color and quadratic ray intersection, with hit tests.
- `src/render.rs`: pixel-center sampling, closest-hit selection, and scene setup.
- `src/main.rs`: writes `renders/front.png`, `renders/right.png`, and `renders/left.png`.

Keep `src/ray.rs`, `src/lib.rs`, `Cargo.toml`, and `Cargo.lock` with the source if
submitting a runnable project. Dependencies are `glam` and `image` (PNG only).
The images use only three constant sphere colors and a constant background.

## Stage 1 learning steps

1. **Camera.** Compute `forward = normalize(target - eye)`,
   `right = normalize(forward × up_hint)`, and `up = right × forward`.
   A viewplane one unit away has half-height `tan(vertical_fov / 2)` and
   half-width `aspect * half_height`. The ray direction is
   `forward + (2s - 1) * half_width * right + (2t - 1) * half_height * up`.
   FOV inputs use degrees; trigonometry uses radians. The four-corner test uses
   a 90° square viewplane, whose corners give directions `(±1, ±1, -1)`.
2. **Film.** Each pixel stores `[red, green, blue]` as three `u8` values.
   `set_pixel` uses `&mut self` because it changes storage; `get_pixel` only
   borrows with `&self`. `save_png` returns a `Result`, allowing `main` to
   propagate file errors with `?`. The round-trip test reloads the saved PNG and
   compares every pixel, including its row and column.
3. **Sphere.** Substitute `p = o + t*d` into `|p - center|² = radius²`.
   With `oc = o - center`, this gives `a = d·d`, `half_b = oc·d`, and
   `c = oc·oc - radius²`. The discriminant is `half_b² - a*c`; a negative
   value means no hit. Test the smaller root first, then the larger root.
   `Option<Hit>` expresses either a valid point and parameter or `None`.
   Keeping `a` instead of assuming it equals one supports non-unit directions.
4. **Render.** For pixel `(x, y)`, use `s = (x + 0.5) / width` and
   `t = 1 - (y + 0.5) / height`. The half-pixel offset samples the center;
   the vertical flip converts top-down image rows to bottom-up camera coordinates.
   Start with the background and an infinite closest parameter, then replace
   them whenever a nearer sphere is hit. No scene sorting is necessary.

The same sphere positions are used for every image. All cameras look toward
`(0, 0.35, -0.7)` with world up `(0, 1, 0)`, aspect `4/3`, and vertical FOV `42°`:

| Image | Camera eye |
| --- | --- |
| Front | `(0, 1, 8)` |
| Right | `(5, 2.5, 7)` |
| Left | `(-4, 3, 7)` |

The render tests check that all three spheres are visible and that rays hit
multiple spheres in every view. Reversing the scene array must produce identical
pixels. Try predicting which sphere covers another before opening each image.

## Earlier Ray assignment

The assignment source and its unit tests are in `src/ray.rs`. It uses
`glam = "0.30"` for `Vec3` and `Mat4`, declared in `Cargo.toml`.

### Learning steps (one commit each)

1. **Construction, accessors, and evaluation.** `Ray` stores private origin and
   direction fields. `Self` means `Ray` inside its implementation. Methods take
   `&self` to borrow an existing ray, and the accessors return copies of `Vec3`.
   `at(t)` computes `origin + t * direction`. For origin `(1, 2, 3)` and direction
   `(0, 0, -2)`, `at(0.5)` is `(1, 2, 2)`.
2. **Transforms and printing.** A point has homogeneous coordinate `w = 1`, so
   translation affects origin. A direction has `w = 0`, so translation does not
   affect direction. Rotation and scaling affect both. `transform` returns a new
   ray and accepts affine matrices, not perspective projections. Keeping direction
   unnormalized preserves the parameter `t`. Implementing `Display` enables
   `println!("{ray}")` and `ray.to_string()`; `fmt::Result` propagates formatting
   errors to the caller.
3. **Tests and example.** `#[cfg(test)]` includes the test module only in test
   builds. Each `#[test]` function checks a behavior. Rotation uses approximate
   comparisons because floating-point trigonometry introduces rounding errors.
   The combined-transform test verifies that transforming `at(t)` agrees with
   evaluating the transformed ray at the same `t`.

For the earlier example, change direction from `(0, 0, -2)` to `(0, 0, -1)`
and calculate `at(0.5)` again to see why `t` measures distance only for unit-length
directions.
