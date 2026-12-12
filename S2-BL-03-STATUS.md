# S2-BL-03 — Main-branch catch-up test (PC)

- Lane: BL-03 (build lane, OpenFallout3 step 2)
- Date: 2026-12-07 (JST)
- Machine: Gros's PC (DESKTOP-RF3JTNI), via ssh-pc.sh, SSH session 0 only, windowless. No schtasks /IT used.
- Tree: A:\Project\openfo3-integrate
- Nothing pushed. Nothing fixed (test-only lane).

## Pre-check (before test)

- Branch: main
- Tip: 3088410cd5e06ff97bd33fe6e3a5ecdf4c974e8e — matches expected 3088410 exactly.
- Working tree: clean (git status --porcelain empty).
- git log --oneline -10:
  - 3088410 merge to main: src/f3staging/f3blk_00780000_o2_2.cpp (ledger-G020, 8 rows verified)
  - d20ea44 merge to main: src/f3staging/f3blk_00840000_o2.cpp (ledger-G022, 19 rows verified)
  - 8d58709 merge to main: src/f3staging/f3blk_00a80000_od.cpp (ledger-G032, 9 rows verified)
  - f9ed495 merge to main: src/f3staging/f3blk_00a20000_od.cpp (ledger-G031, 17 rows verified)
  - b90498d merge to main: src/f3staging/f3blk_009a0000_o2.cpp (ledger-G029, 52 rows verified)
  - b5313a7 merge to main: src/f3staging/f3blk_005c0000_o2_2.cpp (ledger-G013, 6 rows verified)
  - 3b9d9b2 merge to main: src/fallout/misc/main.cpp (ledger-G049, 4 rows verified)
  - 1b00ef3 docs: refresh README in Sunrise format (status, build, licence)
  - ceddf92 Correct README claims to match verified state
  - 3adca53 Update README to reflect current project state
  - => 7 merge commits on top of 1b00ef32, as expected.

## Test command

```
CARGO_TARGET_DIR=A:\Project\openfo3-integrate\target_pc
cargo test -p fo3_physics -p fo3_gamebryo_core -p fo3_navigation
```

Combined run exit code: 0 (EXITCODE=0). All suites passed, 0 failed.

Because stdout/stderr interleaving in the combined log made per-crate attribution ambiguous, each crate was re-run individually (incremental, same target_pc) to attribute the result lines exactly. Individual exits: GAMEBRYO_EXIT=0, NAV_EXIT=0, PHYSICS_EXIT=0. Counts matched the combined run.

## Per-crate test result lines (exact)

### fo3_gamebryo_core — total 857 passed, 0 failed
- `test result: ok. 857 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s` (lib unittests, running 857 tests)
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (Doc-tests fo3_gamebryo_core)

### fo3_navigation — total 15 passed, 0 failed
- `test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (lib unittests, running 15 tests)
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (Doc-tests fo3_navigation)

### fo3_physics — total 97 passed, 0 failed
- `test result: ok. 73 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s` (lib unittests, running 73 tests)
- `test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (tests/b054_agent_tests.rs, running 14 tests)
- `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (tests/b054_contact_tests.rs, running 7 tests)
- `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s` (tests/cell_unload_test.rs, running 1 test; 0.25s in the per-crate re-run)
- `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (tests/world_object_debug_strings_test.rs, running 2 tests)
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (Doc-tests fo3_physics)

### Grand total (combined run)
969 passed; 0 failed; 0 ignored (857 + 15 + 73 + 14 + 7 + 1 + 2, plus three 0-test doc suites).

Failing tests: none.

## Cleanup / restore (after test)

- target_pc removed: verified `Test-Path A:\Project\openfo3-integrate\target_pc` = False.
- Temporary test log bl03_test.log (created in tree root for this run) removed: Test-Path = False.
- Branch switched back: `git checkout integrate` ("Switched to branch 'integrate'").
- Branch after restore: integrate
- Tip after restore: e061b3b94c1d23225f620c548f87eb14593f9687 — matches expected e061b3b.
- Working tree after restore: clean (git status --porcelain empty).

## Verdict

PASS — main at 3088410cd5e06ff97bd33fe6e3a5ecdf4c974e8e passes the full catch-up test for fo3_physics, fo3_gamebryo_core, and fo3_navigation: 969 passed, 0 failed. Tree restored to integrate @ e061b3b, clean, target_pc removed.
