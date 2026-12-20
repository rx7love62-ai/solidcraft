# SolidCraft drawing and STEP performance changes

Each proposal is an independent source change against [upstream 201c9b5c48](https://github.com/tangency-labs/solidcraft/commit/201c9b5c48b2152d06dd20e73df838708d1becda). Use the individual patch for an isolated review. The combined patch incorporates all five, including the shared drawing files. Apply it only to a clean base.

| Proposal | Review notes | Patch |
| --- | --- | --- |
| Drawings: Reuse mesh visibility when switching hidden lines off and on | [Review](occl.md) | [Apply](occl.patch) |
| Drawings: Use one section cut from placement through the first drawing | [Review](reuse.md) | [Apply](reuse.patch) |
| Drawings: Skip distant strokes when highlighting and picking lines | [Review](hover.md) | [Apply](hover.patch) |
| Drawings: Share mesh buffers when preparing assembly views | [Review](initial.md) | [Apply](initial.patch) |
| STEP import: Select pinned Windows x64 workers for cold reads on compatible CPUs | [Review](cpu.md) | [Apply](cpu.patch) |

[Combined source patch](combined.patch) · [Checksums](SHA256SUMS)

The notes describe local checks and their limits. They exclude customer models, executable binaries and private logs. The source changes do not require a saved-file migration.
