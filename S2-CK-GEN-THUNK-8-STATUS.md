# S2-CK-GEN-THUNK-8 — VM cargo check lane

- Target commit: e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d
- PC worktree: A:\Project\openfo3-s2-w30
- Slice: GEN-THUNK slice 8 (final 39 G-B registrations + G-B′ message-handler row, crates/fo3_ui/src/setting_collection.rs)
- Check: cargo check -p fo3_ui (VM, flock + CARGO_BUILD_JOBS=2)
- Status: **PASS** — cargo check -p fo3_ui exit code 0 (finished 2026-12-05 ~14:29 JST)

## Evidence
- Archive: git archive of e738c2f5a8adc4576a5c7bf5e0e0f99ea2a36b0d from A:\Project\openfo3-s2-w30
- Tar SHA-256 (PC certutil == VM sha256sum): eda3eec19a0eb22835d56379f40a6d9c8880346bc65989a6e1bcaad56df5a235
- Extraction: tarfile member iteration with per-member length checks — 378 files, 0 bad members
- Identity cross-proof: LF-normalized blob SHA-1 of extracted crates/fo3_ui/src/setting_collection.rs = 831901851b1c2afaa4747671590412843bd0cea9, matches PC `git rev-parse <commit>:crates/fo3_ui/src/setting_collection.rs`
- Check command: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, rustc/cargo 1.99.1 from rustup toolchain dir
- Result: exit 0, `Finished dev profile in 21.44s`; fo3_ui itself clean (no errors, no warnings)
- Warnings (dependency crate fo3_esm only, pre-existing, unrelated to this slice):
  - `warning: unused import: Read` — crates/fo3_esm/src/records/image_space.rs:32:29
  - `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471:13
- Full log: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-8/cargo-check.log
- No test suite run (check only, per brief); no code changes, no commits, no pushes.
