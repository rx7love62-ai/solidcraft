# Drawings: Share mesh buffers when preparing assembly views

When several assembly views use the same part, the initial projection and the drawing cache can share the mesh buffers. This avoids copying the same vertices and triangles just to retain them for another view.

Related to [the original drawing report](https://github.com/tangency-labs/solidcraft/issues/32755#issuecomment-7859456164). This builds on the reuse of unchanged bodies in [#25856](https://github.com/tangency-labs/solidcraft/issues/25856). The change here starts at buffer ownership during the first preparation.

## Work avoided

Keep one shared allocation for the mesh and separate the visibility, tangent and join decisions for each request. Trim display metadata only on uniquely owned meshes. Keep adjacency available to later views and account for it in the cache. Charge projection geometry consistently on both the cached and fresh paths.

Cap newly staged cache entries at 256 MiB during preparation. One-shot exports stage no cache entries. Existing projection limits and the rules for sharing part definitions and placements still apply. Dropping a cached entry must leave any live scene usable.

## What the tests check

Create a box and a translated occurrence. Prepare three views with tangent edges off, on and off. Require one mesh and two placements, pointer identity between the scene and cache and across requests, matching triangle and byte counts, and the same classifications as uncached preparation. Evict the cache and inspect the still-live mesh.

## Local results

All three focused tests passed. Two placements used one mesh. Three requests with tangent edges off, on and off shared the same mesh allocation with the cache. The fresh and shared paths agreed on projection byte counts, triangle counts and edge flags. Dropping the cache left the live geometry intact.

The combined drawing changes passed 1,650 tests on 0.68.0 with 0 failures and 4 ignored probes. All 12 focused checks passed again in a separate filtered run. Workspace Clippy passed with warnings denied. I stopped the broader workspace test build at stage 17 of 20 to limit disk and memory usage. The full CI suite remains unverified.

Unique parts still need tessellation. The checks establish shared allocations and equivalent output. They do not measure peak process memory or time to first touch.

## Apply to a clean checkout

Base revision [201c9b5c48](https://github.com/tangency-labs/solidcraft/commit/201c9b5c48b2152d06dd20e73df838708d1becda). The individual patch applied, reversed and reapplied cleanly. I also checked the combined patch for all five proposals. I started on 0.68.0 at `c82cfd7df3`. The 0.69.0 release merge left all 14 source paths in this series unchanged. I applied the patches to 0.69.0, compared the contents with the tested sources and found no conflicts.

Download the [source patch](initial.patch) into the checkout. Its SHA-256 is `a5638448dd53aa104e8c8c4fcf080a1523de0628c1051465fa539a5161e7578f`.

```powershell
git apply --check initial.patch
git apply initial.patch
cargo test --locked --config profile.test.package.solidcraft-engine.opt-level=0 -p solidcraft-engine --lib -- a_drawing_shares_mesh_buffers_but_classifies_each_view_separately sharing_and_budget_fallback_produce_the_same_placed_edges a_body_kept_unchanged_is_not_meshed_again
```

To run the larger drawing regression set, use `cargo test --locked --config profile.test.package.solidcraft-engine.opt-level=0 -p solidcraft-engine --lib -- --test-threads=4 drawing mesh_lines::`.

## Files changed

- `crates/engine/src/mesh_lines/meshes.rs`
- `crates/engine/src/mesh_lines/scene.rs`
