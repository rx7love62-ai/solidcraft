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

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

The independent patches and the combined version passed forward and reverse checks on the review base. Each also passed `git apply --check` on 0.69.0 (`201c9b5c48`) and on `cbdb443303`. A fresh check on main at 1fd6504826 passed for every patch. Checks on newer revisions cover patch compatibility only.

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

The source archive preserves the separate experimental triangle comparison. Apply only the combined patch or a single independent patch to a clean checkout.

Combined patch SHA-256 `7ad7b974aecc79891f7de74d508f90a9ef39b8076c41f8a1fbb074ef75b4ee9e`.
