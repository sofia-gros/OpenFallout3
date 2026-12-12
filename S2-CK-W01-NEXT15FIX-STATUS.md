# S2-CK-W01-NEXT15FIX — VM cargo-check lane

Target commit: 05dd3389c625712a69ec7f243ba8a98a551a06e0 (NEXT14 fix: clamp timer value in double precision (0044b3b0))
Source worktree (PC): A:\Project\openfo3-s2-w01, branch port/s2-w01
Scratch: ~/workspace/openfallout3/step2-scratch-ck-w01-next15fix/
Toolchain: rustc/cargo 1.99.1 (~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin)
All cargo runs: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch.

## Transfer
- git archive of the NAMED commit on PC -> A:\tmp\ck-next15fix-05dd338.tar (10,496,000 bytes)
- PC SHA-256: 7C6421A7BA23A82B90DD01009E5B3C2FF4451529D237F13BF2D763D90C48BAA0
- VM SHA-256: 7c6421a7ba23a82b90dd01009e5b3c2ff4451529d237f13bf2d763d90c48baa0 — MATCH

## Results — CHECK-PASS
- cargo check -p fo3_esm: PASS. Warnings only the 2 known pre-existing ones:
  - records/image_space.rs:32 unused import `Read`
  - records/dial.rs:471 variable does not need to be mutable
  No warnings in idle_collection.rs or destructible.rs.
- cargo test -p fo3_esm idle_collection: 26 passed / 0 failed (lib binary; matches the claimed 26 new tests)
- cargo test -p fo3_esm destructible: 17 passed / 0 failed (incl. new clamp_timer_value_uses_single_rounding, destructible.rs:1089)
  - Note: test-build warning `unused variable: marker_id` is in crates/fo3_esm/tests/real_esm_test.rs (pre-existing integration test), NOT in the new/changed files.
- cargo test -p fo3_esm (full crate): 154 passed / 0 failed total across 9 test binaries
  (lib 117, plus integration binaries 9+1+6+8+5+6+2+0). Expectation was >=139 passed / 0 failed — met.

No ledger rows flipped. No pushes / no GitHub writes.
