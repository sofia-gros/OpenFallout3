# S2-CK-F4-M4C — VM cargo-check lane

- Commit: e9bd36b231d5e58f1bc0a0c6eab7f22c981b1bc6 on branch port/s2-w80 (PC A:\Project\openfo3-s2-w80), base 185d1ec
- Crate: fo3_gamebryo_core ONLY (1 file, bs_simple_array_dtors.rs, +955/-0 append-only, includes 9 NEW tests — --tests check mandatory)
- Started: 2026-12-06 02:26 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified e9bd36b231d5e58f1bc0a0c6eab7f22c981b1bc6 on port/s2-w80; changed-file list confirmed via `git diff --name-only 185d1ec e9bd36b` on PC (1 file, +955/-0 per `git diff --stat`):
  - crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs, blob 2548f55a5646184647f4660dc5dd8441b38909c8
- Archive SHA-256 PC == VM: 10bf704901ac070e3cb726b122c95e1f570da340a146ae2d923fba0ddfb48fe6 (7,812,838 bytes), scp with options inline and quoted.
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (460 files, 243,867 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: bs_simple_array_dtors.rs raw git-blob SHA-1 == PC ls-tree value at e9bd36b (2548f55a5646184647f4660dc5dd8441b38909c8).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m4c/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m4c/: check-core.log, check-core-tests.log

- `cargo check -p fo3_gamebryo_core` : EXIT=0, Finished in 32.43s. Genuine compile: dependency sequence (proc-macro2/quote/syn/rustversion/unicode-ident/crc32fast/encoding_rs/thiserror/slotmap compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm") then "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-f4-m4c/tree/crates/fo3_gamebryo_core)".
- `cargo check -p fo3_gamebryo_core --tests` : EXIT=0, Finished in 6.51s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory, commit adds 9 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_gamebryo_core (lib test, --tests run only): additionally function pointer comparisons do not produce meaningful results (reserved_noops.rs:41) — pre-existing, untouched file.
- bs_simple_array_dtors.rs (--tests run only, 2 warnings): unused variable `header` at lines 1154:30 and 1158:30 (`recording_entry_a_new` / `recording_entry_b_new`). These are the KNOWN pre-existing M4a-era test-code warnings named in the brief — lines 1154/1158 sit well before the appended region (file is 3,109 lines; the +955 append occupies lines 2155–3109).
- **NEW warnings from the appended region of bs_simple_array_dtors.rs: NONE.** No warnings from bs_simple_array_dtors.rs at all in the non-tests (lib) run.

## Verdict
PASS — both checks exit 0, blob identity verified for the changed file, and no new warnings originate from the appended region (the only bs_simple_array_dtors.rs warnings are the 2 known pre-existing M4a-era test-code warnings at lines 1154/1158).
