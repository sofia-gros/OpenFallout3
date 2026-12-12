# S2-CK-F3BLK-CA-15 — VM cargo-check pre-check (F3BLK-CA-15 slice)

- Lane: S2-CK-F3BLK-CA-15
- Commit archived (named, not HEAD): 302cfb84e3370a5972de31bc84341bac273ddb55
  - `302cfb8 fo3_ui: port fifteenth 25-row Setting initializer block (ledger-S026, 0x00ca8520-0x00ca8e20)`
- Source PC tree: A:\Project\openfo3-s2-w05 (git archive via ssh-pc.sh, windowless)
- Tar: A:\tmp\s2ck-ca15.tar → ~/workspace/openfallout3/step2-scratch-ck-ca-15/s2ck-ca15.tar (10,280,960 bytes)
- SHA-256 PC: c93029db0460f019a0eeec6ebe47b6034962ce359eabd9e4626c33c9080ed641
- SHA-256 VM: c93029db0460f019a0eeec6ebe47b6034962ce359eabd9e4626c33c9080ed641
- SHA match: YES (verified before extracting)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca-15/ (src/, target/ private, check.log, test.log, run.sh)
- Toolchain: rustc/cargo 1.99.1, CARGO_BUILD_JOBS=2, under `flock -w 1800 ~/workspace/.cargo-build.lock`

## Results

- `cargo check -p fo3_ui`: PASS (exit 0). Only pre-existing warnings in fo3_esm (2 warnings: unused import `Read` in image_space.rs, unused `mut` in dial.rs) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **71 passed / 0 failed** — matches expected exactly.
  - lib unittests: 68 passed / 0 failed
  - tests/golden_formulas.rs: 1 passed / 0 failed
  - tests/golden_real_data.rs: 2 passed / 0 failed
  - doc-tests: 0 passed / 0 failed
  - Test exit: 0

## Verdict

PASS — fo3_ui @ 302cfb8 checks clean and full test suite is 71/0 on VM.

No code edits, no ledger flips, no PC builds/tests were performed.
