# S2-CK-S003-NEXT24 lane status (VM cargo check)

- Lane S2-CK-S003-NEXT24 started 2026-12-05 10:03 JST. VM compile/test pre-check of the NEXT24 commit (short 86d9f92, parent f18ad65) on PC worktree A:\Project\openfo3-s2-w01 (fo3_esm, tagged_holders).
- OWNER PRE-AUTHORIZATION: git/builds/tests on this project's own worktrees via the PC SSH helper are pre-authorized, including reading this project's own git/build/test output. Local only — NO pushes, no GitHub writes. Key material off-limits; scp options inline and quoted, never in a shell variable.
- Full commit hash (resolved on PC via git rev-parse): **86d9f922fefd7871cafd5496e1e067cf0dca1364**, parent f18ad6550f981760394deb7c8aa174eed9d287ed (matches expected parent f18ad65).
- Archive: PC `git archive --format=tar` of the full hash → A:\tmp\ck-next24.tar; PC-side SHA-256 9CB376FF4050B2B044E90F8F759ADC4568024C68D6EB7F347A65E9C488507F16, size 10752000 bytes.
- Transfer: single-file scp (options inline+quoted) to step2-scratch-ck-next24/ck-next24.tar; VM-side SHA-256 9cb376ff4050b2b044e90f8f759adc4568024c68d6eb7f347a65e9c488507f16 and size 10752000 — MATCH. scp exited 0 before extraction began.
- Extraction: Python tarfile.next()+extractfile() with per-member length checks — 406 files extracted, zero length mismatches. tagged_holders registered at lib.rs line 21.
- Stage: DONE.

## Result (2026-12-05, VM, cargo/rustc 1.99.1, flock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-ck-next24/target)
- **CHECK-PASS**: `cargo check -p fo3_esm` exit 0; only the 2 pre-existing lib warnings (unused import in records/image_space.rs, unused mut in records/dial.rs); none in the new/changed code.
- **TEST-PASS**: `cargo test -p fo3_esm` exit 0.
  - lib: **240 passed / 0 failed** (expected 240/0 — parent f18ad65 baseline 232 + 8 new tagged_holders tests. NOT 232: no stale-binary signature.)
  - integration: 9+1+6+8+5+6+2 = **37 passed / 0 failed** (expected 37/0).
  - doc-tests: 0.
  - **Total: 277 passed / 0 failed** (expected 277/0).
- Commit verified by FULL hash: **86d9f922fefd7871cafd5496e1e067cf0dca1364** (parent f18ad6550f981760394deb7c8aa174eed9d287ed). Archive SHA-256 9cb376ff4050b2b044e90f8f759adc4568024c68d6eb7f347a65e9c488507f16, size 10752000 — PC and VM sides identical.
- No ledger edits, no code edits, no PC builds by this lane. Scratch: ~/workspace/openfallout3/step2-scratch-ck-next24/ (ck-next24.tar, tree/, target/).
- Expected: check PASS; lib 240/0, integration 37/0, total 277/0. A lib count of 232 would be a stale-binary signature — will flag explicitly if seen.
