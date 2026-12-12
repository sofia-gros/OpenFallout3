# S2-CK-R4-D — VM cargo-check lane

- Commit: 658110e751062c8df2484a96429f2fe8eca7f412 on branch port/s2-w86 (PC A:\Project\openfo3-s2-w86), base d4a0025
- Crate: fo3_nif ONLY (1 file, bhk_runtime_dtors.rs, +567/-0 append-only; includes 10 NEW tests — --tests check mandatory)
- Started: 2026-12-06 03:17 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 658110e751062c8df2484a96429f2fe8eca7f412 on port/s2-w86; changed-file list confirmed via `git diff --name-only d4a0025 658110e` on PC (1 file, +567/-0 per `git diff --stat`):
  - crates/fo3_nif/src/bhk_runtime_dtors.rs (+567), blob 156e88838e018997b7bfc8b18d379bf5c2addcc8
- Archive SHA-256 PC == VM: ab7177f25facbcfd8b71f4cb682fe3bc387b042b0be31128f9209d3c872b59e2 (7,826,786 bytes), scp with options inline and quoted.
- Extraction: 462 file members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (462 files, 246,604 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: bhk_runtime_dtors.rs raw git-blob SHA-1 == PC ls-tree value at 658110e (156e88838e018997b7bfc8b18d379bf5c2addcc8). File is 2,120 lines; appended region = lines 1554–2120 (base file 1,553 lines + 567).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-r4-d/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-r4-d/: check-nif.log, check-nif-tests.log

- `cargo check -p fo3_nif` : EXIT=0, Finished in 26.32s. Genuine compile: dependency sequence (proc-macro2/unicode-ident/quote/rustversion/crc32fast/syn/encoding_rs/thiserror/slotmap compiles; cfg-if, adler2, simd-adler32, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm", "Checking fo3_gamebryo_core") then "Checking fo3_nif v0.1.0 (.../step2-scratch-ck-r4-d/tree/crates/fo3_nif)".
- `cargo check -p fo3_nif --tests` : EXIT=0, Finished in 3.81s, "Checking fo3_nif" present again (lib test target type-checked — mandatory, commit adds 10 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_nif: no warnings in either run.
- **NEW warnings from the appended region of bhk_runtime_dtors.rs (lines 1554–2120): NONE.** No warnings from bhk_runtime_dtors.rs in either run.

## Verdict
PASS — both checks exit 0, blob identity verified for the sole changed file, and no new warnings originate from the appended region of bhk_runtime_dtors.rs.
