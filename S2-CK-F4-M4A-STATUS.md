# S2-CK-F4-M4A — VM cargo-check lane

- Commit: 8fc42e2ed37652622c3410f8fd068c1ae815b135 on branch port/s2-w78 (PC A:\Project\openfo3-s2-w78), base e72a558
- Crate: fo3_gamebryo_core ONLY (1 file, bs_simple_array_dtors.rs, +576/-0 append-only, includes 9 NEW tests — --tests check mandatory)
- Started: 2026-12-06 02:07 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified 8fc42e2ed37652622c3410f8fd068c1ae815b135 on port/s2-w78; changed-file list confirmed via `git diff --name-only e72a558 8fc42e2` on PC (1 file, +576/-0 per `git diff --stat`):
  - crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs, blob 0710502891ef637111e6f67c5bf461a045a8dc88
- Archive SHA-256 PC == VM: 961d4c50535115e8e136064608cd68f49e944eb1d041137e1bc4e514a9e3e012 (7,801,584 bytes), scp with options inline and quoted.
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (460 files, 242,238 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: bs_simple_array_dtors.rs raw git-blob SHA-1 == PC ls-tree value at 8fc42e2 (0710502891ef637111e6f67c5bf461a045a8dc88).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m4a/target, toolchain 1.99.1 on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m4a/: check-core.log, check-core-tests.log

- `cargo check -p fo3_gamebryo_core` : EXIT=0, Finished in 34.17s. Genuine compile: dependency sequence (proc-macro2/quote/syn compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder, glam checks; "Checking fo3_esm") then "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-f4-m4a/tree/crates/fo3_gamebryo_core)".
- `cargo check -p fo3_gamebryo_core --tests` : EXIT=0, Finished in 7.04s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory, commit adds 9 new tests in this crate).

## Warnings (full list, all runs)
- fo3_esm (lib, both runs): unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, untouched files.
- fo3_gamebryo_core (lib, both runs): value assigned to `world` never read (geometry.rs:1072) — pre-existing, untouched file.
- fo3_gamebryo_core (lib test, --tests run only): additionally function pointer comparisons do not produce meaningful results (reserved_noops.rs:41) — pre-existing, untouched file.
- **NEW warnings from the changed file bs_simple_array_dtors.rs (--tests run only, 2 warnings):**
  - unused variable `header` at bs_simple_array_dtors.rs:1154:30 in `recording_entry_a_new(header: *mut BsSimpleArrayHeader, _buffer: *mut u8)` — help suggests prefixing with underscore `_header`.
  - unused variable `header` at bs_simple_array_dtors.rs:1158:30 in `recording_entry_b_new(header: *mut BsSimpleArrayHeader, _buffer: *mut u8)` — same.
  - No warnings from bs_simple_array_dtors.rs in the non-tests (lib) run; these are test-code-only warnings. They do not affect the exit-0 PASS verdict but are flagged separately per brief.

## Verdict
PASS — both checks exit 0, blob identity verified for the changed file. Note the 2 NEW test-only unused-variable warnings from bs_simple_array_dtors.rs above.
