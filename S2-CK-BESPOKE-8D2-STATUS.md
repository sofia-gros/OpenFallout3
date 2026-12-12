# S2-CK-BESPOKE-8D2 — VM cargo-check lane

- Commit: 08d671467a748a6c3888e5a8a9dc6a48e0da7c5a on branch port/s2-w72 (PC A:\Project\openfo3-s2-w72), base e93e54c
- Crate: fo3_gamebryo_core, one changed file: crates/fo3_gamebryo_core/src/extra_data.rs (+455/-2, includes 17 NEW tests)
- Started: 2026-12-06 00:29 JST (lane start)
- Stage: DONE — VERDICT PASS

## Log
- [00:29] Status file created early per brief. Following proven archive route from S2-CK-BESPOKE-8D1B.
- PC HEAD verified 08d671467a748a6c3888e5a8a9dc6a48e0da7c5a on port/s2-w72; PC ls-tree blob for extra_data.rs = c9b4bc1a3db9997a24ec660a5ae76097244a5036; stat confirms +455/-2, 1 file.
- Archive SHA-256 PC == VM: 07fa123c96ca280133fa48fe473f04794dcba0517b97bfb29c86b9ee5cb76980 (7,791,978 bytes)
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile)
- CRLF: archive arrived CRLF (460 files, 240,921 CRLF); LF-normalized whole tree (remaining CRs are lone CRs in binary PNGs / one md file, not CRLF); post-normalization extra_data.rs raw git-blob SHA-1 = c9b4bc1a3db9997a24ec660a5ae76097244a5036 == PC ls-tree value. Blob identity verified.

## Checks
Both under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke-8d2/target, toolchain 1.99.1 on PATH inside flock env. Logs: ~/workspace/openfallout3/step2-scratch-ck-bespoke-8d2/cargo-check.log and cargo-check-tests.log
(Note: the first check attempt was interrupted by a service restart mid-run after only early dependency compiles; it was re-run cleanly to completion — the log on disk is the clean re-run.)
- cargo check -p fo3_gamebryo_core : EXIT=0, Finished in 31.25s. Genuine compile: "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-bespoke-8d2/tree/crates/fo3_gamebryo_core)" + full dependency sequence (proc-macro2, syn, thiserror-impl, fo3_esm, glam, flate2, etc.).
- cargo check -p fo3_gamebryo_core --tests : EXIT=0, Finished in 7.22s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory here since the commit added 17 new tests).

## Warnings (full list)
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, both runs.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, both runs.
- fo3_gamebryo_core (lib test, --tests run only): additionally function-pointer-comparison warning at reserved_noops.rs:41 — in an untouched file, not introduced by this commit (same as 8D1A/8D1B).
- NEW warnings from extra_data.rs: NONE (grep confirms zero references to extra_data.rs in either log).

## Verdict
PASS — both checks exit 0, blob identity verified, no new warning from the changed file.
