# S2-CK-BESPOKE-8D1B-2 — VM cargo-check lane (scoped to fix commit)

- Commit: e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08 on branch port/s2-w71 (PC A:\Project\openfo3-s2-w71), on top of 55e44ba
- Crate: fo3_gamebryo_core, one changed file: crates/fo3_gamebryo_core/src/extra_data.rs (one production line + 1 NEW test — --tests check mandatory)
- Started: 2026-12-06 00:22 JST (lane start)
- Stage: DONE — VERDICT PASS

## Log
- [00:22] Status file created early per brief. Proven archive route from S2-CK-BESPOKE-8D1B followed.
- PC HEAD verified e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08 on port/s2-w71; PC ls-tree blob for extra_data.rs = 9882eba2b3e75a22dba4a95f2a9d2b84f4b065d7.
- Archive SHA-256 PC == VM: c933047bfee7139fced3117d7a837459efcb1ab7d6f22101f62e68fe08bc9f03 (7,788,566 bytes)
- Extraction: 524 members, 0 per-member length mismatches (Python zipfile)
- CRLF: archive arrived CRLF (460 files, 240,468 CRLF); LF-normalized whole tree; post-normalization extra_data.rs raw git-blob SHA-1 = 9882eba2b3e75a22dba4a95f2a9d2b84f4b065d7 == PC ls-tree value. Blob identity verified.
- Stage: running cargo checks under flock.

## Checks
Both under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-bespoke-8d1b-2/target, toolchain 1.99.1 on PATH inside flock env. Logs: ~/workspace/openfallout3/step2-scratch-ck-bespoke-8d1b-2/cargo-check.log and cargo-check-tests.log
- cargo check -p fo3_gamebryo_core : EXIT=0, Finished in 25.04s. Genuine compile: "Checking fo3_gamebryo_core v0.1.0 (.../step2-scratch-ck-bespoke-8d1b-2/tree/crates/fo3_gamebryo_core)" with full dependency sequence.
- cargo check -p fo3_gamebryo_core --tests : EXIT=0, Finished in 5.43s, "Checking fo3_gamebryo_core" present again (lib test target type-checked — mandatory here since the commit added 1 new test).

## Warnings (full list)
- fo3_esm: unused import `Read` (records/image_space.rs:32), unused mut (records/dial.rs:471) — pre-existing, both runs.
- fo3_gamebryo_core (lib): value assigned to `world` never read (geometry.rs:1072) — pre-existing, both runs (same as parent commit 55e44ba's lane).
- fo3_gamebryo_core (lib test, --tests run only): additionally function-pointer-comparison warning at reserved_noops.rs:41 — untouched file, same as prior lanes, not introduced by this commit.
- NEW warnings from extra_data.rs: NONE (grep confirms zero mentions of extra_data in either log).

## Verdict
PASS — both checks exit 0, blob identity verified, no new warning from the changed file.
