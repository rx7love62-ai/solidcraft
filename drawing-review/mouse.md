# Use the configured mouse pan gesture on drawing sheets

People who customise mouse navigation can pan a drawing with the same gesture they use in 3D.

## Review follow-up

The sheet resolves the latched tool first. With Orbit latched, alternate left-button Pan or Zoom bindings leave drawing objects draggable. The middle-button pan override applies only to the drawing sheet. A flat-pattern dialog opened from that tab retains its own navigation.

## Behaviour

Resolve the active preset and custom bindings in the sheet interaction. Fit also finishes the previous wheel gesture so an outstanding wheel delta cannot undo the fit.

Rotation stays a 3D operation. The tests use application input events and do not cover every physical mouse or driver.

## Validation

Select the SOLIDWORKS preset. Drag with the middle button and check the displacement. Repeat with a modified binding, then fit during a scroll and zoom again.

A middle-button pan moved the test view by 80 × 40 points without changing scale. With Shift required, the unmodified drag moved it by zero and the modified drag by 80 × 40. Fit cleared the previous gesture and accepted the next wheel input.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](mouse.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../mouse.patch
git apply ../mouse.patch
cargo test --locked -p solidcraft-ui-egui --lib drawing_middle_drag_uses_the_preset_and_custom_mouse_bindings
cargo test --locked -p solidcraft-ui-egui --lib fit_sheet_stops_the_last_wheel_gesture_and_accepts_the_next_one
cargo test --locked -p solidcraft-ui-egui --lib navigation_tools_do_not_drag_drawing_views
cargo test --locked -p solidcraft-ui-egui --lib -- navigation_allows_drawing_drags_with_orbit_latched_in_design flat_pages_pan_and_zoom_with_the_same_bindings_but_never_orbit drawing_middle_drag_uses_the_preset_and_custom_mouse_bindings
```

To undo the isolated patch in this checkout use `git apply -R ../mouse.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `539fe8369b5491ffb9b98ff3f0e7e679984103f498f65e835c8fcd40feec41c6`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

![Fitted sheet at 1280 × 720](images/mouse-1.png)

![After the middle-button drag](images/mouse-2.png)

![Wheel zoom at 960 × 600](images/mouse-3.png)

