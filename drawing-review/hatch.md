# Offer hatch lines on thin section faces instead of solid fill

Drafters can opt into hatch strokes on narrow section faces where solid fill obscures small features.

## Behaviour

Start the native app with SOLIDCRAFT_THIN_SECTION_HATCH=1. Clip strokes against the face and its holes. If the common pattern misses a tiny island, centre the pattern locally without moving the cut.

Conventional fill remains the default. Offset sections retain their common pattern phase. Extremely narrow outlines can still touch on screen.

## Validation

Section a narrow plate with a small isolated region and an opening. Compare conventional fill with the opt-in strokes and inspect the opening.

The thin-strip test produced multiple strokes on the long region and a non-zero stroke in the small island. The existing outline-gap test also passed.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](hatch.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../hatch.patch
git apply ../hatch.patch
cargo test --locked -p solidcraft-engine --lib thin_section_hatches_cross_strips_and_small_islands
cargo test --locked -p solidcraft-engine --lib a_solid_hatch_closes_only_gaps_within_the_projection_tolerance
```

To undo the isolated patch in this checkout use `git apply -R ../hatch.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `be47733216d263013b2aa3a4a7f816d71755ace2b062d83e3ed0c8365c9f8aa5`

## Evidence

![Conventional fill on thin sections](images/hatch-1.png)

![Hatch strokes with the option enabled](images/hatch-2.png)

