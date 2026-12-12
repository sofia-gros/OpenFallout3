# S2-CK-GEN-THUNK-3 — VM cargo-check lane

- Scope: Read-only independent VM `cargo check` pre-check — no code changes, no ledger edits, no commits anywhere.
- Target commit: 3a4fbac1e886aae6f82654789a7625878e0253e9 (GEN-THUNK-3, parent 8476fe4)
- PC source: A:\Project\openfo3-s2-w30 (fo3_ui crate)
- Generation lane PC test: 51/0 (already run)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-3/
- Stage: DONE — PASS (cargo check exit 0)
- Check log: ~/workspace/openfallout3/step2-scratch-ck-gen-thunk-3/cargo-check.log
- Warnings: 2 warnings in dependency fo3_esm only (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32, unused mut in crates/fo3_esm/src/records/dial.rs:471); fo3_ui itself checked clean, no errors
- PC SHA-256: 616E003B6730D1250114B2649CD60D2130762F5F3FCA189ED94116360F19BA76
- VM SHA-256: 616e003b6730d1250114b2649cd60d2130762f5f3fca189ed94116360f19ba76 (MATCH)
- Tar size: 10321920 bytes
- Extracted: 441 members (378 files) via tarfile.next()+extractfile() with per-member length checks, all passed
- PASS criterion: cargo check exit 0 for fo3_ui at exactly commit 3a4fbac
