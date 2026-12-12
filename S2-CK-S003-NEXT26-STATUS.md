# S2-CK-S003-NEXT26 — VM cargo-check/test gate

- Lane: S2-CK-S003-NEXT26
- Commit verified: 125d77d35c1b14f9706995abf136de45f8eb9f8e
- PC worktree: A:\Project\openfo3-s2-w01
- Crate: fo3_esm
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-next26/
- Started: 2026-12-05 10:55 JST
- Finished: 2026-12-05 ~10:59 JST
- Verdict: **PASS**

## Expected counts (tripwire, written BEFORE running tests)
- lib: 257 passed / 0 failed
- integration: 37 passed / 0 failed
- doc: 0
- total: 294 / 0
- Baseline: NEXT25-FIX2 247 lib + 10 new tests from NEXT26 = 257 lib
- If 247 lib tests seen: stale/wrong snapshot — STOP, record, do not report PASS
- Expected warnings (2 pre-existing lib warnings):
  - unused import `Read` in records/image_space.rs:32
  - unused mut in records/dial.rs:471

## Archive / transfer / extraction
- PC command: `git archive --format=tar -o A:\tmp\ck-next26.tar 125d77d35c1b14f9706995abf136de45f8eb9f8e` in A:\Project\openfo3-s2-w01 (named commit explicitly, not live HEAD; HEAD happened to equal it at archive time)
- Archive: A:\tmp\ck-next26.tar, 10803200 bytes
- PC SHA-256: 05A41A5B63E4EAA8A37DF7D8779EF8ED69D7A80A825DD90A7C175BBFF13F72E7
- VM SHA-256: 05a41a5b63e4eaa8a37df7d8779ef8ed69d7a80a825dd90a7c175bbff13f72e7 — MATCH
- scp: single tar, inline+quoted options, waited for full completion before extracting
- Extraction: Python tarfile next()+extractfile() per member with length checks (script in scratch/extract.py)
- Member file count: 407; extracted: 407; `find -type f` count: 407 — MATCH (expected 407)

## Commands run (VM, toolchain cargo/rustc 1.99.1 from /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin)
- `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-next26/target cargo check -p fo3_esm`
- `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-next26/target cargo test -p fo3_esm`
- Logs: step2-scratch-ck-next26/check.log, step2-scratch-ck-next26/test.log

## Results
- cargo check: PASS, exit 0, Finished in 20.39s; exactly the 2 expected lib warnings (unused import `Read` image_space.rs:32; unused mut dial.rs:471)
- cargo test: PASS, exit 0
  - lib unittests: **257 passed / 0 failed** (not 247 — snapshot is correct NEXT26)
  - integration: **37 passed / 0 failed** (environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2)
  - doc-tests: 0 passed / 0 failed
  - **Total: 294 passed / 0 failed** — matches expected tripwire exactly
  - Additional warning in tests only: unused variable `marker_id` in tests/real_esm_test.rs:433 (pre-existing test warning, not a lib warning)

## Progress
- [x] PC git archive of named commit
- [x] scp tar to VM scratch + SHA-256 verify
- [x] Extract via Python tarfile next()+extractfile() per member, count check (407)
- [x] cargo check -p fo3_esm — PASS
- [x] cargo test -p fo3_esm — PASS 294/0

## Notes
- No code or ledgers edited; no flips; local only, no pushes / no GitHub writes.
- No flagged-output stop occurred.

## What is running
- Nothing — lane complete, PASS at commit 125d77d35c1b14f9706995abf136de45f8eb9f8e
