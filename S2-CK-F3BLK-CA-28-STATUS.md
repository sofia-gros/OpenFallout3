# S2-CK-F3BLK-CA-28 — STATUS

- Lane: S2-CK-F3BLK-CA-28 (VM cargo-check pre-check, crate fo3_ui)
- Commit verified: 2696c7b940561deee831155536fe7b7413c43788
  - PC log subject: `fo3_ui: add twenty-eighth block of setting initializers (700 total)`
- PC worktree: A:\Project\openfo3-s2-w05 (archived via `git archive` of the named commit, NOT live HEAD)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca28/
- Started: 2026-12-05 10:51 JST; check finished 10:55 JST

## Archive / transfer / extraction
- Archive: A:\tmp\ck-ca28.tar, 10,475,520 bytes
- Archive SHA-256 (PC): D77675D6B1282D08022848EFE357A0A3C89F7EADE4DFE98F4FFDD7D8C3AFC728
- Archive SHA-256 (VM): d77675d6b1282d08022848efe357a0a3c89f7eade4dfe98f4ffdd7d8c3afc728 — MATCH
- Transfer: scp of the single tar, completed fully before extraction.
- Extraction: Python tarfile `next()` + `extractfile()` per member with length checks (proven route).
- Archive members: 440 total; member files: 377
- Extracted files on disk: 377 — MATCH (expected 377)

## Check
- Toolchain: cargo 1.99.1 / rustc 1.99.1 (rustup toolchain bin dir on PATH)
- Exact check command:
  ```
  flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-ca28/target cargo check -p fo3_ui
  ```
  (run from the extracted tree in scratch; log: step2-scratch-ck-ca28/check.log)
- Result: **PASS** — exit code 0, `Finished dev profile in 17.91s`
- Errors: 0
- Warnings: 2, both pre-existing in dependency fo3_esm, exactly as expected:
  1. unused import `Read` — crates/fo3_esm/src/records/image_space.rs:32
  2. unused `mut` — crates/fo3_esm/src/records/dial.rs:471

## Notes
- No code or ledgers edited; nothing flipped. Local only, no pushes / no GitHub writes.
