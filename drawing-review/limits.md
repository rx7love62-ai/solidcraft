# Return unused occlusion work when a drawing chunk finishes

A large drawing can encounter the work limit early because the renderer counts unused reservations as completed occlusion tests.

## Behaviour

Each worker can reserve up to 4,096 tests. On leaving a chunk, give its unused balance back to the shared counter. Body edges and sketch runs can then use the remaining allowance. Actual work, cancellation, allocation limits and the maximum work count are unchanged.

This change addresses work accounting after placement. PR #33239 addresses the separate pre-placement triangle limit. I have kept that work out of this diff. A concurrent request can still fail while other active workers hold all remaining credits.

## Validation

With a shared allowance of 4,099, run two workers that spend one and two tests. Verify that 4,096 short runs still fit, then make one extra request.

Two live reservations left one unallocated test when the shorter run finished. After both runs completed, the balance was exactly 4,096. All 4,096 single-test runs succeeded and the next request was refused.

I tested the drawing changes together on Windows x64. I checked this standalone patch by applying and reversing it against the base revision. The drawing and mesh test filters passed 1,637 engine tests and 467 drawing UI tests on Windows x64. Six tests were marked ignored. I also checked the changed document, engine and UI packages with Clippy and warnings denied.

## Apply and reproduce

Use a clean checkout at `040be9a5127482adbe824ff0e2f1ffcc74863475`. Save the [patch](limits.patch) one folder above that checkout, then run these commands from the repository root.

```shell
git apply --check ../limits.patch
git apply ../limits.patch
cargo test --locked -p solidcraft-engine --lib occlusion_reservations_only_charge_work_actually_done
cargo test --locked -p solidcraft-engine --lib coverage_handles_disjoint_spans_and_early_complete_coverage
```

To undo the isolated patch in this checkout use `git apply -R ../limits.patch`. The patch targets source code. Leave the installed application unchanged.

SHA-256 `65da02e2ba15fbb91ec3176ac7fc946cdf0d0402816f433e9aaf4287f70be071`

## Evidence

This test measures a work counter. It changes no drawing geometry or line appearance.


## Related work

[PR #33239](https://github.com/tangency-labs/solidcraft/pull/33239) addresses triangle counts before placement. The [earlier experimental alternative](triangle-alternative.patch) has a separate test for a headroom-based triangle allowance. It is excluded from this PR and the combined reproduction. Use a fresh checkout for that comparison.
