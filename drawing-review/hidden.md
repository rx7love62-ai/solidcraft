# Choose the hidden edge when dimensioning overlapping lines

A drafter can choose the back edge when a visible stroke covers its projection.

## Review follow-up

Covered circular edges keep one pick per analytic arc, with the original model reference. Elliptical and sampled segments cannot be mistaken for a circle. The per-view limit counts each retained span. The regression picks the rear cylinder rim in each quadrant. The translation has an attribution entry.

## Behaviour

Enable **Prefer hidden lines** in Dimension on an ordinary view that shows hidden edges. A shared picker now uses that choice for hover and selection. The drawing keeps the model reference. The default stays with the front edge.

The extra paths are limited to ordinary views. Reusing their full lengths across section, break or detail boundaries could select a clipped edge.

## Validation

Put two different lengths on the same projected line. Compare the selected dimension with and without the option, then edit the part and verify the reference.

In the overlap test, a front-edge pick measured 45 mm. With the option enabled the same position measured the 64 mm rear edge. The reference matched its exposed segment. The hover updated without a pointer move and closing the tool restored normal selection. At 960 × 600 I hid the browser panel and panned to keep the pick clear of the dimension panel.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](hidden.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../hidden.patch
git apply ../hidden.patch
cargo test --locked -p solidcraft-engine --lib hidden_dimension_priority_names_the_model_edge_under_a_cover
cargo test --locked -p solidcraft-ui-egui --lib hidden_dimension_priority_is_local_to_the_tool_and_its_hover
cargo test --locked -p solidcraft-engine --lib -- covered_picks_keep_both_quarters_of_a_circle_but_no_ellipse_or_sampled_path hidden_dimension_priority_picks_the_covered_circle_in_each_quadrant
```

To undo the isolated patch in this checkout use `git apply -R ../hidden.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `c0bda7c2a4929c6e117837069b9e2d59f2e756a31162b961fb95e540f136257d`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

![Front edge measures 45 mm](images/hidden-1.png)

![Rear edge measures 64 mm at the same position](images/hidden-2.png)

![Dimension panel before choosing hidden lines](images/hidden-3.png)

![Preview with Prefer hidden lines enabled](images/hidden-4.png)

![Rear dimension at 960 × 600](images/hidden-5.png)

