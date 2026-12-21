# Skip full-section cuts for solids entirely on the discarded side

A full section can omit solids that are safely beyond the cutting plane before building a cutting tool.

## Review follow-up

The engine asks the kernel to classify the whole box. The normal cutter and conservative shortcut share Aabb3::half_space_side. Skipping requires clearance beyond every applicable tolerance. Contact and uncertain cases still run the cutter, preserving its history. The geometry regression covers each margin and invalid bounds.

## Behaviour

Compare conservative bounds against the plane with the model and fitting tolerances. Only the removed side can return early. A retained solid still needs the original history and placement-dependent meshing.

Meshes, surfaces, missing bounds and uncertain distances retain the existing path. The saving depends on how many parts lie on the discarded side.

## Validation

Cut a cube below, across and above its extent. Include both tangent faces and near misses. Compare the classification with the ordinary section path.

For a 10 mm cube spanning Z = 0 to 10 mm, the 11 mm plane returned Away. The −1 mm and 5 mm planes, both tangent planes and near misses 0.000000000001 mm from the faces all stayed on the original path. The early return changes work skipped, so this test checks the decision directly.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](cut.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../cut.patch
git apply ../cut.patch
cargo test --locked -p solidcraft-engine --lib full_section_skips_only_boxes_clear_of_the_plane
cargo test --locked -p solidcraft-engine --lib -- full_section_skips_only_boxes_clear_of_the_plane
cargo test --locked --manifest-path solidcore/Cargo.toml -p cad-geom --lib
```

To undo the isolated patch in this checkout use `git apply -R ../cut.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `97478abe8cc0a2bef8bad93861891fa79bd764afe3bf56349b4902e996e555df`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

No visual change is expected. The boundary test verifies precisely which solids can skip the section constructor.

