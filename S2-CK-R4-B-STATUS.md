# S2-CK-R4-B — VM cargo-check lane

- Commit: 81fcfab15eccf186d25486ab3f2466747ef2d754 on branch port/s2-w84 (PC A:\Project\openfo3-s2-w84), base e52a6b9
- Crate: fo3_nif ONLY (1 file, bhk_runtime_dtors.rs, +616/-0 append-only; includes 19 NEW tests — --tests check mandatory)
- Started: 2026-12-06 03:07 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 81fcfab15eccf186d25486ab3f2466747ef2d754 on port/s2-w84; changed-file list confirmed via `git diff --name-only e52a6b9 81fcfab` on PC (1 file, +616/-0 per `git diff --stat`):
  - crates/fo3_nif/src/bhk_runtime_dtors.rs (+616), blob 1355f83ecf120f9fa43091ea5c3aaeb3e7845fb3
- Archive SHA-256 PC == VM: febd79ab5771633b23b6ee4d60c2f9fd6977b32a4952eeee41d7fbf6c9cb7886 (7,823,408 bytes), scp with options inline and quoted.
- Extraction: 526 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (462 files, 245,705 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: bhk_runtime_dtors.rs raw git-blob SHA-1 == PC ls-tree value at 81fcfab (1355f83ecf120f9fa43091ea5c3aaeb3e7845fb3). Appended region = lines 606–1221 (base file 605 lines + 616).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-r4-b/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-r4-b/: check-nif.log, check-nif-tests.log

- `cargo check -p fo3_nif` : EXIT=0, Finished in 28.08s. Genuine compile: dependency sequence (proc-macro2/unicode-ident/quote/rustversion/crc32fast/syn/encoding_rs/thiserror/slotmap compiles; cfg-if, adler2, simd-adler32, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm", "Checking fo3_gamebryo_core") then "Checking fo3_nif v0.1.0 (.../step2-scratch-ck-r4-b/tree/crates/fo3_nif)".
- `cargo check -p fo3_nif --tests` : EXIT=0, Finished in 3.63s, "Checking fo3_nif" present again (lib test target type-checked — mandatory, commit adds 19 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_nif: no warnings in either run.
- **NEW warnings from the appended region of bhk_runtime_dtors.rs (lines 606–1221): NONE.** No warnings from bhk_runtime_dtors.rs in either run.

## Verdict
PASS — both checks exit 0, blob identity verified for the sole changed file, and no new warnings originate from the appended region of bhk_runtime_dtors.rs.
