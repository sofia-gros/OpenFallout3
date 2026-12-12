# S2-CK-F4-M2 — VM cargo-check lane

- Commit: b7affe2503ba79b282e0a3fb4e52d79ee23beeed on branch port/s2-w74 (PC A:\Project\openfo3-s2-w74), base b373511
- Crates: fo3_bsa AND fo3_navigation — 2 files, +453/-3, 8 NEW tests (both crates — --tests checks mandatory)
- Started: 2026-12-06 01:00 JST
- Stage: DONE — VERDICT PASS

## Archive / extraction
- PC HEAD verified b7affe2503ba79b282e0a3fb4e52d79ee23beeed on port/s2-w74; changed-file list confirmed via `git diff --name-only b373511 b7affe2` on PC (2 files, +453/-3 per `git diff --stat`):
  - crates/fo3_bsa/src/archive_accessors.rs, blob 92710e465eee62528f8fb02c75344a927edf8424
  - crates/fo3_navigation/src/path_handler.rs, blob 63f049218a13ad499a0f4aae629a36fb69c44f5a
- Archive SHA-256 PC == VM: 1fbb1052b0be48b9251dc2928bb60092425c488fb554595ff091b69d3cff97ba (7,798,885 bytes), scp with options inline and quoted.
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile).
- CRLF: archive arrived CRLF (460 files, 241,659 CRLF); LF-normalized whole tree before blob check.
- Blob identity verified post-normalization: both changed files' raw git-blob SHA-1s == PC ls-tree values at b7affe2 (see blobs above).

## Checks
All under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-f4-m2/target, toolchain 1.99.1 (cargo 1.99.1) on PATH inside flock env. Logs in ~/workspace/openfallout3/step2-scratch-ck-f4-m2/: check-bsa.log, check-bsa-tests.log, check-nav.log, check-nav-tests.log

- `cargo check -p fo3_bsa` : EXIT=0, Finished in 19.71s. Genuine compile: dependency sequence (proc-macro2/quote/crc32fast compiles; cfg-if, simd-adler32, adler2, miniz_oxide, flate2, byteorder checks) then "Checking fo3_bsa v0.1.0 (.../step2-scratch-ck-f4-m2/tree/crates/fo3_bsa)".
- `cargo check -p fo3_bsa --tests` : EXIT=0, Finished in 1.29s, "Checking fo3_bsa" present again (lib test target type-checked — mandatory, commit adds new tests in this crate).
- `cargo check -p fo3_navigation` : EXIT=0, Finished in 14.12s. Genuine compile: dependency sequence (scopeguard, core_detect, simdutf8, glam, fo3_esm, fo3_gamebryo_core) then "Checking fo3_navigation v0.1.0 (.../tree/crates/fo3_navigation)".
- `cargo check -p fo3_navigation --tests` : EXIT=0, Finished in 0.41s (deps warm), "Checking fo3_navigation" present again (lib test target type-checked — mandatory, commit adds new tests in this crate).

## Warnings (full list, all runs)
- fo3_bsa (both runs): no warnings.
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, nav runs only (bsa does not depend on fo3_esm in these checks).
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, nav runs.
- fo3_navigation (lib): unused import `glam::Vec3` (astar.rs:4) — pre-existing, untouched file.
- fo3_navigation (lib test, --tests run only): additionally unused import `glam::Vec3` (astar.rs:141), unused mut (astar.rs:147), unused mut (astar.rs:162) — all in untouched astar.rs test code, not introduced by this commit.
- NEW warnings from the 2 changed files (archive_accessors.rs / path_handler.rs): NONE — grep confirms no warning in any of the 4 logs references either changed file.

## Verdict
PASS — all four checks exit 0, blob identity verified for both changed files, no new warning from either changed file.
