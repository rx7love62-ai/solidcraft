# Start a section from an existing straight line with Shift-click

A drafter can reuse the endpoints of a straight line when starting a drawing section.

## Review follow-up

Only valid straight strokes participate in distance ranking. A short segment can no longer hide a usable model edge or a longer stroke in the same sketch. The regression covers both choices, with an ineligible 0.1 mm segment closer to the pointer. Length and nearest-end checks use existing solidcore geometry helpers.

## Behaviour

With Section View active, Shift-click an eligible projected line or sheet sketch stroke, then choose the side and place the view. A plain first click retains manual drawing. Shift on the second click still constrains the direction.

The operation takes endpoints at placement time. It adds no persistent sketch constraint and preserves the drawing format.

## Validation

Try a pocket edge and a sheet sketch. Cancel and repeat. Place the section, undo and redo it. Try a short stroke and a curve as negative controls.

The projected edge and sheet sketch tests took the selected endpoints, retained the parent and allowed cancellation. Curves and short strokes were refused. At 960 × 600 I panned so the placement click landed on the canvas clear of the tool panel. A scripted attempt behind that panel timed out. The unobstructed run passed at both sizes.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](edge.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../edge.patch
git apply ../edge.patch
cargo test --locked -p solidcraft-ui-egui --lib shift_click_a_sheet_sketch_for_a_section_then_cancel_or_choose_the_side
cargo test --locked -p solidcraft-ui-egui --lib existing_section_line_uses_only_the_shown_pocket_edge_of_the_chosen_view
cargo test --locked -p solidcraft-ui-egui --lib a_section_line_rejects_curves_and_short_strokes
cargo test --locked -p solidcraft-ui-egui --lib -- a_short_sketch_stroke_cannot_hide_a_projected_edge_or_a_line_in_the_same_sketch
```

To undo the isolated patch in this checkout use `git apply -R ../edge.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `68751b5c7d79dbd3df04c0be37606b9cc9cc5239e7c3f8d4fa6e340d442b4cae`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

![Shift-click selects both endpoints](images/edge-1.png)

![Section placed on the chosen side](images/edge-2.png)

![Section command showing both gestures](images/edge-3.png)

![Section made from a hidden edge](images/edge-4.png)

![Existing line at 960 × 600](images/edge-5.png)

![Manual section still available at 960 × 600](images/edge-6.png)

