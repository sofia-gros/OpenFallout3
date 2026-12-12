# S2-CK-F3BLK-CA-25 — VM cargo-check pre-check CA-25

- Commit verified: 57ce305c1bd447ae5d260134d4de58bd757fffbb
- PC worktree source: A:\Project\openfo3-s2-w05
- Crate: fo3_ui
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca25/
- Status: COMPLETE — PASS

## Archive
- PC tar: A:\tmp\ck-ca25.tar (created via `git archive` of the NAMED commit 57ce305c1bd447ae5d260134d4de58bd757fffbb, not live HEAD; `git rev-parse` on PC confirmed the commit)
- PC SHA-256: A990730740A0B2315B9A34FA0D9265216B60DEBA88BD506860B4BFEAD143D43B
- VM SHA-256: a990730740a0b2315b9a34fa0d9265216b60deba88bd506860b4bfead143d43b — MATCH
- Size: 10424320 bytes (both sides)

## Extraction
- Method: Python tarfile next()+extractfile() per member with length checks (proven route, not GNU tar / extract())
- Archive members: 440 (377 files + 63 dirs)
- Extracted files on disk: 377 — matches archive file count

## Check
- Exact command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-ca25/target PATH="/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH" cargo check -p fo3_ui` (run in extracted src dir, log at ~/workspace/openfallout3/step2-scratch-ck-ca25/check.log)
- Toolchain: cargo 1.99.1 / rustc 1.99.1 (58cf8f9c3 2026-10-13), toolchain dir ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin
- Result: **PASS** — exit 0, Finished dev profile in 17.72s
- Errors: 0
- Warnings: 2 total, both in dependency crate fo3_esm (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32; unused `mut` in crates/fo3_esm/src/records/dial.rs:471). fo3_ui itself: 0 warnings, 0 errors.
- No code or ledgers edited; nothing flipped.
