# Skip full-section cuts for solids entirely on the discarded side

A full section can omit solids that are safely beyond the cutting plane before building a cutting tool.

## Behaviour

Compare conservative bounds against the plane with the model and fitting tolerances. Only the removed side can return early. A retained solid still needs the original history and placement-dependent meshing.

Meshes, surfaces, missing bounds and uncertain distances retain the existing path. The saving depends on how many parts lie on the discarded side.

## Validation

Cut a cube below, across and above its extent. Include both tangent faces and near misses. Compare the classification with the ordinary section path.

For a 10 mm cube spanning Z = 0 to 10 mm, the 11 mm plane returned Away. The −1 mm and 5 mm planes, both tangent planes and near misses 0.000000000001 mm from the faces all stayed on the original path. The early return changes work skipped, so this test checks the decision directly.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](cut.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../cut.patch
git apply ../cut.patch
cargo test --locked -p solidcraft-engine --lib full_section_skips_only_boxes_clear_of_the_plane
```

To undo the isolated patch in this checkout use `git apply -R ../cut.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `485cfc4c27652d5dd039c7e788aee0f33d3960ac6c04b83a29a1d039a04878a5`

## Evidence

No visual change is expected. The boundary test verifies precisely which solids can skip the section constructor.

