# S2-CK-GEN-THUNK-6 — VM cargo check

- Scope: Read-only independent VM `cargo check` pre-check — no code changes, no ledger edits, no commits anywhere.
- Target commit: 01cb09954a5d9b400ee3db06e10846949ae7cd8a (GEN-THUNK slice 6 tail: +22 generated G-A rows in crates/fo3_ui/src/setting_collection.rs; G-A family complete at 522)
- PC source: A:\Project\openfo3-s2-w30 (PC HEAD verified = target commit before archiving)
- Generation lane PC test: 65/0 (already run)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-6/
- Stage: DONE — PASS (cargo check exit 0)
- Check log: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-6/cargo-check.log
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_ui (rustup toolchain 1.99.1 bin on PATH)
- Warnings: 2 warnings in dependency fo3_esm only (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32, unused mut in crates/fo3_esm/src/records/dial.rs:471) — same pre-existing warnings as CK-GEN-THUNK-5; fo3_ui itself checked clean, no errors
- PC SHA-256: 01606bddc2e366bf68c141fcc2f53918a1ce08db475d35c426fc36f2fdaf0aea
- VM SHA-256: 01606bddc2e366bf68c141fcc2f53918a1ce08db475d35c426fc36f2fdaf0aea (MATCH)
- Tar size: 10403840 bytes
- Extracted: 441 members (378 files) via tarfile.next()+extractfile() with per-member length checks, all passed
- PASS criterion: cargo check exit 0 for fo3_ui at exactly commit 01cb09954a5d9b400ee3db06e10846949ae7cd8a
- Result: PASS
