# Place centre marks and centre lines on split circular arcs

A drafter can mark the centre of a semicircle even if a model split the rim into several edges.

## Behaviour

Recover the circular model centre and project it into the drawing for manual centre tools. Oblique circular edges may appear elliptical on paper. Radius and pitch-circle measurements keep their face-on requirements.

The change requires a recoverable model arc. It does not infer a circle from an arbitrary chord.

## Validation

Create a plate with a split semicircular rim. Mark a half arc in front and oblique views, then join two centres. Check that an edge-on projection cannot supply an ambiguous centre.

The tests resolved the projected centre of a split circular model edge for both tools and checked that oblique radius dimensions stayed unavailable.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](centres.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../centres.patch
git apply ../centres.patch
cargo test --locked -p solidcraft-engine --lib centre_marks_and_lines_use_split_arc_centres_but_radial_dimensions_stay_face_on
cargo test --locked -p solidcraft-engine --lib refuses_straight_edge_and_invalid_overshoot_without_mutation
```

To undo the isolated patch in this checkout use `git apply -R ../centres.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `8a71a307ed67ce0385bcce7866f8b54d746af659bb40ee4ba4261bc0d41bb3b2`

## Evidence

![Split semicircles before the manual picks](images/centres-1.png)

![Two front centres and one oblique centre](images/centres-2.png)

![Centre tools at 960 × 600](images/centres-3.png)

