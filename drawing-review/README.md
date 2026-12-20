# Drawing improvements for SolidCraft

Implementation by @rx7love62-ai with AI-assisted development and testing. Base revision [`040be9a512`](https://github.com/tangency-labs/solidcraft/commit/040be9a5127482adbe824ff0e2f1ffcc74863475).

| Area | Technical report | Independent patch |
|---|---|---|
| 1 | [Choose the hidden edge when dimensioning overlapping lines](hidden.md) | [hidden.patch](hidden.patch) |
| 2 | [Show sectioned bodies in shaded drawing views](shade.md) | [shade.patch](shade.patch) |
| 3 | [Place centre marks and centre lines on split circular arcs](centres.md) | [centres.patch](centres.patch) |
| 4 | [Use the configured mouse pan gesture on drawing sheets](mouse.md) | [mouse.patch](mouse.patch) |
| 5 | [Skip full-section cuts for solids entirely on the discarded side](cut.md) | [cut.patch](cut.patch) |
| 6 | [Offer hatch lines on thin section faces instead of solid fill](hatch.md) | [hatch.patch](hatch.patch) |
| 7 | [Place drawing views and notes beyond the paper edge](outside.md) | [outside.patch](outside.patch) |
| 8 | [Start a section from an existing straight line with Shift-click](edge.md) | [edge.patch](edge.patch) |
| 9 | [Return unused occlusion work when a drawing chunk finishes](limits.md) | [limits.patch](limits.patch) |
| 10 | [Identify components shown uncut in a section view](warn.md) | [warn.patch](warn.patch) |

## Combined reproduction

The [combined patch](combined.patch) includes all ten changes on the same base. Start with a clean checkout and apply it once. Independent patches overlap in the drawing scene, tool state and tests. Applying all ten in sequence may need conflict resolution.

The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.
I ran the native checks on `aedad533f4` and verified patch application and reversal after the unrelated Forms update. GUI examples use the combined drawing build. The final work-accounting adjustment was checked in the engine suite. Local `cargo xtask ci` passed 15 of 20 stages and stopped at workspace Clippy on Windows because `record_all` is unused in the unchanged `apps/solidcraft/src/space_mouse.rs:415`. Later stages did not run.

All illustrations use synthetic designs. The full local desktop build contains additional experimental changes. Timings from that build do not measure these individual changes.
