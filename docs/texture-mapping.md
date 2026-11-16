# Option 2: textured vase

The assignment requires cylindrical UV mapping, an image-driven Phong diffuse
color, a clear final image, source, and a three-minute demonstration video.
The photo-taking steps are suggestions. Use your own vase and pattern for the
final submission; the repository currently contains only the earlier donut.

Small implementation stages:
1. PNG texture loading and sampling (sRGB decoded to linear light).
2. Object-space cylindrical mapping and a textured Shape wrapper.
3. Sample vase, original pattern, diagnostic grid, and render command.
4. Render validation, packaging, and recording notes.

Existing uncommitted donut changes are preserved and excluded from these commits.
