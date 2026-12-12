# S2-CK-F3BLK-CA-31 status — VM cargo check for F3BLK-CA slice 31

- Lane: S2-CK-F3BLK-CA-31 (VM cargo-check, OpenFallout3 STEP 2)
- Start: 2026-12-05 11:24 JST
- Task: VM `cargo check -p fo3_ui` for F3BLK-CA slice 31 at commit 1a4d51c2decd9508074b68bdf7390e84d8107b60 (PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05)
- Implementation record: ~/workspace/openfallout3/S2-W3-F3BLK-CA-31-STATUS.md (commit 1a4d51c, 25 rows, THIRTY_FIRST_BLOCK_SETTINGS, counts 750→775)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca31/
- Route: PC git archive named commit 1a4d51c -> single tar -> scp ONE file -> SHA-256 verify -> extract -> flock cargo check
- Toolchain: cargo/rustc 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin
- Stage: DONE
- Verdict: **PASS**

## Evidence

- PC verification: `git rev-parse HEAD` == `git rev-parse 1a4d51c2decd9508074b68bdf7390e84d8107b60` == 1a4d51c2decd9508074b68bdf7390e84d8107b60, branch port/s2-w05, `git status --porcelain` empty (clean).
- Archive: on PC, `git archive --format=tar -o A:\tmp\ck-ca31-1a4d51c.tar 1a4d51c2decd9508074b68bdf7390e84d8107b60` (named commit, not HEAD alone). PC SHA-256 4AD6829642369B5906971C49F58FCD2D0A7FE193B65026C577B7C0365B64E9E5, size 10,516,480 bytes.
- Transfer: scp of that ONE tar file to ~/workspace/openfallout3/step2-scratch-ck-ca31/ck-ca31-1a4d51c.tar. VM SHA-256 4ad6829642369b5906971c49f58fcd2d0a7fe193b65026c577b7c0365b64e9e5 — matches PC, size matches.
- Extraction: Python tarfile next()+extractfile() with per-member length checks — 440 members, all length checks passed, no truncation. Key files present: crates/fo3_ui/src/setting_collection.rs (462,736 bytes), crates/fo3_ui/src/lib.rs (6,276 bytes).
- Check command (exact): in extracted src/, `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<rustup 1.99.1 toolchain bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-ca31/target cargo check -p fo3_ui`
- Toolchain: cargo 1.99.1 (5f94df478 2026-08-27), rustc 1.99.1 (58cf8f9c3 2026-10-13).
- Result: **PASS — exit 0**, `Checking fo3_ui v0.1.0`, `Finished dev profile in 19.62s`. No errors. Only warnings were 2 pre-existing warnings in dependency crate fo3_esm (unused import `Read` in records/image_space.rs:32, unused `mut` in records/dial.rs:471) — none in fo3_ui itself.
- Log: ~/workspace/openfallout3/step2-scratch-ck-ca31/cargo-check.log
- Commit the evidence belongs to: **1a4d51c2decd9508074b68bdf7390e84d8107b60** (F3BLK-CA slice 31).
- No ledgers or code edited. No pushes.
- Lane DONE 2026-12-05 ~11:27 JST.
