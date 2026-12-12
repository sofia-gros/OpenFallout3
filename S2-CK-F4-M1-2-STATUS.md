# S2-CK-F4-M1-2 — VM cargo-check lane

- Commit: 115bafb7d5b5dc64a565f699d2db9a960131c833 on branch port/s2-w76 (PC A:\Project\openfo3-s2-w76), parent 0e4f4ee
- Changed crate: fo3_esm ONLY (1 file, form_accessors.rs, +118/-25). fo3_gamebryo_core unchanged by commit, but tes_form.rs blob carry-over check included.
- Started: 2026-12-06 01:42 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 115bafb7d5b5dc64a565f699d2db9a960131c833 on port/s2-w76; `git diff --stat 0e4f4ee 115bafb` = 1 file, crates/fo3_esm/src/form_accessors.rs, +118/-25.
- PC ls-tree at 115bafb: form_accessors.rs blob 90f9188920b15e3704ffa90a03ff9f0760e810f1; tes_form.rs blob 78c790f4853ccb772069462dba582fbee414f25c.
- Archive SHA-256 PC == VM: ff999bd05826d515ed88fddcd43dca5d8664eb52f15cc71496883ab86c83f38b (7,799,924 bytes), scp with options inline and quoted.
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (460 files, 241,734 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: form_accessors.rs raw git-blob SHA-1 == 90f9188920b15e3704ffa90a03ff9f0760e810f1 (PC ls-tree at 115bafb); tes_form.rs == 78c790f4853ccb772069462dba582fbee414f25c (carry-over value at 0e4f4ee).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m1-2/target, toolchain 1.99.1 (rustc 1.99.1 58cf8f9c3) on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m1-2/: check-esm.log, check-esm-tests.log, check-core.log, check-core-tests.log

- `cargo check -p fo3_esm` : EXIT=0, Finished in 27.09s. Genuine compile: dependency sequence (proc-macro2/unicode-ident/rustversion/quote compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder checks; syn/encoding_rs/thiserror compiles) then "Checking fo3_esm v0.1.0 (.../step2-scratch-ck-f4-m1-2/tree/crates/fo3_esm)".
- `cargo check -p fo3_esm --tests` : EXIT=0, Finished in 8.63s, "Checking fo3_esm" present again (lib test target type-checked — mandatory, commit adds 1 net new test in this crate).
- `cargo check -p fo3_gamebryo_core` : EXIT=0, Finished in 7.77s. Genuine compile: fo3_esm lib warnings reproduced, "Checking glam", slotmap compile, then "Checking fo3_gamebryo_core v0.1.0 (.../tree/crates/fo3_gamebryo_core)".
- `cargo check -p fo3_gamebryo_core --tests` : EXIT=0, Finished in 5.10s, "Checking fo3_gamebryo_core" present again (lib test target type-checked).

## Warnings (full list, all runs)
- fo3_esm (lib, all runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_gamebryo_core (lib test, --tests run only): additionally function pointer comparisons do not produce meaningful results (reserved_noops.rs:41) — pre-existing, untouched file.
- fo3_esm (lib test, --tests run only): additionally unused mut (tagged_holders.rs:5413), unused mut (form_runtime.rs:1643), unused mut duplicate (records/dial.rs:471) — all untouched files.
- fo3_esm (test "real_esm_test", --tests run only): unused variable `marker_id` (tests/real_esm_test.rs:433) — untouched file.
- NEW warnings from form_accessors.rs: NONE — grep confirms no warning in any of the 4 logs references form_accessors.rs. Warning set is identical to the S2-CK-F4-M1 (parent commit) lane.

## Verdict
PASS — all four checks exit 0, blob identity verified for form_accessors.rs at 115bafb and tes_form.rs carry-over, no new warning from form_accessors.rs.
