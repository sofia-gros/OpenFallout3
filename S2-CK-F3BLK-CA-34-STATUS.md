# S2-CK-F3BLK-CA-34 — VM cargo check for F3BLK-CA slice 34

- Lane: S2-CK-F3BLK-CA-34
- Task: VM `cargo check -p fo3_ui` for F3BLK-CA slice 34
- Commit under test: 9eea69e12edc434371c83c80e9fca28d88297deb
- PC worktree: A:\Project\openfo3-s2-w05, branch port/s2-w05
- Implementation record: ~/workspace/openfallout3/S2-W3-F3BLK-CA-34-STATUS.md
- Scratch dir: ~/workspace/openfallout3/step2-scratch-ck-ca34/
- Started: 2026-12-05 11:42 JST
- Status: DONE — PASS

## Route followed (proven route, exactly)
1. PC: `git -C A:\Project\openfo3-s2-w05 rev-parse 9eea69e12edc434371c83c80e9fca28d88297deb` → confirmed the named commit exists (HEAD not used).
2. PC: `git archive --format=tar -o A:\tmp\ca34-9eea69e.tar 9eea69e12edc434371c83c80e9fca28d88297deb`
   - PC SHA-256: 0E4675F918C804AFA8E1796306132600D9E0988CD45F747198BB9B266C78F137, size 10,557,440 bytes.
3. scp of that ONE tar file to ~/workspace/openfallout3/step2-scratch-ck-ca34/ca34-9eea69e.tar (scp options written inline and quoted on the command line).
   - VM SHA-256: 0e4675f918c804afa8e1796306132600d9e0988cd45f747198bb9b266c78f137 — MATCHES PC; size 10,557,440 — MATCHES.
4. Extracted on VM with Python tarfile `next()`+`extractfile()` with per-member length checks: 440 members, no length mismatch. Extracted tree contains THIRTY_FOURTH_BLOCK_SETTINGS and the 850-entry aggregate in crates/fo3_ui/src/setting_collection.rs.
5. VM cargo check (toolchain 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH):
   `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-ca34/target cargo check -p fo3_ui`
   - Full log: ~/workspace/openfallout3/step2-scratch-ck-ca34/cargo-check.log

## Result
- Verdict: **PASS**
- Evidence commit: **9eea69e12edc434371c83c80e9fca28d88297deb** (git archive of the named commit; SHA-256 of the tar verified PC↔VM)
- cargo check exit code: 0 — `Checking fo3_ui v0.1.0` … `Finished dev profile in 23.32s`
- Errors: none. Warnings: only 2 pre-existing warnings in the dependency crate fo3_esm (unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32; unused `mut` in crates/fo3_esm/src/records/dial.rs:471) — none in fo3_ui itself.
- No ledgers or code edited by this lane.
