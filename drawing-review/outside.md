# Place drawing views and notes beyond the paper edge

A drafter can use the area around a sheet to arrange views and annotations.

## Behaviour

Separate the canvas interaction area from the paper boundary. Keep shaded content visible where a view crosses the page and preserve detail clipping.

The selected paper size still controls the printed area.

## Main compatibility

The off-sheet text test now sits before the view-edge test, keeping the dimension snapping test from main intact. The placement code has not changed.

## Validation

Drag a view and note past an edge. Place dimension text below the page. Pan back and select the items again. Check a clipped detail view.

The sheet tests placed views, notes and dimension text beyond the paper and verified the shaded image crossed the paper boundary while respecting the detail window. The placed dimension measured 100 mm. Its text box was entirely below the paper.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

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

SHA-256 `edd31fa65a366a829c56aded21faa53524189e3bb0b40e66cc4d6e1ab9a55e4b`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

![Shaded view outside the page](images/outside-1.png)

![100 mm dimension below the paper](images/outside-2.png)

![New view placed on the surrounding canvas](images/outside-3.png)

![Off-page dimension at 960 × 600](images/outside-4.png)

