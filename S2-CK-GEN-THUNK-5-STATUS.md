# S2-CK-GEN-THUNK-5 — VM cargo check

- Scope: Read-only independent VM `cargo check` pre-check — no code changes, no ledger edits, no commits anywhere.
- Target commit: 0ceb322ea4d43f617cd21bf4de15f7d4395e386f (GEN-THUNK slice 5: +100 generated G-A rows in crates/fo3_ui/src/setting_collection.rs)
- PC source: A:\Project\openfo3-s2-w30 (PC HEAD verified = target commit before archiving)
- Generation lane PC test: 61/0 (already run)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-5/
- Stage: DONE — PASS (cargo check exit 0)
- Check log: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-5/cargo-check.log
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_ui (rustup toolchain 1.99.1 bin on PATH)
- Warnings: 2 warnings in dependency fo3_esm only (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32, unused mut in crates/fo3_esm/src/records/dial.rs:471); fo3_ui itself checked clean, no errors
- PC SHA-256: 8bbf986069e81bb56b83e462ef243288c9feb329ab69b0080894f0954e11eaab
- VM SHA-256: 8bbf986069e81bb56b83e462ef243288c9feb329ab69b0080894f0954e11eaab (MATCH)
- Tar size: 10393600 bytes
- Extracted: 441 members (378 files) via tarfile.next()+extractfile() with per-member length checks, all passed
- PASS criterion: cargo check exit 0 for fo3_ui at exactly commit 0ceb322ea4d43f617cd21bf4de15f7d4395e386f
- Result: PASS
