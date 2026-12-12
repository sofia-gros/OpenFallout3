# S2-CK-F3BLK-CA-8 — VM cargo-check lane — COMPLETE — CHECK-PASS

- Target: PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05
- Named commit: a47733aae1398bec6b46794e77ecd8219424609f
  - Verified: `git cat-file -t` = commit; log subject "port S026 setting initializers CA-8: eighth block of 25 (0x00ca41d0-0x00ca4ad0)"; HEAD at time of check = the named commit itself, branch port/s2-w05. Archived the NAMED commit.
- Crate: fo3_ui
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca-8/ (logs: check.log, test-scoped.log, test-full.log)
- Tar: ck-ca-8.tar (10,178,560 bytes)
  - SHA-256 (PC, certutil) = SHA-256 (VM, sha256sum) = fd4970cefed4f7f951268f8d53ff80718d25c21c5fa618104a1251f38933f829 ✔ match
  - scp completed (exit 0) before extraction.
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain dir on PATH)
- cargo check -p fo3_ui (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=<scratch>/target): **PASS** (exit 0) — Finished dev profile in 25.54s. Only warnings were 2 pre-existing warnings in dependency fo3_esm (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32; unused `mut` in crates/fo3_esm/src/records/dial.rs:471). No errors, no warnings in fo3_ui itself.
- Scoped tests `cargo test -p fo3_ui setting_collection` (same flock/target): **21 passed; 0 failed; 0 ignored** (33 filtered out in lib test binary; golden_formulas/golden_real_data binaries ran 0 matching tests). Matches implementation claim 21/0. Includes the 2 new CA-8 tests: `register_inserts_each_eighth_block_setting_once_and_lookup_finds_it`, `eighth_block_settings_carry_measured_names_and_value_bits` — both ok.
- Full crate `cargo test -p fo3_ui`: **57 passed; 0 failed; 0 ignored total** — lib unittests 54 passed, golden_formulas 1 passed, golden_real_data 2 passed, doc-tests 0. Matches expectation (~57/0 total, lib 54).
- No ledger rows flipped. No pushes / no GitHub writes. VM-side only apart from the PC git archive read.

**VERDICT: CHECK-PASS**
