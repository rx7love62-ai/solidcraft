# Use the configured mouse pan gesture on drawing sheets

People who customise mouse navigation can pan a drawing with the same gesture they use in 3D.

## Behaviour

Resolve the active preset and custom bindings in the sheet interaction. Fit also finishes the previous wheel gesture so an outstanding wheel delta cannot undo the fit.

Rotation stays a 3D operation. The tests use application input events and do not cover every physical mouse or driver.

## Validation

Select the SOLIDWORKS preset. Drag with the middle button and check the displacement. Repeat with a modified binding, then fit during a scroll and zoom again.

A middle-button pan moved the test view by 80 × 40 points without changing scale. With Shift required, the unmodified drag moved it by zero and the modified drag by 80 × 40. Fit cleared the previous gesture and accepted the next wheel input.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](mouse.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../mouse.patch
git apply ../mouse.patch
cargo test --locked -p solidcraft-ui-egui --lib drawing_middle_drag_uses_the_preset_and_custom_mouse_bindings
cargo test --locked -p solidcraft-ui-egui --lib fit_sheet_stops_the_last_wheel_gesture_and_accepts_the_next_one
cargo test --locked -p solidcraft-ui-egui --lib navigation_tools_do_not_drag_drawing_views
```

To undo the isolated patch in this checkout use `git apply -R ../mouse.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `2c98734db26f2774e6bfcee5bc4c85d6fb4ef6449bb4ab07c6e270ecc5cb55d8`

## Evidence

![Fitted sheet at 1280 × 720](images/mouse-1.png)

![After the middle-button drag](images/mouse-2.png)

![Wheel zoom at 960 × 600](images/mouse-3.png)

