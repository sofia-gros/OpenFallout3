# S2-CK-F3BLK-CA-46 — VM cargo-check lane

- Scope: Independent VM `cargo check -p fo3_ui` pre-check, read-only. No code changes, no ledger edits, no commits.
- Target commit: 70a71c5bb0f4ec9c18923c735abe979388a857cc
- Parent: 382927e
- Source worktree (PC): A:\Project\openfo3-s2-w05 (fo3_ui crate)
- Implementation lane PC test suite: 133/0 (already run, not re-verified here except cargo check)
- PASS criterion: cargo check exit 0 for fo3_ui at exactly commit 70a71c5
- Stage: DONE — PASS. cargo check exit 0 for fo3_ui at exactly commit 70a71c5
- Hash: PC SHA-256 41F90C1CD90987E0F11F5FB1860A722204C58FBAF719EE3A63B7EDDF6BAAE5C2 == VM 41f90c1cd90987e0f11f5fb1860a722204c58fbaf719ee3a63b7eddf6baae5c2, size 10721280 bytes — verified
- Extracted: files=377 dirs=63 bytes=10390467 via tarfile.next()+extractfile() with per-member length checks
- Check: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=scratch target, cargo/rustc 1.99.1 toolchain bin on PATH, `cargo check -p fo3_ui` — Finished dev profile in 21.21s, exit 0
- Warnings: 2 warnings in dependency fo3_esm only (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32, unused mut in crates/fo3_esm/src/records/dial.rs:471); no warnings/errors in fo3_ui itself
- Log: ~/workspace/openfallout3/step2-scratch-ck-ca46/cargo-check.log
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca46/
- Tar (PC): A:\tmp\ck-ca46.tar
