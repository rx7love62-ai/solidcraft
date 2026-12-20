# Choose the hidden edge when dimensioning overlapping lines

A drafter can choose the back edge when a visible stroke covers its projection.

## Behaviour

Enable **Prefer hidden lines** in Dimension on an ordinary view that shows hidden edges. A shared picker now uses that choice for hover and selection. The drawing keeps the model reference. The default stays with the front edge.

The extra paths are limited to ordinary views. Reusing their full lengths across section, break or detail boundaries could select a clipped edge.

## Validation

Put two different lengths on the same projected line. Compare the selected dimension with and without the option, then edit the part and verify the reference.

In the overlap test, a front-edge pick measured 45 mm. With the option enabled the same position measured the 64 mm rear edge. The reference matched its exposed segment. The hover updated without a pointer move and closing the tool restored normal selection. At 960 × 600 I hid the browser panel and panned to keep the pick clear of the dimension panel.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](hidden.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../hidden.patch
git apply ../hidden.patch
cargo test --locked -p solidcraft-engine --lib hidden_dimension_priority_names_the_model_edge_under_a_cover
cargo test --locked -p solidcraft-ui-egui --lib hidden_dimension_priority_is_local_to_the_tool_and_its_hover
```

To undo the isolated patch in this checkout use `git apply -R ../hidden.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `7846d9fa45df791e50a48adea35875e4fcbf956cc01d6c2d4f1962719995860b`

## Evidence

![Front edge measures 45 mm](images/hidden-1.png)

![Rear edge measures 64 mm at the same position](images/hidden-2.png)

![Dimension panel before choosing hidden lines](images/hidden-3.png)

![Preview with Prefer hidden lines enabled](images/hidden-4.png)

![Rear dimension at 960 × 600](images/hidden-5.png)

