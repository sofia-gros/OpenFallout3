# S2-CK-BESPOKE-6-FIX-2 — VM cargo-check lane

- Commit: e7f2dc58bafd290d21c0ee2d9032d8d9e3cd1fbd on branch port/s2-w65 (PC A:\Project\openfo3-s2-w65), base 353a664
- Crate: fo3_gamebryo_core, file: crates/fo3_gamebryo_core/src/extra_data.rs (+34/-18, incl. changed TEST assertions)
- Started: 2026-12-05 22:58 JST (lane start)
- Stage: DONE — VERDICT PASS

## Log
- [22:58] Status file created early per brief.
- PC HEAD verified e7f2dc5; PC ls-tree blob for extra_data.rs = 0c853e16ded23cf473a7b0164fa343ab1c40659c
- Archive SHA-256 PC == VM: 1ad03d9be0aafc8a96cb061bc7b97332aba2f1a5bfee44fd70892507f3a4b77c (7,768,973 bytes)
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile)
- CRLF: archive arrived CRLF (460 files, 238,170 CRLF — unlike prior lane's 0); LF-normalized whole tree; post-normalization extra_data.rs raw git-blob SHA-1 = 0c853e16ded23cf473a7b0164fa343ab1c40659c == PC ls-tree value. Blob identity verified.

## Checks
Both under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke-6-fix-2/target, toolchain 1.99.1 on PATH inside flock env. Log: ~/workspace/openfallout3/step2-scratch-ck-bespoke-6-fix-2/cargo-check.log
- cargo check -p fo3_gamebryo_core : EXIT=0, Finished in 25.08s. Genuine compile: "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-bespoke-6-fix-2/tree/crates/fo3_gamebryo_core)" + full dependency sequence.
- cargo check -p fo3_gamebryo_core --tests : EXIT=0, Finished in 5.65s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory here since the commit changed TEST assertions).

## Warnings (full list)
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, both runs.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, both runs (same as S2-CK-BESPOKE-6).
- fo3_gamebryo_core (lib test, --tests run only): additionally function-pointer-comparison warning at reserved_noops.rs:41 — in an untouched file, not introduced by this commit.
- NEW warnings from extra_data.rs: NONE (no warning references extra_data.rs in either run).

## Verdict
PASS — both checks exit 0, blob identity verified, no new warning from the changed file.
