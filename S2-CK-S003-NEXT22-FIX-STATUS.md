# S2-CK-S003-NEXT22-FIX — VM cargo check lane

- Lane: S2-CK-S003-NEXT22-FIX (VM cargo check, Improvement #22)
- Target commit: f18ad6550f981760394deb7c8aa174eed9d287ed
- PC worktree: A:\Project\openfo3-s2-w01
- Package: fo3_esm
- Expected: check PASS; lib 232/0, integration 37/0, total 269/0 (parent 96e656f baseline 231/37/268; +1 new lib test `match_zero_node_equals_missing_second_node`)
- Stale-binary signature to flag: lib count 231

## Stages
- [x] Status file created (this file)
- [x] PC git archive of named commit -> single tar (commit verified on PC: f18ad6550f981760394deb7c8aa174eed9d287ed "S003 NEXT22 fix: compare second player node as raw token so a zero node matches a missing node")
- [x] scp single tar to ~/workspace/openfallout3/step2-scratch-ck-next22-fix/ (inline quoted options, scp exit 0)
- [x] SHA-256 + size verified: PC 91C4581E39E2DA55937E36EA22D83E672858771D129DE64AEF8554678FE112E8 / 10741760 bytes == local 91c4581e39e2da55937e36ea22d83e672858771d129de64aef8554678fe112e8 / 10741760 bytes
- [x] Extract via Python tarfile.next()+extractfile() with per-member length checks: 405 files, 63 dirs, no length mismatches
- [x] cargo check -p fo3_esm (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, rustc 1.99.1)
- [x] cargo test -p fo3_esm (same rules)
- [x] Results recorded below

## Results
- Commit verified: f18ad6550f981760394deb7c8aa174eed9d287ed (PC git rev-parse + log subject "S003 NEXT22 fix: compare second player node as raw token so a zero node matches a missing node")
- Tar SHA-256 verified: 91c4581e39e2da55937e36ea22d83e672858771d129de64aef8554678fe112e8, size 10741760 bytes (PC == local)
- Extraction: 405 files / 63 dirs, per-member length checks all passed
- **CHECK-PASS**: `cargo check -p fo3_esm` exit 0 (27.02s; 2 warnings: unused import `Read` in image_space.rs, unused `mut` in dial.rs)
- **TEST-PASS**: `cargo test -p fo3_esm` exit 0
  - lib: **232 passed / 0 failed** (includes new test `animation_dispatch::tests::match_zero_node_equals_missing_second_node ... ok`)
  - integration: **37 passed / 0 failed** (environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2)
  - doc-tests: 0 passed / 0 failed
  - **Total: 269 passed / 0 failed** — exactly as expected (parent baseline 268 + 1 new lib test)
- Stale-binary check: lib count is 232, NOT 231 — no stale-binary signature.
- Full test output: ~/workspace/openfallout3/step2-scratch-ck-next22-fix/test-output.txt
- No ledger edits, no code edits, no PC builds performed.
