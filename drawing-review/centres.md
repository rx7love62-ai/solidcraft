# Place centre marks and centre lines on split circular arcs

A drafter can mark the centre of a semicircle even if a model split the rim into several edges.

## Review follow-up

Distinct picks stay distinct even when their projected centres coincide. A zero-length centre line is refused without changing history. Each arm of a centre mark now extends from the projected rim, so paper overshoot stays correct after rotation and scaling. The kernel applies placement and cad-geom computes the projected distances. For a face-on variable fillet, the radial dimension and the mark both use the circle determined by the end tangents. I reproduced the R3 mark at 2.998451 mm on Windows. The existing variable-fillet test now passes unchanged, including the R3 and R5 centres, radii and displayed dimensions.

## Behaviour

Recover the circular model centre and project it into the drawing for manual centre tools. Oblique circular edges may appear elliptical on paper. Radius and pitch-circle measurements keep their face-on requirements.

The change requires a recoverable model arc. It does not infer a circle from an arbitrary chord.

## Validation

Create a plate with a split semicircular rim. Mark a half arc in front and oblique views, then join two centres. Check that an edge-on projection cannot supply an ambiguous centre.

The tests resolved the projected centre of a split circular model edge for both tools and checked that oblique radius dimensions stayed unavailable.

I checked the revised patches together on Windows x64 at `040be9a512`. The passing test counts by filter were geometry 353, kernel 2, document 67, drawing engine 1648, drawing UI 627. The opt-in thin-hatch run repeated 18 targeted tests. The listed runs had zero failures. These are local tests, including filtered suites. The long randomized hostile-input test was excluded from this combined run. Full workspace CI remains unverified.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](centres.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../centres.patch
git apply ../centres.patch
cargo test --locked -p solidcraft-engine --lib centre_marks_and_lines_use_split_arc_centres_but_radial_dimensions_stay_face_on
cargo test --locked -p solidcraft-engine --lib refuses_straight_edge_and_invalid_overshoot_without_mutation
cargo test --locked -p solidcraft-engine --lib -- coincident_split_arc_centres_keep_distinct_picks_and_explain_the_refusal oblique_centre_marks_extend_from_the_projected_rim_after_rotation_and_scale
cargo test --locked -p solidcraft-engine --test integration a_variable_fillets_end_arcs_read_their_radius_face_on
cargo test --locked --manifest-path solidcore/Cargo.toml -p cad-geom --lib
```

To undo the isolated patch in this checkout use `git apply -R ../centres.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `3dddd4cce7661bd28c30fcf47c99206abc60cb3b99b96d9bc4515bd39be7f7df`

## Evidence

Screenshots and earlier desktop measurements describe the original submission. The review update is covered by the regression tests.

![Split semicircles before the manual picks](images/centres-1.png)

![Two front centres and one oblique centre](images/centres-2.png)

![Centre tools at 960 × 600](images/centres-3.png)

