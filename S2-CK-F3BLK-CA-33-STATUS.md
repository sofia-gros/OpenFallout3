# S2-CK-F3BLK-CA-33 — VM cargo check, F3BLK-CA slice 33

- Lane: S2-CK-F3BLK-CA-33
- Task: VM `cargo check -p fo3_ui` for commit f19f8c3593f4b495b9f6ae87445dc3006a2106af
- PC worktree: A:\Project\openfo3-s2-w05, branch port/s2-w05
- Implementation record: ~/workspace/openfallout3/S2-W3-F3BLK-CA-33-STATUS.md
- Scratch dir: ~/workspace/openfallout3/step2-scratch-ck-ca33/
- Route: PC git archive of named commit → single tar → scp to VM scratch → SHA-256 verify → extract → flock cargo check -p fo3_ui (CARGO_BUILD_JOBS=2, private target dir, rustc 1.99.1)
- Status: DONE — VERDICT: PASS

## Result

- Commit verified on PC first: `git rev-parse HEAD` and `git log -1 --format=%H f19f8c3…` both returned the exact named commit f19f8c3593f4b495b9f6ae87445dc3006a2106af (HEAD == named commit at check time).
- Archive: PC `git archive --format=tar` of the NAMED commit f19f8c3593f4b495b9f6ae87445dc3006a2106af → A:\tmp\ck-ca33-f19f8c3.tar (10,547,200 bytes).
- Transfer: single scp of that one tar to ~/workspace/openfallout3/step2-scratch-ck-ca33/ck-ca33-f19f8c3.tar.
- SHA-256 verified identical both sides: bb4604262af3d83404f10bad82acdb52d7f1a99c4b893b4d049643e4469bb28d (PC Get-FileHash = VM sha256sum); byte size 10,547,200 matches both sides.
- Extraction: Python tarfile next()+extractfile() with per-member length checks — 440 members, 0 length mismatches. Tree sanity: setting_collection.rs contains THIRTY_THIRD_BLOCK (7 hits) — confirms the CA-33 tree, not a stale copy.
- Check command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-ca33/target cargo check -p fo3_ui`, toolchain cargo/rustc 1.99.1 (rustup toolchain dir bin on PATH).
- **VERDICT: PASS** — exit code 0, `Finished dev profile in 19.11s`. fo3_ui checked clean. Only warnings were 2 pre-existing warnings in the fo3_esm dependency (unused import `Read` in image_space.rs, unused `mut` in dial.rs) — unrelated to this slice, same as CA-32.
- Evidence belongs to commit: f19f8c3593f4b495b9f6ae87445dc3006a2106af.
- Lane DONE 2026-12-05 ~11:37 JST. No ledgers or code edited; local only, no pushes.
