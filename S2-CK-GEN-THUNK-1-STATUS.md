# S2-CK-GEN-THUNK-1 — VM cargo-check lane (read-only)

- Scope: Independent VM `cargo check -p fo3_ui` of exactly one commit. No code changes, no ledger edits, no commits anywhere.
- Target commit: 5feb52940763f3306ed803d45d8d5f05cff22cea
- Lane: GEN-THUNK-1, parent e9cf7ad, crate fo3_ui
- Source worktree (PC): A:\Project\openfo3-s2-w30 (PC HEAD verified = 5feb529, parent e9cf7ad)
- Note: w30 lineage — fo3_ui test baseline 36/0, lane recorded 41/0 after its change; this lane only checks cargo check.
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-1/
- Toolchain: cargo 1.99.1 / rustc 1.99.1 from rustup toolchain dir, bin on PATH
- Check command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch target> cargo check -p fo3_ui

## Result: PASS

- Transfer: git archive tar A:\tmp\ck-gen-thunk-1.tar (10,240,000 bytes), scp single file, completed before extraction.
- SHA-256 verification: MATCH
  - PC: D2672D2F35D65E0C4630E54F3C3B968DE596C618D86A24CA72694C146A6DA6FF
  - VM: d2672d2f35d65e0c4630e54f3c3b968de596c618d86a24ca72694c146a6da6ff
- Extraction: tarfile.next() + extractfile() with per-member length checks — files=378, dirs=63, bad=0
- cargo check exit status: 0
- Log: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-1/cargo-check.log
- Finished line: `Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.66s`
- Errors: none
- Warnings (2, both in dependency fo3_esm, none in fo3_ui itself):
  - `warning: unused import: `Read`` — crates/fo3_esm/src/records/image_space.rs:32:29 `use std::io::{self, Cursor, Read};`
  - `warning: variable does not need to be mutable` — crates/fo3_esm/src/records/dial.rs:471:13 `let mut finish_response = ...`
  - `warning: `fo3_esm` (lib) generated 2 warnings`
- Stage: DONE 2026-12-05 — PASS = cargo check exit 0 for fo3_ui at exactly commit 5feb529 confirmed.
