# S2-CK-S003-NEXT25 — VM cargo-check pre-check of NEXT25-FIX

- Lane: S2-CK-S003-NEXT25
- Commit under test (exact, NOT live HEAD): 51215374e14500931aee7cd994dd82bb55431542
- Source worktree (PC): A:\Project\openfo3-s2-w01
- Crate: fo3_esm
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-next25/
- Started: 2026-12-05 10:23 JST
- Role: independent compile+test gate only. No code edits, no ledger flips, no pushes.

## EXPECTED counts (tripwire, stated BEFORE running)
- lib: 247 passed / 0 failed
- integration: 37 passed / 0 failed
- doc: 0
- total: 284 / 0
- Warnings: only the 2 pre-existing lib warnings expected.
- TRIPWIRE: pre-FIX tree was 251/288. If 251 lib tests appear, snapshot is stale/wrong: STOP, record, do not report PASS.

## Stages
- [x] Status file created (2026-12-05 10:23 JST)
- [x] PC: git archive named commit -> tar + SHA-256
- [x] scp tar to VM scratch; SHA-256 verify — MATCH: VM sha256sum = 7836911020082371111e5a33f8a8382c9912c55e704e9e735cb7ec668a858cc8, size 10772480 bytes (identical to PC)
- [x] Extract via Python tarfile next()+extractfile() per member, length checks — members=470 (407 files + 63 dirs), extracted files=407, all length checks passed, extracted file count matches archive file-member count
- [x] flock cargo check -p fo3_esm — PASS (exit 0, 20.21s), exactly 2 warnings (the pre-existing lib warnings: unused import `Read` in records/image_space.rs:32; unused mut in records/dial.rs:471)
- [x] flock cargo test -p fo3_esm — PASS (exit 0)
- [x] Final verdict: **PASS**

## Exact commands run
PC (via ~/workspace/horizon-pc-setup/ssh-pc.sh, PowerShell):
```
Set-Location A:\Project\openfo3-s2-w01
git archive --format=tar -o A:\tmp\ck-next25.tar 51215374e14500931aee7cd994dd82bb55431542
Get-FileHash A:\tmp\ck-next25.tar -Algorithm SHA256
```
Transfer: scp (options inline+quoted, single tar) metal@100.72.9.100:A:/tmp/ck-next25.tar -> ~/workspace/openfallout3/step2-scratch-ck-next25/ck-next25.tar; sha256sum verified.

VM (toolchain PATH=$HOME/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin):
```
flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-next25/target cargo check -p fo3_esm
flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-next25/target cargo test -p fo3_esm
```
Extraction: Python tarfile next()+extractfile() per member with per-file length checks (script: step2-scratch-ck-next25/extract.py). Logs: step2-scratch-ck-next25/check.log, step2-scratch-ck-next25/test.log.

## Results
- Archive SHA-256 (PC and VM identical): 7836911020082371111e5a33f8a8382c9912c55e704e9e735cb7ec668a858cc8 ; size 10772480 bytes
- Archive members: 470 (407 files + 63 dirs); extracted files: 407 — matches file-member count; all length checks passed
- Commit verified: 51215374e14500931aee7cd994dd82bb55431542 (archive taken from this named commit; PC worktree HEAD also equalled it at archive time)
- cargo check: PASS, exit 0, exactly 2 warnings — the pre-existing lib warnings only (unused import `Read`, records/image_space.rs:32; unused mut, records/dial.rs:471)
- cargo test: PASS, exit 0
  - lib unittests: 247 passed / 0 failed
  - integration: 37 passed / 0 failed (environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2)
  - doc-tests: 0
  - TOTAL: 284 / 0 — exactly the expected tripwire counts; NOT the stale pre-FIX 251/288 shape
  - Additional warning in test build only: unused variable `marker_id` in tests/real_esm_test.rs:433 (test-target warning, not a lib warning)

## Verdict
PASS — independent VM gate at commit 51215374e14500931aee7cd994dd82bb55431542 reproduces the FIX lane's measured 284/0 exactly. No code or ledgers were edited by this lane; no flips made.

## Log
- 10:23 JST: lane started. VM toolchain located: ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo ( ~/.cargo/bin shims absent as briefed).
- PC git archive done: HEAD on PC worktree = 51215374e14500931aee7cd994dd82bb55431542 (matches named commit; archive taken from named commit explicitly, not HEAD). Tar: A:\tmp\ck-next25.tar, size 10772480 bytes, PC SHA-256 = 7836911020082371111E5A33F8A8382C9912C55E704E9E735CB7EC668A858CC8
- scp of single tar to VM scratch: RUNNING since ~10:24 JST (backgrounded session proc_70f785670ce7), awaiting full transfer completion before extracting.
