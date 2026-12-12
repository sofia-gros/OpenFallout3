# S2-CK-F4-1B — VM cargo-check lane

- Commit: 658edd3a0ac90f194a997601bcf7e8f43088b2b0 on branch port/s2-w69 (PC A:\Project\openfo3-s2-w69), base ef78ff4
- Crates: fo3_gamebryo_core AND fo3_combat — 3 files, +579/-0, 10 NEW tests across the two crates
  - crates/fo3_combat/src/ai_process.rs (+107), blob 5faeb6088062321ea98ea80ba197d215fe6335c5
  - crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs (+225), blob 8547e6a18428c14f06ccac12d2896380a1108b64
  - crates/fo3_gamebryo_core/src/mobile_object.rs (+247), blob 4c1465890993b90f644e2b944508e174e239cdd3
- Started: 2026-12-05 23:54 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 658edd3a0ac90f194a997601bcf7e8f43088b2b0 on port/s2-w69; changed-file list confirmed via `git diff --name-only ef78ff4 658edd3` on PC (3 files above, +579/-0 per `git diff --stat`).
- Archive SHA-256 PC == VM: 33350b442b59f48fdb136dae978392d03e28e3e2aa93c5a264aeefaa075cc7ab (7,780,526 bytes), scp with options inline and quoted.
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (460 files, 239,709 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: all 3 changed files' raw git-blob SHA-1s == PC ls-tree values at 658edd3 (see blobs above).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-1b/target, toolchain 1.99.1 (cargo 1.99.1) on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-1b/: check-core.log, check-core-tests.log, check-combat.log, check-combat-tests.log

- `cargo check -p fo3_gamebryo_core` : EXIT=0, Finished in 25.03s. Genuine compile: dependency sequence (cfg-if, simd-adler32, adler2, miniz_oxide, simdutf8, core_detect, scopeguard, flate2, byteorder, fo3_esm, glam) then "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-f4-1b/tree/crates/fo3_gamebryo_core)".
- `cargo check -p fo3_gamebryo_core --tests` : EXIT=0, Finished in 4.77s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory, commit adds new tests in this crate).
- `cargo check -p fo3_combat` : EXIT=0, Finished in 0.28s (deps warm from core run), "Checking fo3_combat v0.1.0 (.../tree/crates/fo3_combat)" present.
- `cargo check -p fo3_combat --tests` : EXIT=0, Finished in 0.71s, "Checking fo3_combat" present again (lib test target type-checked — mandatory, commit adds new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, all 4 runs.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, core runs.
- fo3_gamebryo_core (lib test, --tests run only): additionally function-pointer-comparison warning at reserved_noops.rs:41 — untouched file, not introduced by this commit (same as prior bespoke lanes).
- fo3_combat: no warnings of its own in either run.
- NEW warnings from the 3 changed files (ai_process.rs / bs_simple_array_dtors.rs / mobile_object.rs): NONE — grep confirms no warning in any of the 4 logs references any changed file.

## Verdict
PASS — all four checks exit 0, blob identity verified for all 3 changed files, no new warning from any changed file.
