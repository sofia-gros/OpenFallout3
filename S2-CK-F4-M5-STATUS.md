# S2-CK-F4-M5 — VM cargo-check lane

- Commit: b6192dc520523d0f97bf49aeb7d6d9d3e0ddb3ea on branch port/s2-w81 (PC A:\Project\openfo3-s2-w81), base e9bd36b
- Crate: fo3_gamebryo_core ONLY (new module ni_runtime_dtors.rs + 1 lib.rs registration line, +616; includes 8 NEW tests — --tests check mandatory)
- Started: 2026-12-06 02:43 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified b6192dc520523d0f97bf49aeb7d6d9d3e0ddb3ea on port/s2-w81; changed-file list confirmed via `git diff --name-only e9bd36b b6192dc` on PC (2 files, +616/-0 per `git diff --stat`):
  - crates/fo3_gamebryo_core/src/lib.rs (+1), blob 7c5697814c4410b6ddb95bae2b31fb6e232b7f87
  - crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (+615), blob 60fef1a61a7e7ed0fdf72445912d3a1898265b8d
- Archive SHA-256 PC == VM: 6e69425c6e0f7b147e60d6fc21fdc414d740050ee99052bac399c6dbf76126c0 (7,817,643 bytes), scp with options inline and quoted.
- Extraction: 525 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (461 files, 244,483 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: ni_runtime_dtors.rs AND lib.rs raw git-blob SHA-1 == PC ls-tree values at b6192dc (60fef1a61a7e7ed0fdf72445912d3a1898265b8d and 7c5697814c4410b6ddb95bae2b31fb6e232b7f87 respectively).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m5/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m5/: check-core.log, check-core-tests.log

- `cargo check -p fo3_gamebryo_core` : EXIT=0, Finished in 29.68s. Genuine compile: dependency sequence (proc-macro2/quote/syn/rustversion/unicode-ident/crc32fast/encoding_rs/thiserror/slotmap compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm") then "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-f4-m5/tree/crates/fo3_gamebryo_core)".
- `cargo check -p fo3_gamebryo_core --tests` : EXIT=0, Finished in 5.31s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory, commit adds 8 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_gamebryo_core (lib test, --tests run only): additionally unused variable `header` at bs_simple_array_dtors.rs:1154:30 and 1158:30, and function pointer comparisons do not produce meaningful results (reserved_noops.rs:41) — all pre-existing, untouched files (same set as S2-CK-F4-M4C).
- **NEW warnings from ni_runtime_dtors.rs: NONE.** No warnings from ni_runtime_dtors.rs or lib.rs in either run.

## Verdict
PASS — both checks exit 0, blob identity verified for both changed files, and no new warnings originate from ni_runtime_dtors.rs.
