# Optional patch for dense section profiles

This is a separate experiment on the shared solidcore clipper. PR [#35596](https://github.com/tangency-labs/solidcraft/pull/35596) does not change the kernel. Use [the drawing patch](hatch.md) for the section view setting.

When preparing a polygon with at least 128 edges, the patch sorts closed intervals on one axis. Strictly separated edges cannot intersect. Remaining pairs use the original orientation, intersection and adjacent-edge checks. Sorting and candidate pairs count toward the same work limit. A dense set of overlapping intervals can still reach that limit. The first reason reported for a loop with several defects may change.

## Try it independently

Save [dense-profiles.patch](dense-profiles.patch) one directory above a clean SolidCraft checkout at 040be9a5127482adbe824ff0e2f1ffcc74863475. From the repository root run these commands.

```sh
git apply --check ../dense-profiles.patch
git apply ../dense-profiles.patch
cargo test --manifest-path solidcore/Cargo.toml --locked -p solidcore-kernel --lib line_family
```

To undo just this patch, run `git apply -R ../dense-profiles.patch`. The patch also passed `git apply --check` on the 0.69.0 release and main at `eac23bc95d`.

## Checks on synthetic profiles

A 2,612-edge ellipse exhausted the 2,000,000-unit work budget before the change. The patched clipper drew one 45-degree line through its centre at 4 mm spacing. Swapping two vertices to create a crossing still produced an error. For 112 holed profiles and orientations with 127 to 827 edges, the line endpoints and order matched the original output. All 112 corresponding self-crossing cases were refused.

I ran the line-family module in isolation with Rust on Windows x64. All 115 existing module tests and two added regression tests passed. These checks do not cover the full kernel or a production assembly.

Patch SHA-256 `f8ba4022e414af2abf19ea5eade5969d15e650baa05839edd236e39ad00975ce`

Modified files are `line_family/clip.rs` and `line_family/clip_tests.rs` in solidcore. The [Apache 2.0 license](licenses/solidcore/LICENSE) and [solidcore notices](licenses/solidcore/NOTICE) are included. I used AI assistance for implementation and testing.
