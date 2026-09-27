# Renderer: Ray

The assignment source and its unit tests are in `src/ray.rs`. It uses
`glam = "0.30"` for `Vec3` and `Mat4`, declared in `Cargo.toml`.

Run `cargo test` for the tests and `cargo run` for a small example.

## Learning steps (one commit each)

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

Try predicting the example's output before running it. Then change the direction
to `(0, 0, -1)` and see why `t` measures distance only for unit-length directions.
