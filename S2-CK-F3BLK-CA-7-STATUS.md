# S2-CK-F3BLK-CA-7 — VM cargo-check lane — COMPLETE — CHECK-PASS

- Target: PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05
- Named commit: 792522dfde5c0841d848a44ab70871b4c8b772f8
  - Verified: `git cat-file -t` = commit; log subject "fo3_ui: add seventh block of 25 Setting initializers (0x00ca3870-0x00ca4170)"; HEAD at time of check = the named commit itself, branch port/s2-w05. Archived the NAMED commit.
- Crate: fo3_ui
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca-7/
- Tar: ck-ca-7.tar (10,158,080 bytes)
  - SHA-256 (PC, certutil) = SHA-256 (VM, sha256sum) = 92bbf5d1bf1f067e88f966b9489c28f4e6a0d46b71a33217313ef9e7e8110c8a ✔ match
  - scp completed (exit 0) before extraction.
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain dir on PATH)
- cargo check -p fo3_ui (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=<scratch>/target): **CHECK-PASS** — Finished dev profile in 44.78s. Only warnings were 2 pre-existing warnings in dependency fo3_esm (unused import `Read` in records/image_space.rs:32; unused `mut` in records/dial.rs:471). No errors, no warnings in fo3_ui itself.
- Scoped tests `cargo test -p fo3_ui setting_collection` (same flock/target): **19 passed; 0 failed; 0 ignored** (33 filtered out in lib test binary; golden_formulas/golden_real_data binaries ran 0 matching tests). Matches implementation claim 19/0. Includes the 2 new CA-7 tests: `register_inserts_each_seventh_block_setting_once_and_lookup_finds_it`, `seventh_block_settings_carry_measured_names_and_value_bits` — both ok.
- Full crate `cargo test -p fo3_ui`: **55 passed; 0 failed; 0 ignored total** — lib unittests 52 passed, golden_formulas 1 passed, golden_real_data 2 passed, doc/other binary 0.
- No ledger rows flipped. No pushes / no GitHub writes.

---

## Finisher re-dispatch run — S2-CK-F3BLK-CA-7B — COMPLETE — CHECK-PASS

- Re-dispatched because the brief stated the first CK-CA-7 lane had left this file at "IN PROGRESS / starting PC git archive" with no verdict. Note: at the start of this run the file already contained a COMPLETE / CHECK-PASS record from the earlier lane (scratch step2-scratch-ck-ca-7/). That record was preserved above; this run independently re-verified everything from scratch in its own scratch dir and reached the same verdict.
- Target: PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05
- Named commit: 792522dfde5c0841d848a44ab70871b4c8b772f8
  - Verified on PC: `git cat-file -t` = commit; log subject "fo3_ui: add seventh block of 25 Setting initializers (0x00ca3870-0x00ca4170)". PC HEAD at archive time = a47733aae1398bec6b46794e77ecd8219424609f (CA-8 had advanced HEAD past CA-7, as anticipated) — archived the NAMED commit 792522df regardless of HEAD.
- Crate: fo3_ui
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca-7b/ (logs: check.log, test-scoped.log, test-full.log)
- Tar: ck-ca-7b.tar (10,158,080 bytes), produced by PC `git archive` of the named commit, scp'd as a single file (options inline+quoted), scp exit 0 and completed before extraction.
  - SHA-256 (PC, certutil) = SHA-256 (VM, sha256sum) = 92bbf5d1bf1f067e88f966b9489c28f4e6a0d46b71a33217313ef9e7e8110c8a ✔ match
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain dir bin on PATH). All cargo runs under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=<scratch-7b>/target.
- cargo check -p fo3_ui: **PASS** (exit 0) — Finished dev profile in 25.80s. Only warnings were the 2 known pre-existing fo3_esm warnings (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32; unused `mut` in crates/fo3_esm/src/records/dial.rs:471). No errors; fo3_ui itself warning-free.
- Scoped tests `cargo test -p fo3_ui setting_collection`: **19 passed; 0 failed; 0 ignored** (33 filtered out in lib binary; golden binaries 0 matching). Matches the implementation claim 19/0. Includes both new CA-7 tests, both ok: `register_inserts_each_seventh_block_setting_once_and_lookup_finds_it`, `seventh_block_settings_carry_measured_names_and_value_bits`.
- Full crate `cargo test -p fo3_ui`: **55 passed; 0 failed; 0 ignored total** — lib unittests 52 passed, golden_formulas 1 passed, golden_real_data 2 passed, doc-tests 0. (55 individual "ok" test lines counted in test-full.log.)
  - Discrepancy note: the brief cited BATCH-57 measuring 57/0 total at this same HEAD. This run measured 55/0, identical to the earlier CK-CA-7 lane's 55/0 in this same file — 55 is reproducible at the named commit from two independent archives/checkouts; the 57 figure could not be reproduced here and its counting basis is unknown. Zero failures either way.
- No ledger rows flipped. No pushes / no GitHub writes. VM-side only apart from the PC git archive read.

**VERDICT (finisher run S2-CK-F3BLK-CA-7B): CHECK-PASS**
