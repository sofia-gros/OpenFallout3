# S2-CK-F3BLK-CA-29 — STATUS

- Lane: S2-CK-F3BLK-CA-29 (VM cargo-check pre-check, crate fo3_ui)
- Commit to verify: 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8
- PC worktree: A:\Project\openfo3-s2-w05 (archived via `git archive` of the named commit, NOT live HEAD)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca29/
- Started: 2026-12-05 11:04 JST; check finished 11:07 JST
- Commit verified: 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8
  - PC log subject: `fo3_ui: add twenty-ninth block of setting initializers (725 total)`

## Stage log
- 11:04 JST — status file created; starting PC git archive of named commit.
- 11:05 JST — PC archive done; PC log subject: `fo3_ui: add twenty-ninth block of setting initializers (725 total)`
- 11:06 JST — scp transfer complete, SHA-256 verified MATCH; extraction complete (440 members / 377 files, extracted 377).
- 11:07 JST — cargo check finished: PASS (see Check section). Nothing running.

## Archive / transfer / extraction
- Archive: A:\tmp\ck-ca29.tar, 10,485,760 bytes
- Archive SHA-256 (PC): 727F4CBA14BB435DDB5FAD53A2FABDADF97DB18DBD6C10F572412B1CF27B1C34
- Archive SHA-256 (VM): 727f4cba14bb435ddb5fad53a2fabdadf97db18dbd6c10f572412b1cf27b1c34 — MATCH
- Transfer: scp of the single tar, completed fully before extraction.
- Extraction: Python tarfile `next()` + `extractfile()` per member with length checks (proven route).
- Archive members: 440 total; member files: 377
- Extracted files on disk: 377 — MATCH (expected 377)

## Check
- Toolchain: cargo 1.99.1 / rustc 1.99.1 (rustup toolchain bin dir on PATH)
- Exact check command:
  ```
  flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-ca29/target cargo check -p fo3_ui
  ```
  (run from the extracted tree in scratch, with the rustup 1.99.1 toolchain bin dir on PATH; log: step2-scratch-ck-ca29/check.log)
- Result: **PASS** — exit code 0, `Finished dev profile in 17.53s`
- Errors: 0
- Warnings: 2, both pre-existing in dependency fo3_esm, exactly as expected:
  1. unused import `Read` — crates/fo3_esm/src/records/image_space.rs:32
  2. unused `mut` — crates/fo3_esm/src/records/dial.rs:471

## Notes
- No code or ledgers edited; nothing flipped. Local only, no pushes / no GitHub writes.
- Owner pre-authorization applies (git/build/test on project worktrees, 2026-11-26 / 2026-12-04).
