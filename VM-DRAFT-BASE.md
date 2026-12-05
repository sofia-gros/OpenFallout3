# VM-DRAFT-BASE

This is a **VM-local draft base repository** for OpenFallout3 STEP2 work.

- Its tree equals the byte-verified snapshot of commit
  `8cd9ea5c669f2a2a6a2e47fa0d570b39cbdb8a7f` (the INI2 snapshot,
  branch `port/s2-w120` on the PC tree), taken as
  `git -c core.autocrlf=false archive --format=tar`.
- Source archive SHA-256:
  `4b4d9a37af62242ff22b6f290af5c9c4c5cf9cf88d10faf2977f7ee0b8f5ea95`
  (17,868,800 bytes; 481 files, verified by CK-INI2 — including
  `crates/fo3_ui/src/setting_collection.rs` SHA-256
  `15b37b8f4766a007acb382c51d31f0c96541466c3bc25902ed000c245e638477`,
  byte-identical to the committed blob).
- This file (`VM-DRAFT-BASE.md`) is the only addition on top of that
  snapshot tree in the root commit.
- Draft implementation lanes branch / clone from this base and work
  VM-locally. No PC builds or tests are used for drafts while the
  PC-build ban (owner gaming) is in effect.
- Sync back to the PC is **file-level**, performed during PC windows:
  changed files are copied to the PC tree individually and verified
  there — this repository is never pushed to the PC as a whole.
