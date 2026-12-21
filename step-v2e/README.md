# STEP import V2E for SolidCraft 0.69.0

**The shared reader took 50.82% less time to finish validation and repairs on one large assembly.** It reached the first assembly handoff 43.28% sooner. The trade-off was an 11.06% increase in peak working set.

[Evaluation kit](./SolidCraft-STEP-V2E.zip) · [Patch only](./trial.patch) · [Tested source](https://github.com/rx7love62-ai/solidcraft/tree/a84543b54ed40ba8a5e82512eae43c8631e44f80) · [Review the changes](https://github.com/rx7love62-ai/solidcraft/compare/201c9b5c48b2152d06dd20e73df838708d1becda...a84543b54ed40ba8a5e82512eae43c8631e44f80)

This is an experimental contribution from @rx7love62-ai with AI assistance. It keeps the existing in-process reader. I left [the text and parsing PR](https://github.com/tangency-labs/solidcraft/pull/35722) unchanged so maintainers can review it separately. The V2E patch includes those text changes and adds geometry, validation and scheduling changes. It requires no additional executable in the application.

## Measured results

| Operation | Stock 0.69.0 | V2E | Reduction |
|---|---:|---:|---:|
| File read to first assembly handoff, shared | 128.89 s | 73.10 s | 43.28% |
| File read through final repairs, shared | 251.57 s | 123.73 s | 50.82% |
| File read through completion, synchronous | 249.70 s | 123.75 s | 50.44% |

Peak process working set increased by about 410 MiB on the shared path and 398 MiB on the synchronous path. The peaks include output verification. On a separate synchronous comparison with predecoded input, V2E took 122.98 s against 247.87 s for the text-only revision of #35722, a reduction of 50.39%.

I tested on Windows x64, Ryzen 9 3950X, 64 GiB RAM, Rust 1.99.1 MSVC, release with thin LTO. I ran the same instrumented harness on the same input in fresh processes, in the order stock, V2E, V2E, stock for each route. The table shows medians of two runs per build and route. The OS file cache stayed enabled. Timings stop before output hashing and cleanup.

First handoff means the caller has the assembly, with background checks still pending. The final measurement waits for the report and applies accepted repairs. Neither includes desktop document construction, painting or mouse response. The slower shared V2E run exceeded half the fastest stock time by 0.38 s. The result is specific to this sample and system.

## What changed

- Reuse a validated body conversion and face numbering when their identities match. Keep the original fallback.
- Evaluate only the active spline control points. Reuse span bounds and avoid repeating the same midpoint projections. Keep deterministic ordering of independent gap checks.
- Use spare conversion capacity for validation and eligible repair work. Check the body, placement and failure again before accepting results in file order. Keep the original fallback on cancellation or a mismatch.
- Reuse pre-edit neighbourhood checks only after confirming the watched topology and state are unchanged. Keep post-edit validation and rollback. Discard speculative cusp work if an earlier repair changed the input.
- On eligible large, non-identity placements, start an independent source check if the placed check is still running after two seconds. Allow at most two additional source checks across readers. Each record keeps its own verdict.

## Verification and limitations

The settled fingerprints matched stock in all eight timed runs and across six public inputs on both routes. The checks include native body bytes, placements, face origins, the assembly tree, colours, materials, warnings and final reports. The public cases were correctness checks. The integrated kernel test filter passed 74 tests with one ignored. Separate kernel and operations filters were run during development.

No persistent document format or numerical tolerance changes are intended. Full application interaction, save/edit/reopen cycles, Intel hardware, memory-constrained machines and other assemblies still need coverage. Parallel checks may consume more memory or do extra work on valid parts. There is no adaptive memory limit in this trial. The build emitted deprecation warnings for AtomicUsize::fetch_update.

## Reproduce on your own input

Use two clean checkouts of [the 0.69.0 base](https://github.com/tangency-labs/solidcraft/commit/201c9b5c48b2152d06dd20e73df838708d1becda). Apply the included patch once to the second checkout. Do not stack it on #35722. The patch passed forward and reverse checks on the tested revision. I have not validated it against a moving main branch or other open STEP changes.

Extract the kit and run the commands below from its root with the Rust MSVC toolchain, Windows SDK, PowerShell 7, Git and Python available. Each build adds a comparison example to its working checkout. The executables are measurement tools only. The packaged script was syntax checked. I used equivalent local build commands for the reported runs.

~~~powershell
git -C C:\sc-trial apply --check "$PWD\trial.patch"
git -C C:\sc-trial apply "$PWD\trial.patch"
pwsh -File tools\Build-Reader.ps1 -Tree C:\sc-stock -variant stock
pwsh -File tools\Build-Reader.ps1 -Tree C:\sc-trial -variant trial
python tools\step-measure.py tools\build-stock\raw-stock.exe tools\build-trial\raw-trial.exe C:\data\assembly.step
~~~

The helper runs both paths in alternating order and stops on a fingerprint mismatch. Use your own STEP file. No CAD input, raw logs or per-part traces are distributed.

Patch SHA-256  3a60be5d88dadca8cf5cd3a7d4e8e60ff2aa924ec44e6451d6570f8e0dc5a279

Kit SHA-256  bf9d8775a1af224a2f8e7e48f6e273056c0e9172208a0317ccfc5b181970516d
