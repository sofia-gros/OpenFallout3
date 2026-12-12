# S2-CK-R4-A — VM cargo-check lane

- Commit: e52a6b9e29e01511079397c87d6ba204b71a3a2d on branch port/s2-w83 (PC A:\Project\openfo3-s2-w83), base b6192dc
- Crate: fo3_nif ONLY (new module bhk_runtime_dtors.rs + 1 lib.rs registration line, +606; includes 12 NEW tests — --tests check mandatory)
- Started: 2026-12-06 02:58 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified e52a6b9e29e01511079397c87d6ba204b71a3a2d on port/s2-w83; changed-file list confirmed via `git diff --name-only b6192dc e52a6b9` on PC (2 files, +606/-0 per `git diff --stat`):
  - crates/fo3_nif/src/bhk_runtime_dtors.rs (+605), blob b2cd17e8be9039fef83571e65c65574b4a89eecd
  - crates/fo3_nif/src/lib.rs (+1), blob 04cbbefe651786a34cd6dfbd6bd19c76cca351ca
- Archive SHA-256 PC == VM: 7a50686e7c2916f33e68b9d7e60d8cdc594f257f8a0314d20b6ac1e07350bd5a (7,821,942 bytes), scp with options inline and quoted.
- Extraction: 526 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (462 files, 245,089 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: bhk_runtime_dtors.rs AND lib.rs raw git-blob SHA-1 == PC ls-tree values at e52a6b9 (b2cd17e8be9039fef83571e65c65574b4a89eecd and 04cbbefe651786a34cd6dfbd6bd19c76cca351ca respectively).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-r4-a/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-r4-a/: check-nif.log, check-nif-tests.log

- `cargo check -p fo3_nif` : EXIT=0, Finished in 25.83s. Genuine compile: dependency sequence (proc-macro2/quote/syn/rustversion/unicode-ident/crc32fast/encoding_rs/thiserror/slotmap compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm", "Checking fo3_gamebryo_core") then "Checking fo3_nif v0.1.0 (.../step2-scratch-ck-r4-a/tree/crates/fo3_nif)".
- `cargo check -p fo3_nif --tests` : EXIT=0, Finished in 3.28s, "Checking fo3_nif" present again (lib test target type-checked — mandatory, commit adds 12 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_nif: no warnings in either run.
- **NEW warnings from bhk_runtime_dtors.rs: NONE.** No warnings from bhk_runtime_dtors.rs or lib.rs in either run.

## Verdict
PASS — both checks exit 0, blob identity verified for both changed files, and no new warnings originate from bhk_runtime_dtors.rs.
