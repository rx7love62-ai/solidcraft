# Drawings: Skip distant strokes when highlighting and picking lines

Moving the pointer over a dense drawing can highlight the nearest model line without testing every stroke in the view. Clicking uses the same search.

Related to [the original drawing report](https://github.com/tangency-labs/solidcraft/issues/32755#issuecomment-7859456164). This targets hit testing after the view exists. PR [#33110](https://github.com/tangency-labs/solidcraft/issues/33110) concerns the first click. Other drawing changes touching the Owners initializer should preserve its lazy index when merged.

## Work avoided

Build a bounding volume hierarchy on the first pick in a large view. Index runs of strokes in local paper coordinates and use the current pick tolerance for each query. Measure the remaining candidates with the existing distance calculation. If two lines tie, the one painted last still wins.

Views below 256 items keep the scan. Larger views use at most 32,768 boxes per picked view, with consecutive strokes grouped into runs as needed. Missing usable bounds or a failed index build fall back to the scan. Moving a view preserves the index. Regenerating its lines replaces it.

## What the tests check

Compare the selected stroke and distance with a full scan for 1,300 point and tolerance combinations in a 1,027-item view. A local query must visit fewer than 64 items. Check arcs, a multi-piece line, ownerless decoration and a distance tie. Exercise the last partial run at item 32,769, then move and regenerate a view and compare hover with click.

## Local results

All three `indexed_line_picks_` tests passed. The index agreed with a full scan for all 1,300 queries. One local query visited fewer than 64 of 1,027 items. The last partial group in a 32,769-item view remained pickable. Moving and redrawing the view preserved the expected hover and click behavior.

The combined drawing changes passed 1,650 tests on 0.68.0 with 0 failures and 4 ignored probes. All 12 focused checks passed again in a separate filtered run. Workspace Clippy passed with warnings denied. I stopped the broader workspace test build at stage 17 of 20 to limit disk and memory usage. The full CI suite remains unverified.

The index costs time and memory on the first pick. In views with many overlapping bounds, more candidates reach the exact distance calculation.

## Apply to a clean checkout

Base revision [201c9b5c48](https://github.com/tangency-labs/solidcraft/commit/201c9b5c48b2152d06dd20e73df838708d1becda). The individual patch applied, reversed and reapplied cleanly. I also checked the combined patch for all five proposals. I started on 0.68.0 at `c82cfd7df3`. The 0.69.0 release merge left all 14 source paths in this series unchanged. I applied the patches to 0.69.0, compared the contents with the tested sources and found no conflicts.

Download the [source patch](hover.patch) into the checkout. Its SHA-256 is `4d2ca78bf9e3c6c74891476684d8dbeb726286b6400a5ce5b9cea6c51127bed9`.

```powershell
git apply --check hover.patch
git apply hover.patch
cargo test --locked --config profile.test.package.solidcraft-engine.opt-level=0 -p solidcraft-engine --lib -- indexed_line_picks_
```

To run the larger drawing regression set, use `cargo test --locked --config profile.test.package.solidcraft-engine.opt-level=0 -p solidcraft-engine --lib -- --test-threads=4 drawing mesh_lines::`.

## Files changed

- `crates/engine/src/drawing_scene.rs`
- `crates/engine/src/drawing_scene_tests.rs`
