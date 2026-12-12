# S2-CK-F4-M1 — VM cargo-check lane

- Commit: 0e4f4ee30babb2729b45bbdbb0fc61fd1493f92f on branch port/s2-w76 (PC A:\Project\openfo3-s2-w76), base b373511
- Crates: fo3_gamebryo_core AND fo3_esm — 2 files, +433/-1, 7 NEW tests (both crates — --tests checks mandatory)
- Started: 2026-12-06 01:22 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 0e4f4ee30babb2729b45bbdbb0fc61fd1493f92f on port/s2-w76; changed-file list confirmed via `git diff --name-only b373511 0e4f4ee` on PC (2 files, +433/-1 per `git diff --stat`):
  - crates/fo3_esm/src/form_accessors.rs, blob 32d9b938120c052d78b9a3e54d272468c2ced707
  - crates/fo3_gamebryo_core/src/tes_form.rs, blob 78c790f4853ccb772069462dba582fbee414f25c
- Archive SHA-256 PC == VM: fa8212bb24ba4b55843572e3065c5d751243461446a92571b9ca0e86115be276 (7,799,105 bytes), scp with options inline and quoted.
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (460 files, 241,641 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: both changed files' raw git-blob SHA-1s == PC ls-tree values at 0e4f4ee (see blobs above).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m1/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m1/: check-core.log, check-core-tests.log, check-esm.log, check-esm-tests.log

- `cargo check -p fo3_gamebryo_core` : EXIT=0, Finished in 42.48s. Genuine compile: dependency sequence (proc-macro2/quote/syn compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm") then "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-f4-m1/tree/crates/fo3_gamebryo_core)".
- `cargo check -p fo3_gamebryo_core --tests` : EXIT=0, Finished in 6.41s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory, commit adds new tests in this crate).
- `cargo check -p fo3_esm` : EXIT=0, Finished in 0.13s (deps/target warm from the core run, which already emitted "Checking fo3_esm v0.1.0 (.../tree/crates/fo3_esm)"; this run reproduced the fo3_esm lib warnings and Finished success — no re-Checking line because the unit was fresh).
- `cargo check -p fo3_esm --tests` : EXIT=0, Finished in 9.90s, "Checking fo3_esm" present again (lib test target type-checked — mandatory, commit adds new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, all runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_gamebryo_core (lib test, --tests run only): additionally function pointer comparisons do not produce meaningful results (reserved_noops.rs:41) — pre-existing, untouched file.
- fo3_esm (lib test, --tests run only): additionally unused mut (tagged_holders.rs:5413), unused mut (form_runtime.rs:1643), unused mut duplicate (records/dial.rs:471) — all untouched files.
- fo3_esm (test "real_esm_test", --tests run only): unused variable `marker_id` (tests/real_esm_test.rs:433) — untouched file.
- NEW warnings from the 2 changed files (tes_form.rs / form_accessors.rs): NONE — grep confirms no warning in any of the 4 logs references either changed file.

## Verdict
PASS — all four checks exit 0, blob identity verified for both changed files, no new warning from either changed file.
