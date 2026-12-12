# S2-TEST-01 — Independent scoped test leg for RA-44

- Lane: TEST-01 (test-leg finisher, independent of RA-44 and of the implementer)
- Date: 2026-12-07 (JST)
- Tree: ~/workspace/openfallout3/ra-44, HEAD verified `0e78810`, clean tree before and after the run (no files edited)
- Command: `cargo test -p fo3_physics`
  - PATH prepended: /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin
  - Run under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2
  - Private CARGO_TARGET_DIR=~/workspace/openfallout3/ra-44-target-test01 — deleted after the run (verified gone)
- Exit code: 0

## Results per suite

| Suite | Passed | Failed | Ignored |
|---|---|---|---|
| lib unittests (src/lib.rs) | 56 | 0 | 0 |
| tests/cell_unload_test.rs | 1 | 0 | 0 |
| tests/world_object_debug_strings_test.rs | 2 | 0 | 0 |
| Doc-tests fo3_physics | 0 | 0 | 0 |
| **Total** | **59** | **0** | **0** |

These counts exactly match the implementer's own claimed run (59 passed / 0 failed: lib 56, cell_unload 1, world_object_debug_strings 2, doc 0).

Notes: the build emitted warnings only (function-pointer comparison lints in crates/fo3_physics/src/stdcall_noops.rs, suggesting std::ptr::fn_addr_eq); no test failures, no errors. No execution-risk notice appeared in this lane's tool output.

## Verdict

**GREEN** — `cargo test -p fo3_physics` at HEAD 0e78810 passes 59/59 with 0 failures, independently reproduced by TEST-01. This satisfies the test leg for RA-44's audit of the 2 rows of f3blk_00a80000_o2_2.cpp (VV-17F2 precision fixes). No ledger rows were flipped by this lane; no code was fixed; nothing was pushed.
