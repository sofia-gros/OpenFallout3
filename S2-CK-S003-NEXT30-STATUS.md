# S2-CK-S003-NEXT30 — STATUS

Lane: S2-CK-S003-NEXT30 (VM cargo-check, read-only)
Slice: S003 NEXT30 @ commit 95fe586ce06b8a52cf8939ad5bb23ca389f42b22
PC worktree: A:\Project\openfo3-s2-w01 (branch port/s2-w01)
Target file: crates/fo3_esm/src/tagged_holders.rs
Expected target-file SHA-256: b8d388306dd72e440dbe49aa995a83aa5d967bcfc56218ad159d69bf09aabee8
Scratch: ~/workspace/openfallout3/step2-scratch-ck-next30/

## Log
- 2026-12-05 13:05 JST: lane started; status file written (Improvement #22).
- Step 1 done: PC confirmed commit 95fe586ce06b8a52cf8939ad5bb23ca389f42b22 on branch port/s2-w01; git archive tar created at A:\tmp\s2-ck-next30.tar. PC-side SHA-256: 0C43E73939DB9E0F27440DED152FD9732700106D0E9D884B409DD6A8FC5A6586, size 10,926,080 bytes.
- Step 2 done: scp (inline quoted options) to VM scratch; transfer completed; VM-side SHA-256 0c43e73939db9e0f27440ded152fd9732700106d0e9d884b409dd6a8fc5a6586 — MATCHES PC-side.
- Step 3 done: Python tarfile next()+extractfile() extraction with per-member length checks: 470 members total, 407 files extracted, 0 length mismatches.
- Step 4 done with a line-ending note: extracted tagged_holders.rs raw SHA-256 = 49b90046664a672925f2b7dbca0005034467078cbe59a0d0ae7d8545ed46f4ab because git archive emitted CRLF line endings (4,196/4,196 lines CRLF). LF-normalized content SHA-256 = b8d388306dd72e440dbe49aa995a83aa5d967bcfc56218ad159d69bf09aabee8 — EXACTLY the recorded hash. Cross-proof: git blob SHA-1 of the LF-normalized extracted content = f3a1af36cc7742ca7e98c710f8a760bee67ac311, identical to the PC-reported blob id of 95fe586:crates/fo3_esm/src/tagged_holders.rs. Content identity confirmed; difference is line endings only. NEXT30 markers present: pub fn place_walk_node (line 1975), ModeOwner::apply_mode (line 2529).
- Step 5 done: cargo check -p fo3_esm under flock (CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, toolchain cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin). EXIT CODE 0, duration 21 s, 0 errors, 2 warnings (unused_imports + unused_mut, both pre-existing style warnings in crates/fo3_esm/src/records/dial.rs area; ZERO warnings/errors reference tagged_holders.rs). Full log: step2-scratch-ck-next30/cargo-check.log.

## RESULT: PASS
Commit 95fe586ce06b8a52cf8939ad5bb23ca389f42b22 verified end-to-end; NEXT30 tagged_holders.rs content identity proven (LF SHA-256 + git blob SHA-1 both match PC records); cargo check -p fo3_esm green (exit 0, 0 errors, 2 unrelated warnings). No ledger edits, no code edits made.
