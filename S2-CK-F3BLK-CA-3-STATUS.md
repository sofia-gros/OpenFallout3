# S2-CK-F3BLK-CA-3 status — VM cargo check for F3BLK-CA-3

Lane: S2-CK-F3BLK-CA-3B (VM-side only, independent confirmation, re-dispatch)
Target commit: b4992d7c707afe3a2df775b4d06988ee29d3dc3a on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05)
Crate: fo3_ui
State: DONE — CHECK-PASS 2026-12-05
No ledger flips, no PC builds/tests, local only, no pushes.

## Commit verification
- PC HEAD = b4992d7c707afe3a2df775b4d06988ee29d3dc3a (exactly the named commit at check time), branch port/s2-w05, git status clean, cat-file type = commit.
- Log top: b4992d7 fo3_ui: add third block of 25 setting initializers (0x00ca12f0-0x00ca1bf0); parent 483afe1 (second block), b039100 (first block).

## Transfer
- git archive --format=tar of the named commit on PC -> A:\tmp\ck-f3blk-ca-3b.tar
- PC SHA256: 7BE9872AD45884E93EF8E9C3C762875457B685A221FBFA1840155FF3FE0D3F05, size 10106880 bytes
- scp single file (options inline+quoted) to ~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-3b/ck-f3blk-ca-3b.tar; transfer completed before extraction.
- VM SHA256: 7be9872ad45884e93ef8e9c3c762875457b685a221fbfa1840155ff3fe0d3f05 — MATCHES PC.

## cargo check (VM, flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch)
- Toolchain: cargo 1.99.1 / rustc 1.99.1 (rustup toolchain dir on PATH)
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_ui
- Result: PASS — Finished dev profile in 17.28s. Only warnings are 2 pre-existing fo3_esm warnings (unused import Read in image_space.rs:32, unused mut in dial.rs:471); no warnings/errors in fo3_ui itself.

## Scoped tests
- Command: same flock/target, cargo test -p fo3_ui setting_collection
- Result: 11 passed; 0 failed; 0 ignored; 33 filtered out in lib unittests. Golden test binaries: 0 run (filtered out). Matches implementation lane's reported 11 passed, verified independently.
- Test names include register_inserts_each_third_block_setting_once_and_lookup_finds_it and third_block_settings_carry_measured_names_and_value_bits.

## Verdict
CHECK-PASS for commit b4992d7c707afe3a2df775b4d06988ee29d3dc3a, crate fo3_ui. No ledger row flipped.
