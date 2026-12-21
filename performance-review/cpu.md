# STEP import: Accelerate text decoding and Part 21 parsing in process

The Part 21 parser took **23.0–26.6% less time** on six public STEP files. The complete checked import of those files moved by less than 1% in either direction. Geometry conversion and checks still dominate those runs.

This revision replaces the first proposal's worker programs. The existing reader now does the work in the application process. It needs no CPU-specific executable, build-time pin, IPC, extra signing step or environment switch. The original progress and cancellation paths stay in use.

- For a STEP file that needs legacy text decoding, use the existing locked [memchr library](https://docs.rs/memchr/2.8.3/memchr/#crate-features) to find quotes, comment boundaries and ordinary spans. Its standard build selects AVX2 at runtime on capable x86-64 processors and retains portable paths. UTF-8 input still takes the existing shortcut.
- Parse real values from borrowed text. Rust accepts both `1.` and `1.E-3`. Check integer overflow separately, preserve signed zero and skip short-name lookups for lengths absent from the table.
- Collect product IDs in the existing ordered traversal. Keep the validation and material passes if any record, including a later record of a complex entity, links properties to representations. Otherwise skip three full scans. Filter child products in the collected list without another entity walk or sort.

## Reader measurements

| Public input | Bytes | Bodies / faces | Parse, before → after (ms) | Time saved | Checked import, before → after (ms) | Time saved |
|---|---:|---:|---:|---:|---:|---:|
| nist_ctc_01_asme1_rd.stp | 235,171 | 1 / 139 | 4.838 → 3.553 | 26.6% | 383.716 → 387.424 | -0.97% |
| 1797609in.stp | 166,214 | 1 / 122 | 3.542 → 2.698 | 23.8% | 414.601 → 414.377 | +0.05% |
| 2827056.stp | 392,749 | 1 / 355 | 8.068 → 6.212 | 23.0% | 1223.123 → 1224.751 | -0.13% |
| 4pinplug.stp | 58,246 | 7 / 49 | 1.208 → 0.915 | 24.2% | 83.390 → 82.684 | +0.85% |
| 53711_74563f01_na.stp | 54,587 | 1 / 46 | 1.058 → 0.814 | 23.1% | 176.661 → 175.201 | +0.83% |
| angle1.stp | 21,581 | 1 / 15 | 0.463 → 0.346 | 25.2% | 63.258 → 63.409 | -0.24% |

On a separate 224,369,647-byte assembly requiring legacy text decoding, decoding fell from 1.252 to 0.651 s (48.0% less time). Parsing the same decoded input fell from 3.343 to 2.497 s (25.3% less time). Both builds read 2,613,311 entities. These are separate stage medians. The assembly is private.

The checked import of the large assembly produced the same fingerprint on each run, including 5,799 bodies and 254,269 faces. The first full pair showed an 18.6% regression. Four counterbalanced pairs gave a median elapsed-time change of 11.48% slower on this host. Compilation was running during the tests. The spread is too large to infer a reliable overall gain. CPU samples cover the whole child process, including fingerprinting and release, and were collected for runs 2–4. The elapsed column covers the import call alone.

| Checked import | Run 1 (s) | Run 2 (s) | Run 3 (s) | Run 4 (s) | Median (s) | Median process CPU (s) | CPU samples |
|---|---:|---:|---:|---:|---:|---:|---:|
| Upstream | 227.90 | 212.54 | 214.86 | 249.14 | 221.38 | 1246.41 | 3 |
| In-process revision | 270.28 | 223.32 | 207.14 | 320.91 | 246.80 | 1286.70 | 3 |

All four runs use a separate process. A better parser does not fix the long conversion and healing stages in this assembly. Further experiments on those stages are separate from this patch.

Medians on Windows x64, Ryzen 9 3950X, AVX2 available, Rust 1.99.1, release builds with the same flags. Each file ran in alternating build order across 12 rounds. Parsing used two warm-ups and nine timed iterations per round. Checked import used a fresh process with one call to `step_import` each round, including its checks. The timer starts after reading the decoded string and stops before the fingerprint. Both columns exclude launch, disk I/O, drawing, rendering and time to an interactive window. Positive percentages mean less elapsed time. Concurrent builds add noise to small differences.

Each public file matched across the two builds on body and face counts, native body encodings, placement and display sharing, tree, names, face origin, material, colour, warnings and report. The fingerprint compares the fields listed in the supplied harness. The large input used seven paired decoding runs and five paired parser runs. Its decoded bytes matched exactly. The decoding comparison uses the two revisions of `step_text` and `step_pieces` on the same source bytes. I also checked delimiter boundaries on 97,656 byte sequences, compared parser outputs on 88 distinct repository and public fixtures, and ran the 24 Part 21 module tests. No separate Intel or non-AVX2 host was tested.

## Reproduce

Use the [NIST fixture](https://github.com/tangency-labs/solidcraft/blob/201c9b5c48b2152d06dd20e73df838708d1becda/crates/kernel-solidcore/tests/fixtures/nist_ctc_01_asme1_rd.stp) and the first five AP203 entries in [the pinned STEP Tools list](https://github.com/tangency-labs/solidcraft/blob/201c9b5c48b2152d06dd20e73df838708d1becda/solidcore/scripts/steptools-corpus.sha256). The project provides the [fetch script](https://github.com/tangency-labs/solidcraft/blob/201c9b5c48b2152d06dd20e73df838708d1becda/solidcore/scripts/fetch-steptools-corpus.sh). Run the following in a clean checkout at `201c9b5c48b2152d06dd20e73df838708d1becda`. Save the [source patch](cpu.patch) and [benchmark](compare_reader.rs) in its parent directory. Set `$env:CARGO_TARGET_DIR` to a local build directory. Use the same Rust settings throughout.

```powershell
Copy-Item ../compare_reader.rs crates/kernel-solidcore/examples/
cargo build --locked --release -p solidcraft-kernel-solidcore --example compare_reader
Copy-Item "$env:CARGO_TARGET_DIR/release/examples/compare_reader.exe" ../baseline.exe
git apply --check ../cpu.patch
git apply ../cpu.patch
cargo build --locked --release -p solidcraft-kernel-solidcore --example compare_reader
Copy-Item "$env:CARGO_TARGET_DIR/release/examples/compare_reader.exe" ../candidate.exe
$file = "crates/kernel-solidcore/tests/fixtures/nist_ctc_01_asme1_rd.stp"
foreach ($i in 0..11) {
    $builds = @("../baseline.exe", "../candidate.exe")
    if ($i % 2) { [array]::Reverse($builds) }
    foreach ($exe in $builds) {
        & $exe $file parse 9 2
        & $exe $file full 1 0
    }
}
```

The harness expects decoded UTF-8. It prints microseconds, the input length, and either an entity count or body and face totals, a warning count and a comparison digest. No private input or executable is distributed.

Patch SHA-256 `da88a935f94b57702cc93ce2c002a02fdf80faf6031ec9c2c02fd280cde8c9a3`.
