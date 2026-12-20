# STEP import: Select pinned Windows x64 workers for cold reads on compatible CPUs

Windows x64 builds can use a CPU-specific helper for a cold, whole-file STEP import. Packagers can supply a Zen 2 helper and an x86-64-v3 helper. The normal importer remains available on every machine.

Related to [the original STEP report](https://github.com/tangency-labs/solidcraft/issues/25640#issuecomment-7450268622). The optional helper uses this revision’s STEP cache protocol. It does not bundle older executables or replace the importer’s internal parallelism.

## Work avoided

Check the memory and persisted caches first. On a qualifying miss, check the processor vendor, instruction support and OS vector state. Prefer the Zen 2 helper on compatible AMD hardware. A compatible Intel or AMD machine can use the v3 helper. The host verifies the adjacent executable against a SHA-256 value embedded at build time and holds the file open during launch.

The worker receives the store identity and STEP text over pipes. The host checks the record key, size, framing and decode before saving it through the current store. There is no new file format. Missing pins, incompatible hardware, untrusted executables and failed exchanges preserve the in-process path. Cancellation stops the child and propagates to the caller. The incremental reader, selected-body reads and custom worker budgets stay local.

## What the tests check

Use the same two-occurrence assembly for the regular importer, the worker and the stored result. Compare their import fingerprints. Instrument the public shared import call, clear the recent cache and reopen. The first call must enter the worker once and the persisted hit must skip it. Test vendor routing, missing or incorrect pins and invalid, truncated, trailing and over-budget replies.

## Local results

On a Ryzen 9 3950X running Windows x64, the three focused tests passed with Zen 2 only, v3 only, both helpers and a mismatched AMD pin with the v3 helper available. In all four setups the cold read entered the worker path once and the persisted hit entered it zero times. The two-instance assembly fingerprints matched. Both helpers also produced byte-identical 36,630-byte responses for the same padded synthetic plate. Five routing and store checks passed without helpers. Intel vendor selection was simulated.

The pinned helper tests above ran on the 0.68.0 source base with an opt-in host and two separately compiled workers. Both the workspace and the two affected crates passed Clippy with warnings denied. I stopped the broader workspace test build at stage 17 of 20 to limit disk and memory usage. The full CI suite remains unverified.

The switch requires a host built with the corresponding pins. An ordinary build launches no helper. The PR supplies source and build steps. Release packaging and performance measurements on physical Intel hardware remain separate.

## Apply to a clean checkout

Base revision [201c9b5c48](https://github.com/tangency-labs/solidcraft/commit/201c9b5c48b2152d06dd20e73df838708d1becda). The individual patch applied, reversed and reapplied cleanly. I also checked the combined patch for all five proposals. I started on 0.68.0 at `c82cfd7df3`. The 0.69.0 release merge left all 14 source paths in this series unchanged. I applied the patches to 0.69.0, compared the contents with the tested sources and found no conflicts.

Download the [source patch](cpu.patch) into the checkout. Its SHA-256 is `1e9a24c5406cfa09824f8cb858f9769a0d7216593d8b9a410fb050edd52aa301`.

```powershell
git apply --check cpu.patch
git apply cpu.patch
cargo test --locked -p solidcraft-kernel-solidcore --lib -- step_worker_
```

### Windows x64 build and test

Use a new PowerShell session in the patched checkout with Rust and the MSVC build tools installed. Build both helpers without host pins. Build the host with generic CPU flags and the exact digests of the files that will sit next to it. This example uses the development profile used for the helper checks. It lowers optimization for `libm` because the local MSVC toolchain hit an unwind directive error at a higher optimization level.

```powershell
$ErrorActionPreference = 'Stop'
$triple = 'x86_64-pc-windows-msvc'
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target-step-pilot'
$env:CARGO_PROFILE_DEV_OPT_LEVEL = '1'
$env:CARGO_PROFILE_DEV_INCREMENTAL = 'false'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:SOLIDCRAFT_STEP_ZEN2_SHA256 = $null
$env:SOLIDCRAFT_STEP_V3_SHA256 = $null
$bin = Join-Path $env:CARGO_TARGET_DIR "$triple\debug"
$flags = '-C target-feature=+crt-static'
$names = @{ 'znver2' = 'solidcraft-step-worker.exe'; 'x86-64-v3' = 'solidcraft-step-worker-avx2.exe' }
foreach ($cpu in @('znver2','x86-64-v3')) {
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "$flags -C target-cpu=$cpu"
    cargo build --config profile.dev.package.libm.opt-level=0 --locked --example step_native_worker -p solidcraft-kernel-solidcore --target $triple
    if ($LASTEXITCODE) { throw 'Worker build failed' }
    Copy-Item -LiteralPath "$bin\examples\step_native_worker.exe" -Destination (Join-Path $bin $names[$cpu]) -Force
}
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $flags
$env:SOLIDCRAFT_STEP_ZEN2_SHA256 = (Get-FileHash "$bin\solidcraft-step-worker.exe" -Algorithm SHA256).Hash.ToLowerInvariant()
$env:SOLIDCRAFT_STEP_V3_SHA256 = (Get-FileHash "$bin\solidcraft-step-worker-avx2.exe" -Algorithm SHA256).Hash.ToLowerInvariant()
cargo test --locked --config profile.test.package.solidcraft-kernel-solidcore.opt-level=0 -p solidcraft-kernel-solidcore --lib --target $triple --no-run
if ($LASTEXITCODE) { throw 'Test build failed' }
foreach ($name in $names.Values) {
    Copy-Item -LiteralPath (Join-Path $bin $name) -Destination "$bin\deps" -Force
}
cargo test --locked --config profile.test.package.solidcraft-kernel-solidcore.opt-level=0 -p solidcraft-kernel-solidcore --lib --target $triple -- --test-threads=1 --include-ignored step_worker_
if ($LASTEXITCODE) { throw 'Worker checks failed' }
# Optional desktop build with the same pins and the helpers already beside it.
cargo build --locked -p solidcraft --bin solidcraft --target $triple
```

Run the ignored round trip only on a compatible CPU with enough free RAM and both helpers built as above. To exercise the common path on a compatible AMD machine, supply only the v3 helper beside the test binary. A normal build without pins can run the two ordinary routing and frame checks without any helper.

### Operational boundaries

The worker input window is 64 KiB to 512 MiB. Replies are limited to the smaller of 2 GiB and one quarter of available memory after reserving 2 GiB. This limits response allocation, not the total working set of the host and child. The exchange has a 240-second timeout. Large or slow files may fall back to a second attempt in process. Worker startup, file verification, IPC and serialization have a real cost. Profile a cold miss separately from the next persisted hit.

If shipping a signed helper, sign it before computing the pin. Use the same revision and compatible settings for both builds. No binary from an older release is required.

## Files changed

- `crates/kernel-solidcore/examples/step_native_worker.rs`
- `crates/kernel-solidcore/src/step_in/mod.rs`
- `crates/kernel-solidcore/src/step_in/tests.rs`
- `crates/kernel-solidcore/src/step_in/worker.rs`
