# S2-REATK-B1-12C-FIN STATUS (B1-12c: f3blk_00500000 body_lines 251–500, 34 rows)

Lane: FIN (integration placement), VM only. Clone: vm-drafts/reatk-b1-500000c, branch reatk-b1-500000c, BASE da77641 (verified clean, HEAD da77641, identity sofia-gros <sofiagros4@gmail.com>).

## Loader placement decision (PLACEMENT.md re-check)
- PLACEMENT.md asked FIN to re-check loader functions (00503ea0, 00503970, 00503cd0, 00506100, 00507890, 0050caf0, 00504300, 005190a0, 00516010, 00502d60) against fo3_esm/fo3_save.
- Finding: all 7 modules (cond_a/cond_b/cond_c/parse/records/world/misc) reference NO external crate: grep for fo3_esm/fo3_save/fo3_ in scratch src = 0 hits; only `use super::*` inside #[cfg(test)] blocks. All loader callees/globals are internal seam structs/closures in the same modules.
- 00503ea0 load-from-file: confirmed in world.rs — seam return modelled `true` inside eval_00503ea0 itself (`i = true; // load-from-file seam return: modelled true`), no fo3_esm call. FIN check done: seam is self-contained; the `true` modelling remains a verification-phase item (not changed by FIN).
- Decision: loaders are self-contained via seams in fo3_script → place ALL modules in crates/fo3_script per PLACEMENT.md first candidate. No fabricated cross-crate connection made.

## Verification-phase hand-off notes (recorded as-is, NOT fixed by FIN)
- Seams: disposition cache globals (00510960), rank table at 0x00f4eb6c (00510f70), grass wave-offset global (00504300), parse-error strings (0051a210/0051a2c0), VATS target global (00514fc0) — values not invented.
- 0050fa70: canon dereferences process unconditionally when is_actor (null = potential UB in canon) — not reproduced; modelled returning 0 (deviation recorded in MAPPING.md).
- 005190a0: deletable-list splice modelled as equivalent list operations (RA must verify against canon).
- 00503ea0: load-from-file return modelled true at seam (FIN confirmed seam location/self-containment above; semantic verification remains for RA phase).
- Draft lane re-acquisitions: type-error re-acquisitions 0; no test-expectation-driven re-acquisitions.

## Stages
- [x] PLACEMENT/MAPPING/drafted.tsv read; clone verified
- [x] Placement (byte-identical copy): cond_a/cond_b/cond_c/parse/records/world/misc → crates/fo3_script/src/; cmp + sha256 all match (hashes in lane log).
- [x] Naming grep: FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ over all 7 placed files = 0 hits.
- [x] PLACEMENT.md path rewrite: not needed — modules contain no `crate::` paths (only `super::*` in tests, valid unchanged inside fo3_script). No adjustment commit.
- [x] Placement commit (before tests): 29ead98 (8 files, +628).
- [x] flock check+test: GREEN on attempt 1.
  - flock: requested 2026-12-06 16:37:50 UTC, acquired 16:37:56 UTC (wait ~0s; log: S2-REATK-B1-12C-FIN-flock.log / test log).
  - Command (scoped, single flock): cargo check --offline --tests -p fo3_script && cargo test --offline -p fo3_script, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=clone/target-fin (deleted after use). Sibling Cargo.lock (reatk-b1-420000) temporarily copied for offline resolution, deleted after use. Tree clean afterwards.
  - Results (from `test result:` log lines only, S2-REATK-B1-12C-FIN-test.log): fo3_script total 76 passed / 0 failed; this lane's share = 34 tests (#[test] count in placed modules: cond_a 6, cond_b 9, cond_c 3, parse 4, records 4, world 4, misc 4 = 34; matches scratch lane's 34 passed). Remaining 42 = pre-existing crate tests.
  - Attempts: 1. Failures: none. No re-acquisition needed.

## Commits (local only, no push)
- Placement commit: 29ead98 (modules byte-identical + lib.rs registration)
- Adjustment commit: none (no PLACEMENT.md rewrite was needed; naming grep 0 hits)

## DONE
