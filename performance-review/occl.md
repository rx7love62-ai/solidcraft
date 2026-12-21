# Drawings: Reuse mesh visibility when switching hidden lines off and on

When a drafter turns hidden lines off and back on in the same mesh view, the sheet can reuse the visibility calculation from the first drawing.

Related to [the original drawing report](https://github.com/tangency-labs/solidcraft/issues/32755#issuecomment-7859456164). This covers the mesh projection path. The exact projection work in [#25986](https://github.com/tangency-labs/solidcraft/issues/25986) and the work accounting in [#35590](https://github.com/tangency-labs/solidcraft/issues/35590) are separate.

## Work avoided

Keep the projected intervals before merging strokes. Filter those intervals for the requested mode, then run the usual merge in its original order. A hidden edge can affect where a visible edge splits and which model edge owns an overlap. Simply hiding the dashed strokes after merging would lose that distinction.

Only a successful model-only projection with hidden lines enabled can supply both modes. A first visible-only drawing incurs no hidden-line pass. Sections, references and sketch overlays retain their existing paths. A model or placement change, different axes, chord tolerance or tangent settings prevent stale reuse. The sheet retains up to four projections within 64 MiB and accounts for them in its 512 MiB retained-data budget.

## What the tests check

Force the mesh path, retire the scene, then switch visibility off and on. Check that the mesh scene stays released and that the lines, covered flags and projection counts match fresh calculations. Drop the budget to zero and require a fresh build. Change the model, placements, axes and sampling. Check the ownership of a pair of overlapping edges.

## Local results

All three `mesh_intervals_` tests passed. A reference-only hidden-line preference on a sheet without reference bodies now leaves the first visible projection alone. The regression checks that the first real hidden-line request still has to build its intervals. After a hidden-line projection, switching the mode off and back on required zero mesh scene rebuilds while the intervals were retained. Lines, covered flags and projection statistics matched fresh results. Eviction and changes to the view or model forced fresh work.

On Windows x64, the four drawing proposals together passed 1,651 engine tests on 0.68.0 and the same 1,651 on 0.69.0. Both runs had zero failures and four ignored tests. I used the drawing and mesh filters. These results cover local regression tests. Full workspace CI remains unverified.

The first hidden-line calculation still runs. Reuse depends on the view remaining eligible and its intervals fitting the budget.

## Apply to a clean checkout

Base revision [201c9b5c48](https://github.com/tangency-labs/solidcraft/commit/201c9b5c48b2152d06dd20e73df838708d1becda). I checked the source patch in both directions, reapplied it and compared its files byte for byte. The combined patch also applies to the upstream snapshot at `cbdb443303`.

Download the [source patch](occl.patch) into the checkout. Its SHA-256 is `b5c281dee49a0b076c0ae6f819999c138c1cc94684291b0b8cee91389db842b2`.

```powershell
git apply --check occl.patch
git apply occl.patch
cargo test --locked --config profile.test.package.solidcraft-engine.opt-level=0 -p solidcraft-engine --lib -- mesh_intervals_
```

To run the larger drawing regression set, use `cargo test --locked --config profile.test.package.solidcraft-engine.opt-level=0 -p solidcraft-engine --lib -- --test-threads=4 drawing mesh_lines::`.

## Files changed

- `crates/engine/src/drawing_view_exact.rs`
- `crates/engine/src/drawing_view_lines.rs`
- `crates/engine/src/mesh_lines/mod.rs`
- `crates/engine/src/mesh_lines/projection.rs`
- `crates/engine/src/mesh_lines/scene.rs`
