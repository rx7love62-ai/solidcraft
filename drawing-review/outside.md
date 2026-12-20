# Place drawing views and notes beyond the paper edge

A drafter can use the area around a sheet to arrange views and annotations.

## Behaviour

Separate the canvas interaction area from the paper boundary. Keep shaded content visible where a view crosses the page and preserve detail clipping.

The selected paper size still controls the printed area.

## Validation

Drag a view and note past an edge. Place dimension text below the page. Pan back and select the items again. Check a clipped detail view.

The sheet tests placed views, notes and dimension text beyond the paper and verified the shaded image crossed the paper boundary while respecting the detail window. The placed dimension measured 100 mm. Its text box was entirely below the paper.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](outside.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../outside.patch
git apply ../outside.patch
cargo test --locked -p solidcraft-ui-egui --lib drawing_canvas_places_and_moves_views_and_notes_outside_the_sheet
cargo test --locked -p solidcraft-ui-egui --lib an_open_note_editor_preserves_external_wrap_width_changes_and_saves_an_explicit_clear
cargo test --locked -p solidcraft-ui-egui --lib dimension_tool_places_text_below_the_paper
cargo test --locked -p solidcraft-ui-egui --lib model_shading_crosses_the_paper_edge_but_respects_detail_windows
```

To undo the isolated patch in this checkout use `git apply -R ../outside.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `66ebe3af5b94c3988833b7528f41fdbb5a72e676360463b95a4b729f3e0d269e`

## Evidence

![Shaded view outside the page](images/outside-1.png)

![100 mm dimension below the paper](images/outside-2.png)

![New view placed on the surrounding canvas](images/outside-3.png)

![Off-page dimension at 960 × 600](images/outside-4.png)

