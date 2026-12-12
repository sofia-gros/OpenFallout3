# S2-CK-F3BLK-CA-14 — VM cargo-check pre-check (F3BLK-CA-14 slice)

- Lane: S2-CK-F3BLK-CA-14
- Commit archived (named, not HEAD): 2d8a9aad9b3c185537a2fefc5ff53f0744a49e43
  - `2d8a9aa fo3_ui: add fourteenth block of 25 Setting initializers (f3blk_00ca0000, 0x00ca7bc0-0x00ca84c0)`
- Source PC tree: A:\Project\openfo3-s2-w05 (git archive via ssh-pc.sh, windowless)
- Tar: A:\tmp\s2ck-ca14.tar → ~/workspace/openfallout3/step2-scratch-ck-ca-14/s2ck-ca14.tar (9.8M)
- SHA-256 PC: 5a3f88869de2fac049841b2e8c9666930bb3c93663e214bb08009c5b1e92a6ff
- SHA-256 VM: 5a3f88869de2fac049841b2e8c9666930bb3c93663e214bb08009c5b1e92a6ff
- SHA match: YES (verified before extracting)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca-14/ (src/, target/ private, check.log, test.log, run.sh)
- Toolchain: rustc/cargo 1.99.1, CARGO_BUILD_JOBS=2, under `flock -w 1800 ~/workspace/.cargo-build.lock`

## Results

- `cargo check -p fo3_ui`: PASS (exit 0). Only pre-existing warnings in fo3_esm (2 warnings: unused import `Read` in image_space.rs, unused `mut` in dial.rs) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **69 passed / 0 failed** — matches expected exactly.
  - lib unittests: 66 passed / 0 failed
  - tests/golden_formulas.rs: 1 passed / 0 failed
  - tests/golden_real_data.rs: 2 passed / 0 failed
  - doc-tests: 0 passed / 0 failed
  - Test exit: 0

## Verdict

PASS — fo3_ui @ 2d8a9aa checks clean and full test suite is 69/0 on VM.

No code edits, no ledger flips, no PC builds/tests were performed.
