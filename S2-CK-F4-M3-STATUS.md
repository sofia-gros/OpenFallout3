# S2-CK-F4-M3 — VM cargo-check lane

- Commit: 4864ea6f24fe8b5636d8cecf2c0f898c520c5429 on branch port/s2-w77 (PC A:\Project\openfo3-s2-w77), base e72a558
- Crate: fo3_esm ONLY (1 file, form_accessors.rs, +430/-3, 6 NEW tests — --tests check mandatory)
- Started: 2026-12-06 01:48 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 4864ea6f24fe8b5636d8cecf2c0f898c520c5429 on port/s2-w77; changed-file list confirmed via `git diff --name-only e72a558 4864ea6` on PC (1 file, +430/-3 per `git diff --stat`):
  - crates/fo3_esm/src/form_accessors.rs, blob cdeb8cdea2505b6386db515ec3b55984f7289582
- Archive SHA-256 PC == VM: 83bdc886d7c2e59f1205ebcb3838e52eee0a63672402ccc6648d0b56e2fc6d64 (7,802,223 bytes), scp with options inline and quoted.
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (460 files, 242,089 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: form_accessors.rs raw git-blob SHA-1 == PC ls-tree value at 4864ea6 (cdeb8cdea2505b6386db515ec3b55984f7289582).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m3/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m3/: check-esm.log, check-esm-tests.log

- `cargo check -p fo3_esm` : EXIT=0, Finished in 28.35s. Genuine compile: dependency sequence (proc-macro2/rustversion/quote/unicode-ident/crc32fast/syn/encoding_rs/thiserror compiles; cfg-if, simd-adler32, adler2, miniz_oxide, simdutf8, scopeguard, core_detect, flate2, byteorder checks) then "Checking fo3_esm v0.1.0 (.../step2-scratch-ck-f4-m3/tree/crates/fo3_esm)".
- `cargo check -p fo3_esm --tests` : EXIT=0, Finished in 9.61s, "Checking fo3_esm" present again (lib test target type-checked — mandatory, commit adds 6 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_esm (lib test, --tests run only): additionally unused mut (tagged_holders.rs:5413), unused mut (form_runtime.rs:1643), unused mut duplicate (records/dial.rs:471) — all untouched files.
- fo3_esm (test "real_esm_test", --tests run only): unused variable `marker_id` (tests/real_esm_test.rs:433) — untouched file.
- NEW warnings from the changed file (form_accessors.rs): NONE — grep confirms "form_accessors" appears 0 times in either log.

## Verdict
PASS — both checks exit 0, blob identity verified for the changed file, no new warning from form_accessors.rs.
