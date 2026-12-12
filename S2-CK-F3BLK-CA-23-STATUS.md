# S2-CK-F3BLK-CA-23 — VM cargo check (CA-23, fo3_ui)

- Lane: S2-CK-F3BLK-CA-23 (VM, cargo check/test pre-check)
- Commit under test: `139738da748f44c8f528fa4c55dc4cb30c8428f8`
- PC worktree source: `A:\Project\openfo3-s2-w05`
- Scratch: `~/workspace/openfallout3/step2-scratch-ck-ca-23/`
- Expected: cargo check PASS; cargo test -p fo3_ui = 87 passed / 0 failed (baseline 85/0 at parent 404112e, +2 CA-23). 85 would be flagged as stale-binary signature.

## Stages
- [x] STARTED 2026-12-05 09:51 JST — status file created early (Improvement #22)
- [x] PC git archive of named commit -> single tar — PC `git rev-parse` confirmed `139738da748f44c8f528fa4c55dc4cb30c8428f8`; tar `A:\tmp\ck-ca-23-139738da.tar`, size 10403840, SHA-256 (PC) B8EF3659C74CD26131D9583185DB5CBC2A856CEEBACF05E42623E5E98511D114
- [x] scp single tar file to VM scratch; SHA-256 + size verified; transfer completion waited — scp exited 0 before verification; VM size 10403840, SHA-256 b8ef3659c74cd26131d9583185db5cbc2a856ceebacf05e42623e5e98511d114 — MATCH
- [x] Safe extract (Python tarfile.next()+extractfile(), per-member length checks) — 377 files, 10070006 bytes, all per-member lengths verified
- [x] cargo check -p fo3_ui (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR) — **CHECK-PASS**, exit 0, cargo/rustc 1.99.1; only pre-existing fo3_esm warnings (2)
- [x] cargo test -p fo3_ui (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR) — exit 0
- [x] RESULT recorded

## Result
- **CHECK-PASS**
- **Tests: 87 passed / 0 failed** total across suites — unit 84/0, golden_formulas 1/0, golden_real_data 2/0, doc-tests 0/0. Matches expected 87/0 (baseline 85/0 at parent 404112e, +2 CA-23). NOT the 85 stale-binary signature.
- Commit verified: PC `git rev-parse` = `139738da748f44c8f528fa4c55dc4cb30c8428f8`; tar SHA-256 + size matched PC↔VM (10403840 bytes, b8ef3659c74cd26131d9583185db5cbc2a856ceebacf05e42623e5e98511d114).
- Logs: `step2-scratch-ck-ca-23/check.log`, `step2-scratch-ck-ca-23/test.log`
- No ledger edits, no code edits, no PC builds performed by this lane.
