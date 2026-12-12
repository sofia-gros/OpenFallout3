# S2-CK-BESPOKE-7 — VM cargo-check lane

- Commit: a6f2b4e4466beedafe5519655fd31a76815259df on branch port/s2-w66 (PC A:\Project\openfo3-s2-w66), base e7f2dc5
- Crate: fo3_gamebryo_core, changed file: crates/fo3_gamebryo_core/src/extra_data.rs (+855/-16, includes ~30 NEW tests)
- Started: 2026-12-05 23:13 JST (lane start)
- Stage: DONE — VERDICT PASS

## Log
- [23:13] Status file created early per brief.
- PC HEAD verified a6f2b4e4466beedafe5519655fd31a76815259df on port/s2-w66; PC ls-tree blob for extra_data.rs = 173e9de15f90f48163433beb4fd8bd656edb4426
- Archive SHA-256 PC == VM: efdae768d8858cf427da55940103db17fa328c1182bc5e775ef12f58a4e5e784 (7,774,469 bytes)
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile)
- CRLF: archive arrived CRLF (460 files, 239,009 CRLF); LF-normalized whole tree; post-normalization extra_data.rs raw git-blob SHA-1 = 173e9de15f90f48163433beb4fd8bd656edb4426 == PC ls-tree value. Blob identity verified.

## Checks
Both under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke-7/target, toolchain 1.99.1 on PATH inside flock env. Logs: ~/workspace/openfallout3/step2-scratch-ck-bespoke-7/cargo-check.log and cargo-check-tests.log
- cargo check -p fo3_gamebryo_core : EXIT=0, Finished in 26.23s. Genuine compile: "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-bespoke-7/tree/crates/fo3_gamebryo_core)" + full dependency sequence (proc-macro2, syn, fo3_esm, glam, etc.).
- cargo check -p fo3_gamebryo_core --tests : EXIT=0, Finished in 4.78s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory here since the commit added ~30 new tests).

## Warnings (full list)
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, both runs.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, both runs (same as prior bespoke lanes).
- fo3_gamebryo_core (lib test, --tests run only): additionally function-pointer-comparison warning at reserved_noops.rs:41 — in an untouched file, not introduced by this commit.
- NEW warnings from extra_data.rs: NONE (grep confirms no warning references extra_data.rs in either run).

## Verdict
PASS — both checks exit 0, blob identity verified, no new warning from the changed file.
