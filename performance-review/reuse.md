# Drawings: Use one section cut from placement through the first drawing

When a drafter places a section, SolidCraft can check contact, position the view and draw it for the first time with the same cut.

Related to [the original drawing report](https://github.com/tangency-labs/solidcraft/issues/32755#issuecomment-7859456164). PR [#35595](https://github.com/tangency-labs/solidcraft/issues/35595) skips some solids within a full cut. This patch removes repeat passes across the command and first drawing. Either change can be reviewed independently.

## Work avoided

Measure the staged section once. Moving the origin on paper leaves the cut unchanged. Pass the complete result to the existing section cache after successful creation. On the first drawing the cache checks the section line, source state and visible bodies again.

The shortcut requires an automatically updated drawing, resolved placement and no pending moves. Partial cuts and failures keep the normal retry path. Changing the cutting line invalidates the prepared result. A cancelled command must leave both the drawing and prepared cache unchanged.

## What the tests check

Count whole section passes in the command and first drawing together. The expected count is one for a full section with automatic placement, a half section with explicit placement and an offset section with automatic placement. Compare the returned boundary and serialized scene with a fresh drawing. Edit the line before drawing and require a new cut. Cancel a separate creation and check that it leaves no staged result.

## Local results

All three focused tests passed. The counter recorded one whole section pass through the first drawing for each of the full, half and offset cases. Each resulting scene matched a fresh build byte for byte. Editing before the first drawing forced a new cut. Cancellation left the original drawing intact.

The combined drawing changes passed 1,650 tests on 0.68.0 with 0 failures and 4 ignored probes. All 12 focused checks passed again in a separate filtered run. Workspace Clippy passed with warnings denied. I stopped the broader workspace test build at stage 17 of 20 to limit disk and memory usage. The full CI suite remains unverified.

A whole section pass can contain many solid operations. The counter measures passes, so it cannot establish an end-to-end time ratio.

## Apply to a clean checkout

Base revision [201c9b5c48](https://github.com/tangency-labs/solidcraft/commit/201c9b5c48b2152d06dd20e73df838708d1becda). The individual patch applied, reversed and reapplied cleanly. I also checked the combined patch for all five proposals. I started on 0.68.0 at `c82cfd7df3`. The 0.69.0 release merge left all 14 source paths in this series unchanged. I applied the patches to 0.69.0, compared the contents with the tested sources and found no conflicts.

Download the [source patch](reuse.patch) into the checkout. Its SHA-256 is `da5c82a768e5af47f27df1a4657419b277e153a8f0c7871db5f79224d44d65c6`.

```powershell
git apply --check reuse.patch
git apply reuse.patch
cargo test --locked --config profile.test.package.solidcraft-engine.opt-level=0 -p solidcraft-engine --lib -- a_new_sections_cut_reaches_its_first_drawing editing_a_section_before_its_first_drawing_discards_the_original_cut cancelling_a_new_section_leaves_no_cut_for_the_first_drawing
```

To run the larger drawing regression set, use `cargo test --locked --config profile.test.package.solidcraft-engine.opt-level=0 -p solidcraft-engine --lib -- --test-threads=4 drawing mesh_lines::`.

## Files changed

- `crates/engine/src/cmd/drawing_view.rs`
- `crates/engine/src/drawing_scene.rs`
- `crates/engine/src/drawing_scene_tests.rs`
- `crates/engine/src/drawing_view.rs`
