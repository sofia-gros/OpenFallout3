# S2-CK-F3BLK-CA-6 — VM cargo-check lane — COMPLETE

- Target: PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05
- Named commit: 800cc9dfcfc96cd9c4da1b0563b9c5b428c338e0
  - Verified: `git cat-file -t` = commit; log subject "port S026 sixth block: 25 Setting initializers 0x00ca2f10-0x00ca3810"; HEAD at time of check = the named commit itself, branch port/s2-w05. Archived the NAMED commit.
- Crate: fo3_ui
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-6/
- Tar: ck-f3blk-ca-6.tar (10,147,840 bytes)
  - SHA-256 (PC, certutil) = SHA-256 (VM, sha256sum) = a33627c54ebe799c781d72ee2c7879cd2e135c3a9a92a2290154a1d7f10e6b6b ✔ match
  - scp completed (exit 0) before extraction.
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain dir on PATH)
- cargo check -p fo3_ui (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=<scratch>/target): **CHECK-PASS** — Finished dev profile in 23.67s. Only warnings were 2 pre-existing warnings in dependency fo3_esm (unused import `Read` in records/image_space.rs:32; unused `mut` in records/dial.rs:471). No errors, no warnings in fo3_ui itself.
- Scoped tests `cargo test -p fo3_ui setting_collection` (same flock/target): **17 passed; 0 failed; 0 ignored** (33 filtered out in lib test binary; golden_formulas/golden_real_data binaries ran 0 matching tests). Independently observed totals: 17/17 pass.
- No ledger rows flipped. No pushes / no GitHub writes.
