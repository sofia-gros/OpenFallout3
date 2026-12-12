# S2-CK-F3BLK-CA-32 status — VM cargo check -p fo3_ui, F3BLK-CA slice 32

- Lane: S2-CK-F3BLK-CA-32 (VM cargo-check, OpenFallout3 STEP 2)
- Start: 2026-12-05 11:30 JST
- Target commit: 2856bb1a436a33abb823d963950b5c5896a5e3c8 (PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05)
- Implementation record: ~/workspace/openfallout3/S2-W3-F3BLK-CA-32-STATUS.md
- Route: PC git archive of named commit → single tar → scp to ~/workspace/openfallout3/step2-scratch-ck-ca32/ → SHA-256 verify → extract → flock cargo check -p fo3_ui (CARGO_BUILD_JOBS=2, private target dir, rustc 1.99.1)
- Status: DONE — VERDICT: PASS

## Result

- Commit verified on PC first: `git rev-parse 2856bb1a436a33abb823d963950b5c5896a5e3c8` → exact match; branch port/s2-w05.
- Archive: PC `git archive --format=tar` of the NAMED commit 2856bb1a436a33abb823d963950b5c5896a5e3c8 → A:\tmp\ck-ca32-2856bb1.tar.
- Transfer: single scp of that one tar to ~/workspace/openfallout3/step2-scratch-ck-ca32/ck-ca32-2856bb1.tar.
- SHA-256 verified identical both sides: aaf20d20e2de3e75d00d1968f03728bd00a1dbf5bfad668ccd74972c719725b8 (PC certutil = VM sha256sum).
- Extraction: Python tarfile next()+extractfile() with per-member length checks — 440 members, 0 length mismatches. Tree sanity: setting_collection.rs contains THIRTY_SECOND_BLOCK (7 hits) — confirms the CA-32 tree, not a stale copy.
- Check command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-ca32/target cargo check -p fo3_ui`, toolchain cargo/rustc 1.99.1 (rustup toolchain dir bin on PATH).
- **VERDICT: PASS** — exit code 0, `Finished dev profile in 17.70s`. fo3_ui checked clean. Only warnings were 2 pre-existing warnings in the fo3_esm dependency (unused import `Read` in image_space.rs, unused `mut` in dial.rs) — unrelated to this slice.
- Evidence belongs to commit: 2856bb1a436a33abb823d963950b5c5896a5e3c8.
- No ledgers or code edited. No pushes.
- Lane DONE 2026-12-05 ~11:36 JST.
