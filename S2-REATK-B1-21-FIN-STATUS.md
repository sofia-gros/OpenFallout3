# S2-REATK-B1-21-FIN STATUS (FIN lane, integration)

- Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-620000/ (g1a-g1h, drafted.tsv=47 VA)
- Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-620000, branch reatk-b1-620000
- Start verified: HEAD da77641 (VM draft base), git status clean.

## drafted.tsv vs PLACEMENT VA list
- drafted.tsv: 47 VA (g1a 7, g1b 9, g1c 5, g1d 7, g1e 7, g1f 8, g1g 2, g1h 2 = 47). PLACEMENT carries no separate VA enumeration beyond target/cross-call notes; no discrepancy found. drafted.tsv treated as authoritative.

## PLACEMENT claim verification (grep, pre-placement)
- Claim "crate:: only in src/tests.rs lines 1-8, none in g1a-g1h": VERIFIED (grep -rn crate:: src/ = exactly tests.rs:1-8).
- Claim "Pub items: 105": MISMATCH - measured 107 via grep -rhoE "pub (fn|struct|enum)" src/. Disclosed; does not affect placement.
- Claim 10 canon cross-calls "rewrite to direct calls at placement": NOT APPLICABLE as written (see below).

## Cross-call rewrite audit (all 10, code-read)
All 10 callers model the cross-call as data (return code string / event string / enum variant / kind field), NOT as an invocable seam callable, and lack the callee inputs. Direct-call rewrite would require inventing signatures/inputs and breaking byte-identity + the 43 draft tests. Therefore NO rewrite performed; byte-identical placement only, no adjustment commit. Itemised:
1. 006368f0->006365c0/00636720: open_006368f0 only sets kind_branch=Some(kind); no seam, no avs/points inputs for build_*.
2. 00639680->00636bd0/006388b0: queue_00639680 pushes event strings "blink"/"show_message"; no BlinkState/message inputs.
3. 006354e0->00635220: open_006354e0 contains no fill seam/call at all.
4. 0062cd50->006354e0: factory_0062cd50 returns "open_book" code string (documented model).
5. 006390e0->006388b0: dialog_006390e0 branch="show_message" string only.
6. 006392e0->00638b80/00638dc0/006388b0: note_branch_006392e0 returns strings only.
7. 006275f0->00621760/00626070/0062b620: g1h decomposes 006275f0 into helper fns; no seam calls to those callees.
8. 0063e040->0063dce0: represented as AfterB::LayoutPages enum in cfg_0063e040/add_item output; pages_0063dce0 inputs (total/height/count) not present.
9. 0062a4e0->0062a2b0: walk_0062a4e0 records calls in WalkOut.calls via get/filter closures; add-item cfg not invoked.
10. 006365c0/00636720->00636250: build_* do not invoke cfg_00636250/add_item; the cfg family is a separate entry point.

## 00634e60 / 00634eb0 landing check (pre-placement)
- grep in integration clone crates/ + tests/ for 00634e60, 00634eb0, 00634, timed_0063, Ev34: 0 hits. No landed implementation exists in the clone; the B141 loose reference was not substantiated. Both VAs are placed from this lane's draft (g1a timed_00634e60 / timed_00634eb0). No double placement.

## Forbidden identifiers (pre)
- Scratch src/*.rs grep FUN_/DAT_/Cls_/GlobalObjectO2 + lowercase variants: 0 hits in all files (comments included).

## Handover items (not fixed, carried to verification phase)
- 006275f0 frame update: element-level re-check pending.
- UB record group: as-is.

## Stage: placement (pending)

## Stage: placement committed
- Byte-identical: cp g1a-g1h -> crates/fo3_ui/src/, tests.rs -> crates/fo3_ui/src/tests_reatk_b1_620000.rs (file-name only change; content byte-identical). cmp OK for all 9 files; sha256 pairs match (recorded in lane log).
- lib.rs: pub mod g1a..g1h registered; #[cfg(test)] mod tests_reatk_b1_620000; (its use crate::g1* lines kept as-is per crate-internal test rule).
- Single-crate aggregation: PLACEMENT already targets one crate (fo3_ui) for all groups; no split existed, so no split->aggregate decision needed.
- Forbidden identifiers post-placement on own files: 0 hits.
- Placement commit: c9f3055. Adjustment commit: NONE (cross-call rewrites not applicable, see audit above).
- Test: pending.

## Stage: test done (attempt 1, no failures)
- flock: requested 2026-12-06T18:36:31Z, acquired same second, released 18:37:14Z (single acquisition; check+test inside). CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=target-fin (deleted after), sibling Cargo.lock temporarily copied from vm-drafts/B009 (deleted after).
- cargo check --offline --tests -p fo3_ui: exit 0.
- cargo test --offline -p fo3_ui: exit 0. Crate totals from log lines: lib 493 passed / 0 failed, golden_formulas 1/0, golden_real_data 2/0, doc 0/0 = 496 passed / 0 failed.
- Own lane: tests_reatk_b1_620000::* = 43 passed / 0 failed, exactly matching draft-side measurement (43/0).
- hk_string_ptr: all its tests passed (no failure to record).
- Attempts: 1. Failures: none.
- Final state: HEAD c9f3055, working tree clean (temp Cargo.lock / target-fin / log removed). Not pushed.
