# S2-CK-S003-NEXT31 — STATUS

Lane: S2-CK-S003-NEXT31 (VM cargo-check, read-only)
Slice: S003 NEXT31 @ commit f52db915dc05d51f049e2f4267d9593038151408
PC worktree: A:\Project\openfo3-s2-w01 (branch port/s2-w01)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-next31/
Expected: cargo check -p fo3_esm PASS (impl lane tests already 307/0 lib + 37/0 integration at this commit; this lane is independent check only, no full test re-run)

## Log
- 2026-12-05 13:19 JST: lane started; status file written (Improvement #22).
- Step 1 done: PC confirmed commit f52db915dc05d51f049e2f4267d9593038151408 on branch port/s2-w01, clean tree (no porcelain output); git archive tar created at A:\tmp\s2-ck-next31.tar. PC-side SHA-256: 6F031B27F70B44519D2340D07B80A572FD3371E4ED1A1865DF6FD729411ACE40, size 10,997,760 bytes.
- Step 2 done: scp completed; VM-side SHA-256 6f031b27f70b44519d2340d07b80a572fd3371e4ed1a1865df6fd729411ace40 — MATCHES PC-side, size 10,997,760 bytes.
- Step 3 done: Python tarfile next()+extractfile() extraction: 470 members, 407 files, 0 length mismatches (extract.log).
- Step 4 done: cargo check -p fo3_esm under flock (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, toolchain cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin). EXIT CODE 0, cargo Finished in 21.20s, 0 errors, 2 warnings (unused_imports in records/image_space.rs:32 + unused_mut in records/dial.rs:471, both pre-existing style warnings). Full log: step2-scratch-ck-next31/cargo-check.log.

## RESULT: PASS
Commit f52db915dc05d51f049e2f4267d9593038151408 verified end-to-end (PC HEAD/branch/clean + archive SHA-256 match PC↔VM); cargo check -p fo3_esm green (exit 0, 0 errors, 2 unrelated pre-existing warnings). No ledger edits, no code edits, no full test suite re-run (per brief).
