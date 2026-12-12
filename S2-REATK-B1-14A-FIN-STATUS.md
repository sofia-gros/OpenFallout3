# S2-REATK-B1-14A-FIN STATUS (B1-14a f3blk_00560000 ≤250行帯 49 VA 統合)

- Owner pre-approval: stated at task head (2026-11-26 standing + 2026-12-06 11:48). No stop on execution-risk notices.
- Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-560000a (branch reatk-b1-560000a, HEAD da77641, clean, identity sofia-gros <sofiagros4@gmail.com>) — verified.
- Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-560000a (drafted.tsv = 49 VA; test2.log = 56 passed / 0 failed in scratch crate).
- Forbidden identifier grep (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_) over scratch src: **0 hits** (verified pre-integration; hex addresses appear only in comments = evidence, not identifiers).

## Placement plan (PLACEMENT.md authoritative)
Band files are segmented per VA (each segment is a verbatim excerpt starting at its `// 0x........` anchor, per B1-13-FIN precedent). Segments land in `crates/<crate>/src/reatk_b1_560000a/band_<x>_<va>.rs`, registered via `mod.rs` + `pub mod reatk_b1_560000a;` in each crate's lib.rs.
- fo3_gamebryo_core (27 VA): band_a 0057a970/0057b1b0/0056e770/0056e2d0/00576280; band_b 0057bac0/0057c080/00566d50/005698c0/0057ebc0/005706d0; band_c 0056a180/0056c910/0057b700/00571c40/00561740/0057b550; band_d 00579b40/0057a6a0/0057e9d0; band_e 0056ae40/0056c5e0; band_f 0057de00; band_g 0056c580/00572eb0/0056f9b0/00576bf0
- fo3_ui (8 VA): band_a 00566510/00562f20; band_b 00564490; band_d 00567610; band_e 00566de0; band_f 00562ac0/00565210; band_g 00564650
- fo3_esm (4 VA): band_c 00562be0; band_d 00561530; band_e 005607c0; band_f 00563730
- fo3_physics (10 VA): band_d 00571d90/00572480; band_e 0056d930/0056d6f0/00569d60; band_f 0056ff70/00568be0/0056d2d0; band_g 005693d0/00568eb0

## Disclosed interpretations / adjustments
1. PLACEMENT.md does not name a crate for 005698c0, 0057ebc0, 005706d0 (band_b), 00571c40, 0057b550 (band_c), 00579b40, 0057e9d0 (band_d), 0056ae40, 0056c5e0 (band_e), 00572eb0, 0056f9b0 (band_g): assigned to fo3_gamebryo_core (the bands' primary/subject crate: scene objects, celestial fade, bounds, face/teardown neighbours, preview model, texture load, actor dispatch, component attach, scene actors). 00561530 (race ctor, band_d; PLACEMENT band_c note gives race -> gamebryo/esm and band_e race data -> esm) assigned to fo3_esm.
2. Blend seam: band_b 0057bac0 takes the 0x0057b1b0 blend as a closure parameter in the draft. Wiring it to band_a::blend_color would rewrite the drafted function signature and its tests — that is a verification-phase connection item, not placement. Placed with the seam intact, disclosed here.
3. Tests: tests_a..g.rs are split per test function and grouped by the VA's target crate (adjustment commit, per B1-14c precedent). Use lines rewritten only in module path (`crate::band_a::*` -> `crate::reatk_b1_560000a::band_a_<va>::*` per segment used); the `crate::` prefix is KEPT (B1-13-FIN lesson: extern fo3_*:: names in in-crate test modules cause E0433).

## Stages
- [x] Placement — 49 per-VA segment files; reconstruction check: concatenating each band's placed segments in original order reproduces the scratch band file byte-identically (sha256 match for all 7 bands). Forbidden-identifier grep on integrated files: 0 hits.
- [x] Placement commit — **c9ae2ec**
- [x] Adjustment commit — **cab98a7** (tests split: gb 33 / ui 7 / esm 4 / physics 12 = 56; use-line module-path rewrites only, `crate::` kept)
- [x] Scoped check/test under flock — attempt 1, all green (below). No push (local commits only).

## Verification (Window 118/123)
- Cargo.lock: absent in clone → temporarily copied from sibling reatk-b1-560000b, removed after run (verified absent).
- flock: requested 2026-12-06T17:06:58Z, acquired 17:11:47Z (**wait 289 s**), released 17:14:40Z. PATH export inside flock command; CARGO_BUILD_JOBS=2; private CARGO_TARGET_DIR=target-fin-b114a in clone. Run script: vm-drafts/reatk-b1-560000a-fin-run.sh; logs: reatk-b1-560000a-fin-test.log / -fin-flock.log.
- Attempts: **1** (no failures).
- check (`cargo check --offline --tests -p <crate>`): all 4 crates exit 0.
- test (`cargo test --offline -p <crate>`, counts from log output lines only):
  - fo3_gamebryo_core: **1046 passed / 0 failed** (self-lane 33/33)
  - fo3_ui: **460 passed / 0 failed** (457+1+2+0; self-lane 7/7). Note: the known flaky-suspect hk_string_ptr::tests::assign_returns_the_holder_itself passed this run.
  - fo3_esm: **399 passed / 0 failed** (362+9+1+6+8+5+6+2+0; self-lane 4/4)
  - fo3_physics: **55 passed / 0 failed** (52+1+2+0; self-lane 12/12)
  - Self-lane total **56/56 passed**, matching scratch test2.log (56 passed / 0 failed).
