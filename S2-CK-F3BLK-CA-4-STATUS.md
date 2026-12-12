# S2-CK-F3BLK-CA-4 status — VM cargo check for F3BLK-CA-4

Lane: S2-CK-F3BLK-CA-4 (VM-side only, independent confirmation)
Target commit: 113e7781e59804b844baa33f5259bce1fc198db2 on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05)
Crate: fo3_ui
State: DONE — CHECK-PASS 2026-12-05
No ledger flips, no PC builds/tests, local only, no pushes.

## Commit verification
- PC HEAD = 113e7781e59804b844baa33f5259bce1fc198db2 (exactly the named commit at check time), branch port/s2-w05, git status clean, cat-file type = commit.
- Log top: 113e778 fo3_ui: implement fourth block of 25 Setting initializers (0x00ca1c50-0x00ca2550); parent b4992d7 (third block), 483afe1 (second block), b039100 (first block).

## Transfer
- git archive --format=tar of the named commit on PC -> A:\tmp\ck-f3blk-ca-4.tar
- PC SHA256: F504C4CE07816FBBE66CF5E93C10737EE0DAEBDB59EF3D393643563C33DB4005, size 10117120 bytes
- scp single file (options inline+quoted) to ~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-4/ck-f3blk-ca-4.tar; transfer completed before extraction.
- VM SHA256: f504c4ce07816fbbe66cf5e93c10737ee0daebdb59ef3d393643563c33db4005 — MATCHES PC.

## cargo check (VM, flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch)
- Toolchain: cargo 1.99.1 / rustc 1.99.1 (rustup toolchain dir on PATH)
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_ui
- Result: PASS — Finished dev profile in 18.95s, exit 0. Only warnings are 2 pre-existing fo3_esm warnings (unused import Read in image_space.rs:32, unused mut in dial.rs:471); no warnings/errors in fo3_ui itself.

## Scoped tests
- Command: same flock/target, cargo test -p fo3_ui setting_collection
- Result: 13 passed; 0 failed; 0 ignored; 33 filtered out in lib unittests. Golden test binaries: 0 run (filtered out). Matches implementation lane's reported 13 passed, verified independently.
- Test names include register_inserts_each_fourth_block_setting_once_and_lookup_finds_it and fourth_block_settings_carry_measured_names_and_value_bits.

## Verdict
CHECK-PASS for commit 113e7781e59804b844baa33f5259bce1fc198db2, crate fo3_ui. No ledger row flipped.
