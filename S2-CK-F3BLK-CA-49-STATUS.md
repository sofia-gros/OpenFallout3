# S2-CK-F3BLK-CA-49 — VM cargo-check lane

- Scope: Read-only independent VM `cargo check` pre-check. No code changes, no ledger edits, no commits.
- Target commit: 376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c (CA-49)
- Parent: 785349e6d6e785075e28117beba43afa3d00a581 (verified on PC: git log -1 shows parent starting 785349e, HEAD = target commit)
- Source (PC): A:\Project\openfo3-s2-w05
- Crate: fo3_ui
- Scratch (VM): ~/workspace/openfallout3/step2-scratch-ck-ca49/
- Stage: COMPLETE — PASS

## Results
- PC archive: git archive --format=tar of 376ae2a to A:\tmp\ck-ca49.tar (10,762,240 bytes)
- PC SHA-256: eaf167a4d7b6fa4414aa09e050d01437633bb5a58fbef1aa836a7b43f8b1c889
- VM SHA-256 (after scp, waited to completion): eaf167a4d7b6fa4414aa09e050d01437633bb5a58fbef1aa836a7b43f8b1c889 — MATCH
- Extraction: tarfile.next() + extractfile() with per-member length checks — extracted_files=377, total_bytes=10429430, no mismatches
- VM check: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=scratch target, rustc/cargo 1.99.1 toolchain bin on PATH
  - Command: cargo check -p fo3_ui
  - Exit: 0 — PASS
  - Log: ~/workspace/openfallout3/step2-scratch-ck-ca49/cargo-check.log
  - Finished `dev` profile in 20.71s (cargo-reported)
- Warnings/errors: No errors. 2 warnings, both in dependency crate fo3_esm (not fo3_ui):
  - warning: unused import: `Read` — crates/fo3_esm/src/records/image_space.rs:32:29 `use std::io::{self, Cursor, Read};`
  - warning: variable does not need to be mutable — crates/fo3_esm/src/records/dial.rs:471:13 `let mut finish_response = ...`
  - `warning: fo3_esm (lib) generated 2 warnings`
  - fo3_ui itself checked clean.
