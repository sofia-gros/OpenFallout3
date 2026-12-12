# S2-REATK-B1-16B STATUS — B1-16b (>500 band of B1-16 named holds) — COMPLETE

Owner pre-approval (standing): git/build/test on this project's worktrees pre-approved
(2026-11-26 standing; 2026-12-06 "すすめてていいよ"). Project's own build/test/git output
carrying an execution-risk notice does NOT stop this lane (owner rule 2026-11-26).

## Target extraction (measured)
- Source: step2-scratch-reatk-b1-940000/named_holds.tsv (14 rows).
- Filter body_lines > 500 → exactly 2 rows: 00957310 (614), 0095c070 (1012).
- Overlap vs parent drafted.tsv (88 VA): grep for both VAs → no match. B1-16a band is the
  other 12 rows (250..478), disjoint by the band split. No overlap.

## Landed-VA cross-check (Window 125)
- All step2-scratch*/drafted.tsv scanned: neither VA appears anywhere.
- FUNCTION-INVENTORY.tsv: both VAs recorded as "関数がない未実装" (not implemented).
- BASE crates (vm-drafts/BASE/crates) .rs scan: no mention. Seam ledger dir: no mention.
- Result: 0 landed overlaps, 0 partial landings. Both drafted in full.

## Drafted
- Scratch: step2-scratch-reatk-b1-940000b/crate (fallback standalone route), bodies reused
  from parent step2-scratch-reatk-b1-940000/bodies/ (no re-recovery).
- ik_common.rs (62 lines): Vec4/Quat primitives transcribed from the recovered bodies
  (normalize3 zero-guard, setNeg3 w-copy, setRotatedDir FPU form, quat setMul, interpolate4).
- two_joints.rs (70 lines): 0x00957310 — hinge correction then direction correction.
- foot_placement.rs (257 lines): 0x0095c070 + cast_foot helper from the same body file.
- tests_b16b.rs (175 lines): 10 tests; expected values written from the trace alone in
  MAPPING.md's derivation table (with precondition column) BEFORE the first test run.
- drafted.tsv updated for the single module group; all modules ≤ 400 lines.

## Build / test (VM only, flock, offline, CARGO_BUILD_JOBS=2, private target dir, removed after)
- flock log: step2-scratch-reatk-b1-940000b/flock.log (requested/acquired timestamps recorded).
- Window 121 checkpoint: cargo check --offline --tests after the module group → exit 0
  (warnings only: canon-faithful `actual_height` assignments whose value feeds blended only).
- cargo test --offline → test.log: "10 passed; 0 failed" (count taken from the log output lines).
- Re-runs: NONE. No type-error re-run, and NO test-expectation-derived re-derivation occurred
  (テスト期待値起因の再取得: なし). First run green.

## Seams / UB hand-off
- Seams: quaternion axis-angle + shortest-rotation + damped shortest-rotation builders
  (declarations only in the recovered file); pose bone access; QsTransform inverse /
  transformed-position; raycast castRay; monitor-stream emission (canon conditional on
  stream capacity; draft records every emission in order).
- UB: castFoot's second-ray fraction is uninitialised in canon before the by-ref call;
  not reproduced — the seam returns the fraction. Recorded in MAPPING.md only.
- Quirks preserved: cos clamp order max2(cosMax, min2(cosMin, x)); min-height fallback does
  NOT clear the foot-lock flag yet still recomputes vertical displacement afterwards;
  verticalError overwritten to 0 when final weight is 0; f64 intermediates for plant weight
  and blended height.

## Forbidden-identifier check
- grep over all drafted .rs for FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ → 0 hits (exit 1).
  No partial-substring descriptive-name judgements were needed.

## PLACEMENT
- PLACEMENT.md written: all three modules -> fo3_physics (exists in BASE, verified by listing).
- Cross-module references grep-verified (not asserted blind): two_joints -> crate::ik_common;
  foot_placement -> crate::ik_common + crate::two_joints::TwoJointsSetup; tests use all three.
  Path rewrite needed only if FIN splits them across crates.
