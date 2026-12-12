# S2-CK-BESPOKE-8A — VM cargo-check lane

- Commit: deec2ff97a511f581bda70cf1228586e920ebec4 on branch port/s2-w67 (PC A:\Project\openfo3-s2-w67), base ef78ff4
- Crate: fo3_gamebryo_core, changed file: crates/fo3_gamebryo_core/src/extra_data.rs (+162/-0, includes 8 NEW tests)
- Started: 2026-12-05 23:46 JST (lane start)
- Stage: DONE — VERDICT PASS

## Log
- [23:46] Status file created early per brief.
- PC HEAD verified deec2ff97a511f581bda70cf1228586e920ebec4 on port/s2-w67; PC ls-tree blob for extra_data.rs = 4444f7cb7c2432ff0671eb5968e1da3ee586168d
- Archive SHA-256 PC == VM: 5af68be55f6a0c3af6fb9b33878b96cb0d0ea3a6a0ded43b59dcb22bd6d0d576 (7,776,717 bytes)
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile)
- CRLF: archive arrived CRLF (460 files, 239,292 CRLF); LF-normalized whole tree; post-normalization extra_data.rs raw git-blob SHA-1 = 4444f7cb7c2432ff0671eb5968e1da3ee586168d == PC ls-tree value. Blob identity verified.

## Checks
Both under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke-8a/target, toolchain 1.99.1 on PATH inside flock env. Logs: ~/workspace/openfallout3/step2-scratch-ck-bespoke-8a/cargo-check.log and cargo-check-tests.log
- cargo check -p fo3_gamebryo_core : EXIT=0, Finished in 27.10s. Genuine compile: "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-bespoke-8a/tree/crates/fo3_gamebryo_core)" + full dependency sequence (proc-macro2, syn, fo3_esm, glam, etc.).
- cargo check -p fo3_gamebryo_core --tests : EXIT=0, Finished in 5.17s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory here since the commit added 8 new tests).

## Warnings (full list)
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, both runs.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, both runs (same as prior bespoke lanes).
- fo3_gamebryo_core (lib test, --tests run only): additionally function-pointer-comparison warning at reserved_noops.rs:41 — in an untouched file, not introduced by this commit.
- NEW warnings from extra_data.rs: NONE (grep confirms no warning references extra_data.rs in either run).

## Verdict
PASS — both checks exit 0, blob identity verified, no new warning from the changed file.
