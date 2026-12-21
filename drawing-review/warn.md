# Identify components shown uncut in a section view

A section now tells the drafter which components remain visible in their original shape after a cut fails.

## Review follow-up

The detail warning includes only placements whose strokes remain inside the window. Grouping uses cleaned names. Regressions cover repeated parts, control characters, long names, clipping, current and stale warnings, their counts, and the bounds of every label. The warning ID and pending translation already matched. Running the paint test first in a fresh process reproduced the untranslated ID. The test now installs the application catalogs before drawing. The same test passes in isolation.

## Behaviour

Use the existing uncut fallback. Count affected placements and show a bounded sample of names next to the view. Combine repeated names, preserve failures and stale-view indicators and keep the warning out of printed geometry.

A missing hatch and an uncut component are separate conditions. The annotation lists up to three names and truncates long labels.

## Validation

Use a mesh and an ordinary solid in one cut. Check the original mesh outline and warning. Repeat with two placements sharing a name and test cancellation.

The native tests kept the original geometry when the cut could not proceed. Cancellation preserved two placements of Cube and showed their count together. The mixed mesh and solid case kept its drawn status. The UI test kept failure indicators visible alongside the warning. The desktop displayed Guide as the uncut part and only hatched Block.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](warn.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../warn.patch
git apply ../warn.patch
cargo test --locked -p solidcraft-engine --lib uncut_warning_counts_placements_and_bounds_the_names
cargo test --locked -p solidcraft-ui-egui --lib uncut_section_warning_is_painted_beside_the_view_without_hiding_failures
cargo test --locked -p solidcraft-engine --lib section_cut_respects_watch_cancellation
cargo test --locked -p solidcraft-engine --lib a_mesh_body_is_drawn_uncut_and_said_so
cargo test --locked -p solidcraft-engine --lib -- a_section_detail_reports_only_the_uncut_parts_in_its_window uncut_warning_counts_placements_and_bounds_the_names
cargo test --locked -p solidcraft-ui-egui --lib uncut_section_warning_is_painted
```

To undo the isolated patch in this checkout use `git apply -R ../warn.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `21e5b296fd2c6e6eb4aa3db33d9adbef6d7c6c28b36723a1303a431925627933`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

![Guide is shown uncut while Block is hatched](images/warn-1.png)

![Component warning at 960 × 600](images/warn-2.png)

