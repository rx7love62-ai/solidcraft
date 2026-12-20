# Show sectioned bodies in shaded drawing views

A shaded drawing section shows the cut model in colour, including an edge overlay when selected.

## Behaviour

Reuse the section state for the picture pass so its triangles represent the same cut as the drawing lines. Resolve the style of the parent view and preserve dimension references when the style changes.

Aligned sections remain unsupported. This change preserves the current export colour policy. The local desktop experiment also tests RGB PNG output.

## Validation

Place a section through a coloured pocket. Switch the parent between linework and shaded styles. Inspect the cut recess, visible edges, hidden strokes and an existing dimension.

The native tests compared section pixels, colour and hidden strokes after changing the inherited style. A boss with a 5 mm radius retained a 10 mm diameter in both placement previews. An unsupported section still rejected the operation without an undo step.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](shade.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../shade.patch
git apply ../shade.patch
cargo test --locked -p solidcraft-engine --lib a_shaded_section_uses_cut_pixels_and_inherits_its_parent_style
cargo test --locked -p solidcraft-engine --lib a_shaded_section_draws_beside_an_aligned_section
cargo test --locked -p solidcraft-engine --lib a_cylinders_drag_on_undrawn_or_invalid_section_is_refused
```

To undo the isolated patch in this checkout use `git apply -R ../shade.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `f6dedd473ffff5aef78d0f1aa681403fccc7ae09c156a055428b75445f668b82`

## Evidence

![Shaded section with visible edges](images/shade-1.png)

![Hidden strokes turned on in the parent](images/shade-2.png)

![Unlit colour with visible edges](images/shade-3.png)

