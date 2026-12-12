# S2-CK-F3BLK-CA-9 — VM cargo-check lane — COMPLETE — CHECK-PASS

- Target: PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05
- Named commit: eac3d599a3fe6dbec252a0f074c951748f942782
  - Verified: `git cat-file -t` = commit; log subject "port S026 setting initializers CA-9: ninth block of 25 (0x00ca4b30-0x00ca5430)"; HEAD at time of check = the named commit itself, branch port/s2-w05. Archived the NAMED commit.
- Crate: fo3_ui
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca-9/ (logs: check.log, test-full.log)
- Tar: ck-ca-9.tar (10,188,800 bytes)
  - SHA-256 (PC, certutil) = SHA-256 (VM, sha256sum) = 16cce84611215e33511b0afea6e4f40cc71677a4cb8855ce7e74a874b82b3cb5 ✔ match
  - scp completed (exit 0) before extraction.
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain dir on PATH)
- cargo check -p fo3_ui (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=<scratch>/target): **PASS** (exit 0) — Finished dev profile in 26.01s. Only warnings were 2 pre-existing warnings in dependency fo3_esm (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32; unused `mut` in crates/fo3_esm/src/records/dial.rs:471). No errors, no warnings in fo3_ui itself, and no warnings in the new CA-9 module/code (ninth block in crates/fo3_ui/src/setting_collection.rs, 0x00ca4b30–0x00ca5430).
- Full crate `cargo test -p fo3_ui` (same flock/target): **59 passed; 0 failed; 0 ignored total** — lib unittests 56 passed, golden_formulas 1 passed, golden_real_data 2 passed, doc-tests 0. Exit 0. Matches expected baseline exactly (a47733a's 57 + CA-9's 2 new tests = 59/0).
  - The 2 new CA-9 tests both ok: `ninth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_ninth_block_setting_once_and_lookup_finds_it`.
- No ledger rows flipped. No code edited. No pushes / no GitHub writes. VM-side only apart from the PC git archive read.

**VERDICT: CHECK-PASS — 59 passed / 0 failed**
