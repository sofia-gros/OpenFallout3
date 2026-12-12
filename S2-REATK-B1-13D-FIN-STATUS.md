# S2-REATK-B1-13D-FIN STATUS
Lane: B1-13D-FIN integrating B1-13d drafts (f3blk_00600000, >500-line band, 7 VA)
Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-600000d (branch reatk-b1-600000d, base HEAD da77641, clean at start)
Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-600000d (drafted.tsv=7 VA, scratch test.log 33 passed/0 failed)

## Forbidden identifier grep (pre-integration)
- grep -rnE 'FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_' over scratch crate/src/*.rs: 0 hits (grep exit 1). Hex addresses in comments are evidence, not violations.

## Placement (per PLACEMENT.md)
- big_a.rs -> crates/fo3_navigation/src/big_a.rs (byte-identical)
- big_b.rs -> crates/fo3_ui/src/big_b.rs (byte-identical)
- big_c.rs SPLIT (pure move, no cross-crate refs inside):
  - lines 1-80 (shared-state advance 0x00607520 + owner refresh 0x00609370) -> crates/fo3_gamebryo_core/src/big_c_core.rs
  - lines 81-end (resource creation 0x00609220 + path-manager tick 0x00608760) -> crates/fo3_navigation/src/big_c_nav.rs
  - Concatenation big_c_core+big_c_nav == original big_c.rs (verified by cmp).
- Tests:
  - tests_a.rs -> crates/fo3_navigation/src/tests_a.rs (byte-identical)
  - tests_b.rs -> crates/fo3_ui/src/tests_b.rs (byte-identical)
  - tests_c.rs SPLIT: lines 1-89 (shared+owner tests) -> crates/fo3_gamebryo_core/src/tests_c_core.rs; resource+tick tests (lines 91-end, with the 2 use lines re-emitted as file header) -> crates/fo3_navigation/src/tests_c_nav.rs
- lib.rs registration in each destination crate.
Status: PLACEMENT DONE (byte-identity verified: big_a/big_b/tests_a/tests_b cmp+sha256 identical; big_c_core+big_c_nav concatenation cmp-identical to original big_c.rs; tests_c split differs only by one blank separator line 90 dropped at the split boundary)

## Commits (local only, no push)
- Placement commit: e1c0bc6
- Adjustment commit: 0bca12f — disclosed adjustments, separated from placement:
  1. tests_c_core.rs: `use crate::big_c::*;` -> `use crate::big_c_core::*;`
  2. tests_c_nav.rs: `use crate::big_c::*;` -> `use crate::big_c_nav::*;` (plus its 2 use lines re-emitted as the split file header in the placement commit)
  3. lib.rs registrations in the 3 destination crates (placement commit).
  - No rewrite needed for tests_a/tests_b: `crate::big_a::*` / `crate::big_b::*` resolve identically at the destination crate roots (PLACEMENT.md's fo3_navigation::/fo3_ui:: paths are the same modules from outside the crate).

## Verification (scoped check/test, Window 118/123 procedure)
- Cargo.lock: absent in clone -> copied temporarily from sibling vm-drafts/B009, deleted after use. Private CARGO_TARGET_DIR inside clone (target-b113d), deleted after use. Clone tree clean at end.
- Attempt 1 (flock req 2026-12-06 16:56:37, acquired 16:56:37, wait 0s): check+test for all 3 crates sequentially in one flock hold.
  - fo3_navigation: check OK; test 24 passed / 0 failed (own lane 16 = tests_a 7 + tests_c_nav 9)
  - fo3_ui: check OK; test 459 passed / 1 failed (own lane tests_b 10 all passed; the 1 failure is pre-existing, see attempt 2)
  - fo3_gamebryo_core: check OK; test 1020 passed / 0 failed (own lane tests_c_core 7)
- Attempt 2 (flock req 16:58:13, acquired 17:02:29, wait 256s — lock held by another lane): fo3_ui re-run to identify the failure: `hk_string_ptr::tests::assign_returns_the_holder_itself` — pre-existing base-code test asserting a raw pointer address (left 0x...7d2 vs right 0x...7d3), unrelated to big_b/tests_b. Not this lane's code; left as-is and reported.
- Own-lane total: 33 tests (7+10+16), all passed — matches scratch test.log 33 passed / 0 failed.
Status: COMPLETE
