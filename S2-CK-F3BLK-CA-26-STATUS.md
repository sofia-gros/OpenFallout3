# S2-CK-F3BLK-CA-26 — VM cargo-check pre-check of CA-26

- Lane: S2-CK-F3BLK-CA-26
- Commit to verify: 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681
- PC worktree: A:\Project\openfo3-s2-w05
- Crate: fo3_ui
- Started: 2026-12-05 10:31 JST
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca26/
- Role: Independent compile gate only. No code/ledger edits, no flips.

## Stage log
- [10:31] Status file created. Toolchain located: ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo
- Next: git archive named commit on PC -> tar on A:, hash, scp, verify, extract (Python tarfile per-member), flock cargo check -p fo3_ui

## Stage log (cont.)
- PC git archive of named commit succeeded: A:\tmp\ck-ca26.tar, 10444800 bytes, SHA256 PC-side 9C6758F6BFDCE36D2A6E9DAD162831F16E7A3105C57D7F1AFEB939CFE705EC05
- What is running: scp transfer of that one tar to VM scratch, since 10:33 JST

## Stage log (cont.)
- scp complete: VM file 10444800 bytes, SHA256 9c6758f6bfdce36d2a6e9dad162831f16e7a3105c57d7f1afeb939cfe705ec05 — MATCHES PC-side hash.
- Extraction (Python tarfile next()+extractfile() per member, length checks): members=440 files=377 dirs=63 bytes=10112616; extracted_files_on_disk=377 — counts MATCH (377 == 377, same tree shape as CA-25).
- What is running: flock cargo check -p fo3_ui in extracted tree, since 10:34 JST (see below).

## Results
- Archive hash: SHA256 9c6758f6bfdce36d2a6e9dad162831f16e7a3105c57d7f1afeb939cfe705ec05 (PC and VM identical), size 10444800 bytes
- Member / extracted counts: 440 members (377 files + 63 dirs) / 377 extracted files
- Check command: `cd ~/workspace/openfallout3/step2-scratch-ck-ca26/tree && PATH="$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH" flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-ca26/target cargo check -p fo3_ui` (log: step2-scratch-ck-ca26/cargo-check.log)
- Result: **PASS** — exit 0, 0 errors, 2 warnings. Both warnings are the known pre-existing fo3_esm warnings: unused import `Read` in crates/fo3_esm/src/records/image_space.rs:32, unused `mut` in crates/fo3_esm/src/records/dial.rs:471. fo3_ui itself checked clean. Finished in 18.76s.
- Commit verified: 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681 (git archive of the named commit from A:\Project\openfo3-s2-w05; PC HEAD also confirmed equal to this commit at archive time)
- Completed: 2026-12-05 10:35 JST. No code or ledger edits made; nothing flipped.
