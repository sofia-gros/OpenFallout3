# S2-CK-F4-M4B — VM cargo-check lane

- Commit: 185d1ec47aca052620965cd848611b46c4a4e103 on branch port/s2-w79 (PC A:\Project\openfo3-s2-w79), base 8fc42e2
- Crate: fo3_gamebryo_core ONLY (1 file, bs_simple_array_dtors.rs, +674/-0 append-only, includes 7 NEW tests — --tests check mandatory)
- Started: 2026-12-06 02:18 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 185d1ec47aca052620965cd848611b46c4a4e103 on port/s2-w79; changed-file list confirmed via `git diff --name-only 8fc42e2 185d1ec` on PC (1 file, +674/-0 per `git diff --stat`):
  - crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs, blob e210539d8ab31b8f58c08f8ddaf373b6130e9be1
- Archive SHA-256 PC == VM: 4f679af172243ea5a22b6bf921ccd6d1e6704d7212e90787dc50aef3d989f283 (7,806,584 bytes), scp with options inline and quoted.
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (460 files, 242,912 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: bs_simple_array_dtors.rs raw git-blob SHA-1 == PC ls-tree value at 185d1ec (e210539d8ab31b8f58c08f8ddaf373b6130e9be1).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m4b/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m4b/: check-core.log, check-core-tests.log

- `cargo check -p fo3_gamebryo_core` : EXIT=0, Finished in 35.97s. Genuine compile: dependency sequence (proc-macro2/quote/syn compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm") then "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-f4-m4b/tree/crates/fo3_gamebryo_core)".
- `cargo check -p fo3_gamebryo_core --tests` : EXIT=0, Finished in 8.17s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory, commit adds 7 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_gamebryo_core (lib test, --tests run only): additionally function pointer comparisons do not produce meaningful results (reserved_noops.rs:41) — pre-existing, untouched file.
- **Warnings from the changed file bs_simple_array_dtors.rs (--tests run only, 2 warnings) — NOT new in this commit:**
  - unused variable `header` at bs_simple_array_dtors.rs:1154:30 in `recording_entry_a_new(header: *mut BsSimpleArrayHeader, _buffer: *mut u8)` — help suggests prefixing with underscore `_header`.
  - unused variable `header` at bs_simple_array_dtors.rs:1158:30 in `recording_entry_b_new(header: *mut BsSimpleArrayHeader, _buffer: *mut u8)` — same.
  - These lines pre-date this commit: base 8fc42e2 file is 1,480 lines, this commit appends lines 1,481–2,154 (+674); 1154/1158 lie in the base region and were already flagged as new in the preceding M4A check of 8fc42e2. No warnings originate from the appended region (lines ≥1481), and no warnings from bs_simple_array_dtors.rs appear in the non-tests (lib) run. **0 NEW warnings from bs_simple_array_dtors.rs in commit 185d1ec.**

## Verdict
PASS — both checks exit 0, blob identity verified for the changed file. 0 new warnings from the changed file in this commit (the 2 header warnings at 1154/1158 are carried over from base 8fc42e2).
