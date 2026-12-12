# S2-CK-S003-NEXT25-FIX2 — VM cargo check/test gate

- Lane: S2-CK-S003-NEXT25-FIX2 (independent compile+test evidence only; no code/ledger edits, no flips)
- Target commit: 41ee789a85925a1255052802c7be29ec86af1018
- PC worktree: A:\Project\openfo3-s2-w01, crate: fo3_esm
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-next25fix2/
- Started: 2026-12-05 10:33 JST
- VM toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (verified: cargo 1.99.1, rustc 1.99.1)

## EXPECTED counts (tripwire, recorded BEFORE running)
- lib: 247 passed / 0 failed
- integration: 37 passed / 0 failed
- doc: 0
- total: 284 / 0
- The fix added NO new test functions (rewrote failure-half assertions of existing zero-key test in place).
- If 251 lib tests appear = pre-dedup stale shape: STOP, record, do not report PASS.
- Expected warnings (2, pre-existing): unused import `Read` in records/image_space.rs:32; unused mut in records/dial.rs:471.
- Expected extracted file count: 407 files.

## Stages
- [x] Status file created, toolchain verified
- [x] git archive named commit on PC -> A:\tmp\ck-next25fix2.tar + PC-side SHA-256
- [x] scp tar to VM scratch, SHA-256 verify
- [x] Extract via Python tarfile next()+extractfile() per member with length checks; file count check
- [x] cargo check -p fo3_esm (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR) — PASS, exit 0, 20.80s; exactly the 2 expected warnings (unused import `Read` image_space.rs:32; unused mut dial.rs:471). Full log: scratch check.log
- [x] cargo test -p fo3_esm (flock) — PASS, exit 0. Full log: scratch test.log

## Results — PASS (all counts match the pre-registered tripwire exactly)
- cargo check: exit 0, finished in 20.80s; exactly the 2 expected pre-existing warnings (unused import `Read`, records/image_space.rs:32; unused mut, records/dial.rs:471).
- cargo test: exit 0
  - lib unittests: **247 passed / 0 failed** (NOT 251 — no stale pre-dedup shape)
  - integration: **37 passed / 0 failed** (environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2)
  - doc-tests: 0 passed / 0 failed
  - **total: 284 passed / 0 failed** — matches expected 284/0
- Exact commands run (in extracted tree, scratch target dir):
  - `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-next25fix2/target cargo check -p fo3_esm`
  - same wrapper with `cargo test -p fo3_esm`
- Commit verified: 41ee789a85925a1255052802c7be29ec86af1018 (archived by name from A:\Project\openfo3-s2-w01, not live HEAD)
- Verdict: **PASS** at the exact FIX2 commit. No code or ledger edits made by this lane; nothing flipped.

## Evidence
- Commit verified on PC before archiving: `git rev-parse 41ee789a85925a1255052802c7be29ec86af1018` returned the full hash; log subject: "S003 NEXT25 FIX2: file state copy falls through to the copy tail with state zero when the header load fails"
- Archive: A:\tmp\ck-next25fix2.tar, 10,772,480 bytes
- SHA-256 (PC, certutil): d62b69565abb55ebbde0b4b27bd6e5fd5c5e009c472d09875a1958904184590d
- SHA-256 (VM, sha256sum): d62b69565abb55ebbde0b4b27bd6e5fd5c5e009c472d09875a1958904184590d — MATCH, size 10,772,480 bytes
- Extraction: Python tarfile next()+extractfile() per member with per-file length checks (extract.py in scratch): members=470, files=407, dirs=63, extracted_files_on_disk=407 — file count matches expected 407, no length mismatches.

## Log
- 10:33 JST: lane started; status file created.
- 10:34 JST: archive created on PC at the named commit (not live HEAD).
- 10:35 JST: scp complete, hash verified.
- 10:36 JST: extraction complete (407 files). cargo check starting under flock.
- 10:37 JST: cargo check PASS (exit 0, 20.80s, 2 expected warnings only).
- 10:38 JST: cargo test PASS (exit 0): lib 247/0, integration 37/0, doc 0, total 284/0. Lane complete.
