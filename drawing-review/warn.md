# Identify components shown uncut in a section view

A section now tells the drafter which components remain visible in their original shape after a cut fails.

## Behaviour

Use the existing uncut fallback. Count affected placements and show a bounded sample of names next to the view. Combine repeated names, preserve failures and stale-view indicators and keep the warning out of printed geometry.

A missing hatch and an uncut component are separate conditions. The annotation lists up to three names and truncates long labels.

## Validation

Use a mesh and an ordinary solid in one cut. Check the original mesh outline and warning. Repeat with two placements sharing a name and test cancellation.

The native tests kept the original geometry when the cut could not proceed. Cancellation preserved two placements of Cube and showed their count together. The mixed mesh and solid case kept its drawn status. The UI test kept failure indicators visible alongside the warning. The desktop displayed Guide as the uncut part and only hatched Block.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](warn.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../warn.patch
git apply ../warn.patch
cargo test --locked -p solidcraft-engine --lib uncut_warning_counts_placements_and_bounds_the_names
cargo test --locked -p solidcraft-ui-egui --lib uncut_section_warning_is_painted_beside_the_view_without_hiding_failures
cargo test --locked -p solidcraft-engine --lib section_cut_respects_watch_cancellation
cargo test --locked -p solidcraft-engine --lib a_mesh_body_is_drawn_uncut_and_said_so
```

To undo the isolated patch in this checkout use `git apply -R ../warn.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `f57eb37943e3dc24c7594bafd96e202e254a806f3f03e25404a1ef74a75a5af1`

## Evidence

![Guide is shown uncut while Block is hatched](images/warn-1.png)

![Component warning at 960 × 600](images/warn-2.png)

