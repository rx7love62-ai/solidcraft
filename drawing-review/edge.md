# Start a section from an existing straight line with Shift-click

A drafter can reuse the endpoints of a straight line when starting a drawing section.

## Behaviour

With Section View active, Shift-click an eligible projected line or sheet sketch stroke, then choose the side and place the view. A plain first click retains manual drawing. Shift on the second click still constrains the direction.

The operation takes endpoints at placement time. It adds no persistent sketch constraint and preserves the drawing format.

## Validation

Try a pocket edge and a sheet sketch. Cancel and repeat. Place the section, undo and redo it. Try a short stroke and a curve as negative controls.

The projected edge and sheet sketch tests took the selected endpoints, retained the parent and allowed cancellation. Curves and short strokes were refused. At 960 × 600 I panned so the placement click landed on the canvas clear of the tool panel. A scripted attempt behind that panel timed out. The unobstructed run passed at both sizes.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](edge.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../edge.patch
git apply ../edge.patch
cargo test --locked -p solidcraft-ui-egui --lib shift_click_a_sheet_sketch_for_a_section_then_cancel_or_choose_the_side
cargo test --locked -p solidcraft-ui-egui --lib existing_section_line_uses_only_the_shown_pocket_edge_of_the_chosen_view
cargo test --locked -p solidcraft-ui-egui --lib a_section_line_rejects_curves_and_short_strokes
```

To undo the isolated patch in this checkout use `git apply -R ../edge.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `602ba2b768c7dbf6c01a11cb5331493ef5753f46fd68cec424d9e7ca81c8270c`

## Evidence

![Shift-click selects both endpoints](images/edge-1.png)

![Section placed on the chosen side](images/edge-2.png)

![Section command showing both gestures](images/edge-3.png)

![Section made from a hidden edge](images/edge-4.png)

![Existing line at 960 × 600](images/edge-5.png)

![Manual section still available at 960 × 600](images/edge-6.png)

