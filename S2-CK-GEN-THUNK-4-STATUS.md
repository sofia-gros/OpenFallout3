# S2-CK-GEN-THUNK-4 — VM cargo-check lane

- Scope: Read-only independent VM `cargo check` pre-check — no code changes, no ledger edits, no commits anywhere.
- Target commit: f46313e62b4d6271d7d1d4eaeb3e816dcca68361 (GEN-THUNK-4, parent 3a4fbac1e886aae6f82654789a7625878e0253e9)
- PC source: A:\Project\openfo3-s2-w30 (fo3_ui crate)
- Generation lane PC test: 56/0 (already run)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-4/
- Stage: DONE — PASS (cargo check exit 0)
- Check log: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-4/cargo-check.log
- Warnings: 2 warnings in dependency fo3_esm only (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32, unused mut in crates/fo3_esm/src/records/dial.rs:471); fo3_ui itself checked clean, no errors
- PC SHA-256: 4023F916FEB2720C43761492B6BF6BF0DF44FBCE166BBD43925D07FC90342C6B
- VM SHA-256: 4023f916feb2720c43761492b6bf6bf0df44fbce166bbd43925d07fc90342c6b (MATCH)
- Tar size: 10352640 bytes
- Extracted: 441 members (378 files) via tarfile.next()+extractfile() with per-member length checks, all passed
- PASS criterion: cargo check exit 0 for fo3_ui at exactly commit f46313e62b4d6271d7d1d4eaeb3e816dcca68361
