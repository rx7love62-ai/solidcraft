# Choose hatch lines on thin section faces

The [drawing patch](hatch.patch) contains the complete change in [PR #35596](https://github.com/tangency-labs/solidcraft/pull/35596) through `37c250e0a3`. It includes the section control, drawing data, translations and tests. The optional [dense-profile experiment](dense-profiles.md) is separate.

## Try it

Save [hatch.patch](hatch.patch) one directory above a clean checkout of SolidCraft at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Run these commands from the repository root.

```sh
git apply --check ../hatch.patch
git apply ../hatch.patch
cargo test --locked -p solidcraft-doc -p solidcraft-engine -p solidcraft-ui-egui --lib -- thin_section a_thin_cut parallel_hatches_match_serial a_solid_hatch
```

To undo this patch in that checkout, run `git apply -R ../hatch.patch`. The patch is for source builds. It leaves the installed application unchanged.

## Check the drawing

1. Make a full section through a thin plate. Open **Edit View** on the section and leave **Hatch thin faces** clear. Thin regions use conventional solid fill.
2. Check **Hatch thin faces** and choose **Apply**. Compare the sheet with PDF and DXF. One Undo restores the old setting.
3. Save with the choice enabled. Open the file in 0.69.0. The older version draws the section with solid fill. When saved again there, the drawing keeps the section IDs and pending format entry. Reopen it with the change to see the hatch lines again.

0.69.0 protects a section referenced by the new setting against deletion. To remove that section, open it in a version that understands the setting.

Offset sections retain a common pattern across their legs. A section that cannot be hatched reliably reports the reason. Very narrow outlines may still appear to touch at low zoom.

The screenshots show a synthetic 1 mm plate with three openings in the headless egui test harness. The first two use the same zoom.

![Solid fill with Hatch thin faces clear](images/edit-view-off.png)

![Hatch strokes with Hatch thin faces selected](images/edit-view-on.png)

[The section editor at 960 by 640](images/edit-view-small.png)

## Local checks

On Windows x64, 2,559 tests matching the drawing filter passed across the document (489), engine (1,612) and egui (458) libraries. Eight measurement tests were marked ignored. The 24 focused checks covered eight more cases outside that filter. No tests failed. The export regression compares the extra PDF and DXF strokes with the sheet and checks the section area in both modes.

I saved two synthetic plates using the new control. The official 0.69.0 Windows x64 CLI drew both with solid fill. Saving there, with or without renaming the section, then reopening in the changed build restored 27 strokes on the plain plate and eight on the plate with three openings. An original 0.69.0 file kept solid fill. I checked the desktop warning in the release source.

Patch SHA-256 `38d6b94a6986f84bd38f836bdda460add1733d030a4f6086745cbc082377b87a`

Source changes are available under [MIT](licenses/LICENSE-MIT) or [Apache 2.0](licenses/LICENSE-APACHE). See the [project notices](licenses/NOTICE) and [brand terms](licenses/LICENSE-BRAND) for the application shown in the review. I used AI assistance for implementation and testing.
