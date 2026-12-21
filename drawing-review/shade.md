# Show sectioned bodies in shaded drawing views

A shaded drawing section shows the cut model in colour, including an edge overlay when selected.

## Review follow-up

A face selected on the removed side can still colour the surviving piece through the cut’s face history. Closed drawings release the stored cut and invalidate its reuse key. The picture and the lines use the same revision, even when updates are deferred. Writing a held image after its model is released requires a drawing update. DXF avoids image preparation. The regression checks half and offset colours, held SVG export, closing and redrawing.

## Behaviour

Reuse the section state for the picture pass so its triangles represent the same cut as the drawing lines. Resolve the style of the parent view and preserve dimension references when the style changes.

Aligned sections remain unsupported. This change preserves the current export colour policy. The local desktop experiment also tests RGB PNG output.

## Validation

Place a section through a coloured pocket. Switch the parent between linework and shaded styles. Inspect the cut recess, visible edges, hidden strokes and an existing dimension.

The native tests compared section pixels, colour and hidden strokes after changing the inherited style. A boss with a 5 mm radius retained a 10 mm diameter in both placement previews. An unsupported section still rejected the operation without an undo step.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](shade.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../shade.patch
git apply ../shade.patch
cargo test --locked -p solidcraft-engine --lib a_shaded_section_uses_cut_pixels_and_inherits_its_parent_style
cargo test --locked -p solidcraft-engine --lib a_shaded_section_draws_beside_an_aligned_section
cargo test --locked -p solidcraft-engine --lib a_cylinders_drag_on_undrawn_or_invalid_section_is_refused
cargo test --locked -p solidcraft-engine --lib -- a_shaded_section_keeps_the_colour_of_a_face_picked_in_the_removed_half a_deferred_shaded_section_exports_the_cut_that_supplied_its_lines closing_a_shaded_section_releases_its_cut_and_requires_a_redraw_for_pixels
```

To undo the isolated patch in this checkout use `git apply -R ../shade.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `b0533c6ffa4bf8c3df17b9458cd984a9f6e346bb22029fd1b967ed7de1b4f974`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

![Shaded section with visible edges](images/shade-1.png)

![Hidden strokes turned on in the parent](images/shade-2.png)

![Unlit colour with visible edges](images/shade-3.png)

