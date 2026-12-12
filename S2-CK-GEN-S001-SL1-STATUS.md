# S2-CK-GEN-S001-SL1 — VM cargo-check lane

- Lane: S2-CK-GEN-S001-SL1
- Scope: cargo check -p fo3_gamebryo_core for S001 slice SL-1 implementation @ f2f96d5d3b8737c023177a9e2136ad3a24f4d009 on port/s2-w27 (stacked on d4b9d74)
- Changed file (only): crates/fo3_gamebryo_core/src/extra_data.rs
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl1/
- Deliverable: PASS/FAIL with evidence (blob-identity proof, SHA-256 both sides, cargo check exit code, warning counts, warnings in changed file)
- No code changes, no flips. Local only, no pushes.

## Stages
- [x] Status file created (early)
- [x] PC git archive of f2f96d5 from A:\Project\openfo3-s2-w27
- [x] scp single tar to VM scratch, SHA-256 verify both sides
- [x] Extract (wait for transfer complete)
- [x] Blob-identity proof: CRLF-normalized blob SHA-1 vs git ls-tree blob of f2f96d5
- [x] cargo check under flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, rustc/cargo 1.99.1
- [x] Final verdict

## Log
- Started 2026-12-05 17:03 JST (task time)

## Transfer & blob proof
- PC worktree HEAD: f2f96d5d3b8737c023177a9e2136ad3a24f4d009 (verified via ssh-pc git rev-parse HEAD in A:\Project\openfo3-s2-w27)
- PC tar: A:\tmp\ck-s001-sl1.tar, size 10475520, SHA-256 D590F65FC899A981A204ED3D977AD351D24FCA9F97D87A7FCD575536B3EDB92A
- VM tar: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl1/ck-s001-sl1.tar, size 10475520, SHA-256 d590f65fc899a981a204ed3d977ad351d24fca9f97d87a7fcd575536b3edb92a — MATCH
- Transfer waited to full completion (scp exit 0) before extracting.
- Extracted: tree/crates/fo3_gamebryo_core/src/extra_data.rs, 177591 bytes, 3619 CRLF line endings
- git ls-tree blob (PC, f2f96d5): d6bbdb643a962d947de132fdd9670a9f2b942571
- Extracted file CRLF->LF normalized blob SHA-1: d6bbdb643a962d947de132fdd9670a9f2b942571 — MATCH (raw CRLF blob SHA-1 cca3cd212e866ea64e3a565f41a077c655fa8974, 177591 bytes; normalized 173972 bytes)

## Cargo check
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl1/target cargo check -p fo3_gamebryo_core
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27) / rustc 1.99.1 (58cf8f9c3 2026-10-13) from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin
- Log: ~/workspace/openfallout3/step2-scratch-ck-gen-s001-sl1/cargo-check.log
- Exit code: 0
- Finished dev profile in 16.47s
- Warning count total: 0
- Warnings in changed file extra_data.rs: 0 (expected 0 — met)
- No unused-dependency or other warnings appeared in this scoped check run.

## Verdict: PASS
- Blob identity proven, SHA-256 transfer verified both sides, cargo check exit 0 with 0 warnings total / 0 in extra_data.rs.
