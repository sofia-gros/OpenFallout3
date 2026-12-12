# S2-CK-REHOME-GIGM — VM cargo-check lane

- Lane: S2-CK-REHOME-GIGM
- Scope: VM cargo check ONLY (no code changes, no flips) for G-I…G-M re-home implementation
- Commit under test: 4c289f33e144bd493e3d6dca9d2582d3415a5fff on port/s2-w36 (stacked on 23d1ba9)
- Changed file (single): crates/fo3_gamebryo_core/src/extra_data.rs
- PC source worktree: A:\Project\openfo3-s2-w36
- VM scratch: ~/workspace/openfallout3/step2-scratch-ck-rehome-gigm/
- Check command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch target> cargo check -p fo3_gamebryo_core
- Toolchain: cargo/rustc 1.99.1 from rustup toolchain dir (bin on PATH; ~/.cargo/bin shims absent)

## Stages
- [x] Stage 0: status file created early (2026-12-05 17:35 JST start)
- [x] Stage 1: PC git archive of 4c289f3 (git archive -o file form) + ls-tree blob for extra_data.rs — PC HEAD=4c289f33e144bd493e3d6dca9d2582d3415a5fff, ls-tree blob=65bd1956dc8a220bd6a6469e63abc186a31f8553, tar size 15144960, PC SHA256 DD9D4F8DD0448C8A09EDC7DDC0826B40D1C3923696ED961A57633D986FC24A1E
- [x] Stage 2: scp single tar to VM scratch, SHA-256 verify both sides — SCP_EXIT 0, size 15144960 both sides, VM SHA256 dd9d4f8dd0448c8a09edc7ddc0826b40d1c3923696ed961a57633d986fc24a1e == PC DD9D4F8DD0448C8A09EDC7DDC0826B40D1C3923696ED961A57633D986FC24A1E — MATCH; waited for full completion before extracting
- [x] Stage 3: extract via system tar (TAR_EXIT 0, no truncation, no fallback needed); blob-identity proof: extracted extra_data.rs raw 335228 bytes / 7410 CRLF, raw blob 07f227d053d4abb9fba89514b8cf97dc459f06e2; CRLF->LF normalized 327818 bytes, blob SHA-1 65bd1956dc8a220bd6a6469e63abc186a31f8553 == git ls-tree blob of 4c289f3 (65bd1956dc8a220bd6a6469e63abc186a31f8553) — MATCH
- [x] Stage 4: cargo check -p fo3_gamebryo_core under flock — EXIT 0, Finished dev profile in 23.11s (log: step2-scratch-ck-rehome-gigm/cargo-check.log). Warnings: 3 individual warnings total (5 `^warning` lines incl. 2 crate summary lines): fo3_esm 2 (crates/fo3_esm/src/records/image_space.rs:32 unused import `Read`; crates/fo3_esm/src/records/dial.rs:471 unused mut) + fo3_gamebryo_core 1 (crates/fo3_gamebryo_core/src/geometry.rs:907 value assigned to `world` never read). Warnings in changed file extra_data.rs: 0 (no mention of extra_data.rs anywhere in log) — as expected.
- [x] Stage 5: final PASS/FAIL verdict in this file

## Evidence
- PC worktree HEAD: 4c289f33e144bd493e3d6dca9d2582d3415a5fff (matches commit under test; parent 23d1ba9 as stated)
- git ls-tree blob for crates/fo3_gamebryo_core/src/extra_data.rs at 4c289f3: 65bd1956dc8a220bd6a6469e63abc186a31f8553
- PC tar: A:\tmp\ck-gigm-4c289f3.tar via `git archive -o` (file form, no pipeline), size 15144960, SHA256 DD9D4F8DD0448C8A09EDC7DDC0826B40D1C3923696ED961A57633D986FC24A1E
- VM tar: ~/workspace/openfallout3/step2-scratch-ck-rehome-gigm/ck-gigm-4c289f3.tar, size 15144960, SHA256 dd9d4f8dd0448c8a09edc7ddc0826b40d1c3923696ed961a57633d986fc24a1e — MATCH
- Extracted extra_data.rs: raw 335228 bytes, 7410 CRLF, raw blob 07f227d053d4abb9fba89514b8cf97dc459f06e2; CRLF->LF normalized 327818 bytes, blob SHA-1 65bd1956dc8a220bd6a6469e63abc186a31f8553 == ls-tree blob — MATCH
- cargo check: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-rehome-gigm/target cargo check -p fo3_gamebryo_core (cargo/rustc 1.99.1, rustup toolchain bin on PATH) — exit 0, 3 individual warnings total, 0 in extra_data.rs
- No code changes, no flips made by this lane.

## Verdict
PASS
