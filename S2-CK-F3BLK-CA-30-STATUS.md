# S2-CK-F3BLK-CA-30 status — VM cargo check for F3BLK-CA slice 30

- Lane: S2-CK-F3BLK-CA-30 (VM cargo-check, OpenFallout3 STEP 2)
- Start: 2026-12-05 11:17 JST
- Task: VM `cargo check -p fo3_ui` for F3BLK-CA slice 30 at commit 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc (PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05)
- Implementation record: ~/workspace/openfallout3/S2-W3-F3BLK-CA-30-STATUS.md (commit 9c68a29, stacked on 9bdfd5e CA-29, 25 rows, files: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca30/
- Route: PC git archive named commit 9c68a29 -> single tar -> scp ONE file -> SHA-256 verify -> extract -> flock cargo check
- Toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin
- Stage: DONE
- Verdict: **PASS**

## Evidence

- PC verification: `git rev-parse HEAD` == `git rev-parse 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc` == 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc, branch port/s2-w05, `git status --porcelain` empty (clean).
- Archive: on PC, `git archive --format=tar -o A:\tmp\ck-ca30-9c68a29.tar 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc` (named commit, not HEAD alone). PC SHA-256 CF6C42A0B3CDDA75DACA8158DC8E591300D13E2FBB4682CB8544A83D5D89A3E1, size 10,496,000 bytes.
- Transfer: scp of that ONE tar file to ~/workspace/openfallout3/step2-scratch-ck-ca30/ck-ca30-9c68a29.tar. VM SHA-256 cf6c42a0b3cdda75daca8158dc8e591300d13e2fbb4682cb8544a83d5d89a3e1 — matches PC, size matches.
- Extraction: Python tarfile next()+extractfile() with per-member length checks — 440 members, all length checks passed, no truncation. Key files present: crates/fo3_ui/src/setting_collection.rs (448,486 bytes), crates/fo3_ui/src/lib.rs (6,247 bytes).
- Check command (exact): in extracted src/, `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-ca30/target cargo check -p fo3_ui`
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27), rustc 1.99.1 (58cf8f9c3 2026-10-13).
- Result: **PASS — exit 0**, `Checking fo3_ui v0.1.0`, `Finished dev profile in 18.77s`. No errors. Only warnings were 2 pre-existing warnings in dependency crate fo3_esm (unused import `Read` in records/image_space.rs:32, unused `mut` in records/dial.rs:471) — none in fo3_ui itself.
- Log: ~/workspace/openfallout3/step2-scratch-ck-ca30/cargo-check.log
- Commit the evidence belongs to: **9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc** (F3BLK-CA slice 30).
- No ledgers or code edited. No pushes.
- Lane DONE 2026-12-05 ~11:22 JST.
