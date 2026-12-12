# S2-REATK-B1-13C-FIN STATUS

Lane: B1-13C-FIN — integrate B1-13c fallback drafts (f3blk_00600000 band 251-500, 24 VA) into pre-created clone.
Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-600000c (branch reatk-b1-600000c, HEAD da77641, clean at start)
Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-600000c (drafted.tsv = 24 VA, scratch test.log = 27 passed / 0 failed)

## Pre-placement checks
- Forbidden identifiers grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_) over scratch crate/src: 0 hits.
- Scratch modules have no `crate::` cross-references and no `use` statements (self-contained per PLACEMENT.md) -> no src path rewrite needed.
- PLACEMENT mapping: g1_ui->fo3_ui, g2_fade->fo3_ui, g3_path->fo3_navigation, g4_terrain->fo3_gamebryo_core, g5_card split: card part (0061bd10)->fo3_ui as g5_card.rs, geometry builder part (006123e0)->fo3_gamebryo_core as g5_tree.rs.
- Tests (27) split by group: fo3_ui 15, fo3_navigation 5, fo3_gamebryo_core 7. Test modules keep `crate::` references (in-crate, per B1-13-FIN lesson; no extern-name rewrite).

## Placement
- DONE. Files placed: fo3_ui/src/{g1_ui.rs, g2_fade.rs, g5_card.rs}, fo3_navigation/src/g3_path.rs, fo3_gamebryo_core/src/{g4_terrain.rs, g5_tree.rs}; test modules tests_b1_13c.rs in each crate (15/5/7 tests).
- Byte-identity verified by cmp: g1_ui/g2_fade/g3_path/g4_terrain identical; g5_card.rs = scratch lines 1-99 identical; g5_tree.rs body = scratch lines 101-end identical (added one `//!` header line for the split file).
- lib.rs registrations added in all three crates. In-crate test modules keep `crate::` references.
- Path rewrites: NONE needed (scratch src modules are self-contained, no cross-module references). Adjustment commit: none.
- Placement commit: 0f6a579 (local only, no push).

## Test (Window 118/123 scoped, flock)
- Attempt 1 (only attempt): DONE. Cargo.lock temporarily copied from sibling clone reatk-b1-600000d, removed after run (verified absent, git status clean except untracked target_priv_b113c/). Private CARGO_TARGET_DIR=target_priv_b113c, CARGO_BUILD_JOBS=2, per-crate check+test sequential inside one flock acquisition. Log: ~/workspace/openfallout3/reatk-b1-600000c-fin-test.log
- flock: request 2026-12-06T16:58:00Z, acquired 2026-12-06T16:58:00Z (wait ~0 s), done 17:02:29Z.
- cargo check --offline --tests: fo3_ui exit 0, fo3_navigation exit 0, fo3_gamebryo_core exit 0.
- cargo test --offline results (from log output lines):
  - fo3_ui: 464 passed / 1 failed (465 total). Own lane tests_b1_13c: 15/15 passed. The 1 failure is the pre-existing known flaky suspect `hk_string_ptr::tests::assign_returns_the_holder_itself` (assertion on pointer values at hk_string_ptr.rs:108) — NOT own-lane code; recorded only, not fixed, per instructions.
  - fo3_navigation: 13 passed / 0 failed. Own lane: 5/5 passed.
  - fo3_gamebryo_core: 1020 passed / 0 failed. Own lane: 7/7 passed.
  - Own-lane total: 27/27 passed (matches scratch 27 passed / 0 failed).

## Commits
- Placement commit: 0f6a579
- Adjustment commit: none (no path rewrites required).
- Push: not done (local only).
