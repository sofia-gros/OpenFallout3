# S2-CK-BESPOKE-8D1B — VM cargo-check lane

- Commit: 55e44ba2ef3eaba69a7b00c494aade1757a94b15 on branch port/s2-w71 (PC A:\Project\openfo3-s2-w71), base 3dd74a3
- Crate: fo3_gamebryo_core, one changed file: crates/fo3_gamebryo_core/src/extra_data.rs (+1019/-192, includes 13 NEW tests)
- Started: 2026-12-06 00:15 JST (lane start)
- Stage: DONE — VERDICT PASS

## Log
- [00:15] Status file created early per brief.
- PC HEAD verified 55e44ba2ef3eaba69a7b00c494aade1757a94b15 on port/s2-w71; PC ls-tree blob for extra_data.rs = e95ac1fbcc4a05b2df43fa1d1f8faacf16724b24; stat confirms +1019/-192, 1 file.
- Archive SHA-256 PC == VM: b4fa3c1e26dec301c93eed8f234d8e2b2d1abded7f58be262e99a74fdaba42d6 (7,788,369 bytes)
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile)
- CRLF: archive arrived CRLF (460 files, 240,434 CRLF); LF-normalized whole tree; post-normalization extra_data.rs raw git-blob SHA-1 = e95ac1fbcc4a05b2df43fa1d1f8faacf16724b24 == PC ls-tree value. Blob identity verified.

## Checks
Both under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke-8d1b/target, toolchain 1.99.1 on PATH inside flock env. Logs: ~/workspace/openfallout3/step2-scratch-ck-bespoke-8d1b/cargo-check.log and cargo-check-tests.log
- cargo check -p fo3_gamebryo_core : EXIT=0, Finished in 25.98s. Genuine compile: "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-bespoke-8d1b/tree/crates/fo3_gamebryo_core)" + full dependency sequence (proc-macro2, syn, fo3_esm, glam, etc.).
- cargo check -p fo3_gamebryo_core --tests : EXIT=0, Finished in 4.85s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory here since the commit added 13 new tests).

## Warnings (full list)
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, both runs.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, both runs. This is exactly the one pre-existing lib warning the lane reported; it is NOT from extra_data.rs / changed regions.
- fo3_gamebryo_core (lib test, --tests run only): additionally function-pointer-comparison warning at reserved_noops.rs:41 — in an untouched file, not introduced by this commit (same as 8D1A).
- NEW warnings from extra_data.rs: NONE (grep confirms no warning references extra_data.rs in either run).

## Verdict
PASS — both checks exit 0, blob identity verified, no new warning from the changed file.
