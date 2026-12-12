# S2-CK-F4-M5B — VM cargo-check lane

- Commit: 7f61fc344b62b53274436843e67a645564c76f24 on branch port/s2-w82 (PC A:\Project\openfo3-s2-w82), base b6192dc
- Crate: fo3_gamebryo_core ONLY (1 file, ni_runtime_dtors.rs, +782/-0 append-only; includes 10 NEW tests — --tests check mandatory)
- Started: 2026-12-06 02:57 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 7f61fc344b62b53274436843e67a645564c76f24 on port/s2-w82; changed-file list confirmed via `git diff --name-only b6192dc 7f61fc3` on PC (1 file, +782/-0 per `git diff --stat`):
  - crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (+782), blob 0f954a694543997ddb294f9b8e5e9cee3dca5123
- Archive SHA-256 PC == VM: 56202c04383864c9b183194214b3b438df81fde06e1fa55af97c620edbe124b8 (7,822,402 bytes), scp with options inline and quoted.
- Extraction: 525 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (461 files, 245,265 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: ni_runtime_dtors.rs raw git-blob SHA-1 == PC ls-tree value at 7f61fc3 (0f954a694543997ddb294f9b8e5e9cee3dca5123).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m5b/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m5b/: check-core.log, check-core-tests.log

- `cargo check -p fo3_gamebryo_core` : EXIT=0, Finished in 28.19s. Genuine compile: dependency sequence (proc-macro2/quote/syn/rustversion/unicode-ident/crc32fast/encoding_rs/thiserror/slotmap compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm") then "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-f4-m5b/tree/crates/fo3_gamebryo_core)".
- `cargo check -p fo3_gamebryo_core --tests` : EXIT=0, Finished in 5.83s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory, commit adds 10 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_gamebryo_core (lib test, --tests run only): additionally unused variable `header` at bs_simple_array_dtors.rs:1154:30 and 1158:30, and function pointer comparisons do not produce meaningful results (reserved_noops.rs:41) — all pre-existing, untouched files (same set as S2-CK-F4-M5).
- **NEW warnings from the appended region of ni_runtime_dtors.rs: NONE.** No warnings from ni_runtime_dtors.rs in either run.

## Verdict
PASS — both checks exit 0, blob identity verified for the sole changed file, and no new warnings originate from the appended region of ni_runtime_dtors.rs.
