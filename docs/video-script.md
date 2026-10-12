# Three-minute project walkthrough

Record your screen with your own narration. These sections target 3:00 total;
rehearse once and adjust pauses to your speaking pace. Open the five PNGs and
source tabs before starting. The script is a recording aid, not a finished video.

## 0:00–0:25 — Show the images

**On screen:** `01_lambert.png`, followed by `02_blinn_phong.png`.

“This is my Rust ray tracer. Each of these images contains four spheres on a
ground plane, rendered at 1024 by 768 pixels with two point lights. The first
image uses Lambert diffuse shading. The second uses the same camera, geometry,
and lights, but adds Blinn–Phong highlights. Comparing them isolates what the
specular term changes.”

## 0:25–0:55 — Explain the shape architecture

**On screen:** `shape.rs` (`Shape`, `ShapeData`, `Hit`), then `scene.rs`.

“The scene stores a vector of boxed Shape trait objects. This lets spheres and
planes share one intersection loop. Each shape contains a material and a
transform. The hit record carries the ray parameter, world-space intersection
point, surface normal, face orientation, and material. The scene keeps the
closest valid hit, so object order does not decide which surface is visible.”

## 0:55–1:25 — Explain transforms and intersections

**On screen:** `sphere.rs::hit`, `plane.rs::hit`, and `Transform::world_normal`.

“To simplify intersection math, I transform each ray into the object's local
space. A sphere becomes a unit sphere and uses a quadratic equation. A plane
becomes y equals zero, so its intersection is a division. I preserve the ray
direction's length during transformation so the same parameter works in world
space. Normals use the inverse-transpose matrix, which keeps them perpendicular
under nonuniform scaling.”

## 1:25–1:55 — Explain materials and shininess

**On screen:** `material.rs::shade_pixel`, followed by `04_shininess.png`.

“The material contains diffuse color, specular color, and shininess. Lambert
uses the normal-light dot product. Blinn–Phong adds the normal-halfway-vector
dot product raised to the shininess power. Zero specular color gives Lambert.
These four blue spheres have identical diffuse and specular values. From left
to right their powers are eight, twenty-four, eighty, and two hundred fifty-six.
The highlights become narrower as the power increases.”

## 1:55–2:25 — Explain shadows

**On screen:** `03_warm_cool.png`, then `scene.rs::is_shadowed`.

“For each point light, I cast a shadow ray from the surface toward the light.
An intersection before the light blocks its contribution. I offset the starting
point slightly along the normal to prevent self-shadow artifacts, and stop at
the light so objects behind it cannot block it. The lights are tested separately,
which is why some shadows still receive the other light's color.”

## 2:25–3:00 — Show rendering, tests, and the final view

**On screen:** `render.rs`, run `cargo test`, then show `05_evening.png`.

“The renderer takes four samples per pixel and averages their colors in linear
space before converting to sRGB for the PNG. Tests cover camera rays, transformed
intersections, normal correctness, shading values, and shadow edge cases. Scene
tests also check visibility and material settings. This final view changes the
camera and lowers the warm light, making the shadows longer. Running cargo run
with the release flag regenerates all five submission images.”
