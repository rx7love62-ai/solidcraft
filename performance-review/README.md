# SolidCraft drawing and STEP performance changes

Each proposal is an independent source change against [upstream 201c9b5c48](https://github.com/tangency-labs/solidcraft/commit/201c9b5c48b2152d06dd20e73df838708d1becda). Use the individual patch for an isolated review. The combined patch incorporates the four drawing proposals, including the shared drawing files. Apply it only to a clean base.

| Proposal | Review notes | Patch |
| --- | --- | --- |
| Drawings: Reuse mesh visibility when switching hidden lines off and on | [Review](occl.md) | [Apply](occl.patch) |
| Drawings: Use one section cut from placement through the first drawing | [Review](reuse.md) | [Apply](reuse.patch) |
| Drawings: Skip distant strokes when highlighting and picking lines | [Review](hover.md) | [Apply](hover.patch) |
| Drawings: Share mesh buffers when preparing assembly views | [Review](initial.md) | [Apply](initial.patch) |

[Combined source patch for the four drawings proposals](combined.patch) · [Checksums](SHA256SUMS)

The four drawing patches passed the local drawing and mesh regression filters on 0.68.0 and 0.69.0. The earlier STEP worker trial is separate from this set. Its original source and report are kept only for reference while the in-process reader is being evaluated.

This archive contains source patches and review notes. No customer designs or executable binaries are included.
