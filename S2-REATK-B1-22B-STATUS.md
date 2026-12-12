# S2-REATK-B1-22B STATUS — B1-22b (f3blk_00be0000 named_holds remainder) — COMPLETE

Lane: drafting (coding only). VM only. Scratch: step2-scratch-reatk-b1-be0000b/
Assignment (deterministic split of parent B1-22 named_holds, 8 rows): first 6 rows are B1-22a (not touched). This lane: remaining 2 rows only.
- 00be8fd0 (1867 body lines) → module g2b
- 00be8850 (1869 body lines) → module g2a
Total drafted: 2 VAs, 3,736 body lines.

## Landing check (done before drafting)
- Overlaps found: 0 full landings, 1 partial reference.
  - Parent drafted.tsv: neither VA (both were named holds). BASE fo3_ui / fo3_gamebryo_core src (rg): no match.
  - Partial: parent g1h (00be9e80) records only `apply_arg = 4` for its call into 00be8850 — a modelled
    call recorded as data, not a draft of the callee. Both VAs drafted fresh here and counted in this
    lane's drafted.tsv; the partial reference is NOT counted as a landing.

## Result
- MAPPING.md: derivation tables written before implementation and before first test run.
  Count-first: 00be8850 table writes 65 = 63 literal assignments (27+3+18+15, mechanically extracted
  and self-checked) + 2 loop writes; 00be8fd0 Acquire/Poll/GetDeviceState x3 each, copy seam x2,
  fill-zero seam x2, plain memset x2, gamepad query x1. Boundary column included; boundary cases
  cross-checked against written test expectations before the first run.
- Tests: expectations written from the trace before the implementation (Window 93).
  Final run (test.log): 12 passed / 0 failed (unit) + 0 doc-tests.
- Mid checkpoint (Window 121): cargo check after the first module group — failed with 2 type errors
  ([u8; 256] has no Default), fixed in one batch (manual Default impl). One further type error in
  tests.rs (Vec type inference) fixed in the next batch. Re-fetches: expectation-caused 0,
  boundary-caused 0, type-error-caused 2 batches, real bugs 0.
- Boundary-caused expectation errors: 0. Test-expectation-caused re-fetches: none.
- flock: 3 runs, wait ~0 s each (request/acquire timestamps in scratch flock.log).
  Private CARGO_TARGET_DIR used and deleted after the run.
- Naming grep over all self-written .rs: forbidden decompiled identifiers = 0 hits.
- Modules: g2a.rs 60 lines, g2b.rs 130 lines, tests.rs 258 lines (all <= 400).

## Seams / UB handed off
- Seams: PollDevice trait (acquire/poll/get_device_state) and the gamepad state-query closure in
  g2b; binding table + flags word are plain data parameters in g2a. Byte-copy / fill-zero callees
  are performed inline (observable effect is exactly copy/fill), not seams.
- UB recorded in MAPPING.md, not reproduced: 00be8850 param < 0 writes at a negative offset;
  00be8fd0 keyboard loop trusts the count field against the device/state arrays.
- Placement: both modules → fo3_ui (BASE, verified present). Parent g1h's `apply_arg = 4` is a
  modelled call recorded as data (not a rewrite target); wiring it to g2a::apply_bindings(..., 4)
  is a FIN/placement decision. Details in scratch PLACEMENT.md.

## Resume point
Done. No remaining work in this lane's assignment.
