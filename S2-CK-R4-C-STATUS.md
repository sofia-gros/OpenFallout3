# S2-CK-R4-C — VM cargo-check lane

- Commit: d4a00257cdcef6ea4721014f7a76e64260677e58 on branch port/s2-w85 (PC A:\Project\openfo3-s2-w85), base 81fcfab
- Crate: fo3_nif ONLY (1 file, bhk_runtime_dtors.rs, +332/-0 append-only; includes 7 NEW tests — --tests check mandatory)
- Started: 2026-12-06 03:11 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified d4a00257cdcef6ea4721014f7a76e64260677e58 on port/s2-w85; changed-file list confirmed via `git diff --name-only 81fcfab d4a0025` on PC (1 file, +332/-0 per `git diff --stat`):
  - crates/fo3_nif/src/bhk_runtime_dtors.rs (+332), blob 85cf032e6982fa913bf2a3397517f298b0e9a7c0
- Archive SHA-256 PC == VM: 6ccd5ed3cf46131cd8dc443042e2eca5cdcf30fce9ddfe07dd4d61299439c0d (7,823,963 bytes), scp with options inline and quoted.
- Extraction: 526 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (462 files, 246,037 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: bhk_runtime_dtors.rs raw git-blob SHA-1 == PC ls-tree value at d4a0025 (85cf032e6982fa913bf2a3397517f298b0e9a7c0). File is 1,553 lines; appended region = lines 1222–1553 (base file 1,221 lines + 332).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-r4-c/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-r4-c/: check-nif.log, check-nif-tests.log

- `cargo check -p fo3_nif` : EXIT=0, Finished in 24.83s. Genuine compile: dependency sequence (proc-macro2/unicode-ident/quote/rustversion/crc32fast/syn/encoding_rs/thiserror/slotmap compiles; cfg-if, adler2, simd-adler32, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm", "Checking fo3_gamebryo_core") then "Checking fo3_nif v0.1.0 (.../step2-scratch-ck-r4-c/tree/crates/fo3_nif)".
- `cargo check -p fo3_nif --tests` : EXIT=0, Finished in 3.09s, "Checking fo3_nif" present again (lib test target type-checked — mandatory, commit adds 7 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_nif: no warnings in either run.
- **NEW warnings from the appended region of bhk_runtime_dtors.rs (lines 1222–1553): NONE.** No warnings from bhk_runtime_dtors.rs in either run.

## Verdict
PASS — both checks exit 0, blob identity verified for the sole changed file, and no new warnings originate from the appended region of bhk_runtime_dtors.rs.
