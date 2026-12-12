# S2-CK-BESPOKE-8D1A — VM cargo-check lane

- Commit: 3dd74a3b7fdeeae624489327c649f4e0e9c66113 on branch port/s2-w70 (PC A:\Project\openfo3-s2-w70), base ef78ff4
- Crate: fo3_gamebryo_core, changed file: crates/fo3_gamebryo_core/src/extra_data.rs (+574/-97, includes 15 NEW tests + 4 rewritten)
- Started: 2026-12-05 23:58 JST (lane start)
- Stage: DONE — VERDICT PASS

## Log
- [23:58] Status file created early per brief.
- PC HEAD verified 3dd74a3b7fdeeae624489327c649f4e0e9c66113 on port/s2-w70; PC ls-tree blob for extra_data.rs = e3963d73139981ebaba2758e94698e488919f9b5; stat confirms +574/-97, 1 file.
- Archive SHA-256 PC == VM: 2343c2006ccffa2fde60289a855588ddba6851efba8077062864c60efd5b692f (7,780,690 bytes)
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile)
- CRLF: archive arrived CRLF (460 files, 239,607 CRLF); LF-normalized whole tree; post-normalization extra_data.rs raw git-blob SHA-1 = e3963d73139981ebaba2758e94698e488919f9b5 == PC ls-tree value. Blob identity verified.

## Checks
Both under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke-8d1a/target, toolchain 1.99.1 on PATH inside flock env. Logs: ~/workspace/openfallout3/step2-scratch-ck-bespoke-8d1a/cargo-check.log and cargo-check-tests.log
- cargo check -p fo3_gamebryo_core : EXIT=0, Finished in 24.40s. Genuine compile: "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-bespoke-8d1a/tree/crates/fo3_gamebryo_core)" + full dependency sequence (proc-macro2, syn, fo3_esm, glam, etc.).
- cargo check -p fo3_gamebryo_core --tests : EXIT=0, Finished in 5.38s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory here since the commit added 15 new tests + 4 rewritten).

## Warnings (full list)
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, both runs.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, both runs. This is exactly the one pre-existing lib warning the lane reported; it is NOT from extra_data.rs / changed regions.
- fo3_gamebryo_core (lib test, --tests run only): additionally function-pointer-comparison warning at reserved_noops.rs:41 — in an untouched file, not introduced by this commit.
- NEW warnings from extra_data.rs: NONE (grep confirms no warning references extra_data.rs in either run).

## Verdict
PASS — both checks exit 0, blob identity verified, no new warning from the changed file.
