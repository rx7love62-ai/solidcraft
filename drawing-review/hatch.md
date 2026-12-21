# Offer hatch lines on thin section faces instead of solid fill

Drafters can opt into hatch strokes on narrow section faces where solid fill obscures small features.

## Review follow-up

The serial reference now checks both modes. Gaps on the outside and around holes close only inside the permitted tolerance. Concentric full circles stay analytic. Split arcs can form a circle when they share a centre, radius and winding, connect in order and cover exactly one turn. Ambiguous boundaries keep the ordinary path. Local retries use the kernel’s region bounds. Offset sections keep a common phase.

At half scale the 0.5 mm plate projects to 0.25 mm. The default requires a solid fill. The opt-in path checks clipped strokes. The spline section area must match 90 + sqrt(51) mm² in both modes.

## Behaviour

Start the native app with SOLIDCRAFT_THIN_SECTION_HATCH=1. Clip strokes against the face and its holes. If the common pattern misses a tiny island, centre the pattern locally without moving the cut.

Conventional fill remains the default. Offset sections retain their common pattern phase. Extremely narrow outlines can still touch on screen.

## Validation

Section a narrow plate with a small isolated region and an opening. Compare conventional fill with the opt-in strokes and inspect the opening.

The thin-strip test produced multiple strokes on the long region and a non-zero stroke in the small island. The existing outline-gap test also passed.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](hatch.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../hatch.patch
git apply ../hatch.patch
cargo test --locked -p solidcraft-engine --lib thin_section_hatches_cross_strips_and_small_islands
cargo test --locked -p solidcraft-engine --lib a_solid_hatch_closes_only_gaps_within_the_projection_tolerance
cargo test --locked -p solidcraft-engine --lib -- thin_section_hatches_close_only_tolerated_outer_and_hole_gaps thin_section_hatches_keep_the_exact_annular_gap thin_section_hatches_recognise_only_a_single_continuous_turn parallel_hatches_match_serial_across_many_cut_bodies a_thin_cut_face_is_filled a_thin_section_across_a_spline_round_fills_and_exports
SOLIDCRAFT_THIN_SECTION_HATCH=1 cargo test --locked -p solidcraft-engine --lib -- drawing_view::hatch::tests a_thin_
```

To undo the isolated patch in this checkout use `git apply -R ../hatch.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `299737b4b922d07efd076c60247f1e2498c6e7db89c217415bca4334978212df`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

![Conventional fill on thin sections](images/hatch-1.png)

![Hatch strokes with the option enabled](images/hatch-2.png)

