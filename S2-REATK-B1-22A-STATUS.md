# S2-REATK-B1-22A STATUS (B1-22a, f3blk_00be0000 named_holds first 6)

- Role: drafting lane (coding only). VM only. Started 2026-12-07 03:42 JST.
- Scope (deterministic split of parent B1-22 named_holds, body_lines ascending cumulative ~11000): 6 VAs, 10,676 body lines:
  00be8410 (1631), 00be8170 (1760), 00be9590 (1766), 00be81c0 (1825), 00be9c50 (1830), 00be8e80 (1864).
  NOT touched: 00be8fd0, 00be8850 (B1-22b).
- Bodies reused from parent scratch bodies/ (no re-recovery).
- Finding: each body file is ~1,600-1,860 lines of struct field declarations; the actual
  function logic is 10-65 lines at the file tail. Offsets recovered from field names
  (unkXXXX = byte offset) and named-field positions.
- Resume point: landed-check grep running in background; then MAPPING.md, tests-first, impl.

## Landed check (pre-draft)
- PENDING (background grep over BASE crates + status/tsv files).

## Derivation / tests
- PENDING.

## Landed check (pre-draft) — RESULT
- Parent drafted.tsv: 0 of the 6 (they are the holds). BASE crates .rs grep for all
  6 VAs: 0 hits. INVERT-DIAG-STATUS.md item 10 mentions 00be8170 as an investigation
  note (axis 1->+0x1B24, 2->+0x1B28, 3->+0x1B2C), corroborating the trace; not code.
- Overlap: 0 full landings, 0 partial landings. All 6 drafted fresh in
  step2-scratch-reatk-b1-be0000a/ (fallback route: independent scratch crate).

## Derivation / tests — RESULT
- MAPPING.md written before implementation and before first test run, with
  count-first tallies, per-function preconditions, and the Window-127 boundary
  column; listed boundary cases were cross-checked against test expectations
  before running.
- Tests written from the trace BEFORE implementation (Window 93): YES.
  Test-expectation re-derivation after seeing results: YES, 2 cases, both my own
  arithmetic/logic slips in expectations, implementation matched canon in both:
  (1) 00be81c0 mode 2 with both bits set is 0 (current-bit break comes first);
  (2) 00be9590 delta -9000 case yields 4500 + (-4500) = 0, not 2250.
  Boundary-origin expectation errors: 2 (both above are boundary cases).
- Type-error fix: 1 (manual Default impl for the 256-byte keyboard array).
- Real-bug fix: 1 (00be9c50 motor conversion: Rust `as` saturates where the
  canon cast truncates through i32; impl now converts via i32. The C cast is
  formally UB for 1.0 < x < 2.0; the binary's truncated result is reproduced
  and documented in m4.rs and MAPPING.md.)
- Mid checkpoint (Window 121): cargo check run after the first module group —
  1 error (the Default issue), fixed in one batch; re-check clean.
- Final: cargo test --offline = 21 passed / 0 failed (counted from test.log
  output lines: "test result: ok. 21 passed"). flock waits: ~0 s both runs
  (requested/acquired timestamps identical in flock.log). Private target dir
  deleted after use.
- Banned-identifier grep over all drafted .rs (FUN_/DAT_/Cls_/GlobalObjectO2
  and lowercase variants): 0 hits.
- Modules: m1 55, m2 69, m3 91, m4 78, m5 107 lines (all <= 400); tests 318.

## Seams / UB handed to FIN
- Seams: force-slot3 flag + slot-3 callee (00be9590); alloc/enqueue/device +
  queue counts (00be9c50); config object, get-dir, create-dir, profile read,
  all strings (00be8e80). See PLACEMENT.md for the modelled-call classification.
- UB recorded, not reproduced: negative control index (00be9590); null event
  deref after failed alloc (00be9c50); unchecked button/idx indexing
  (00be8410/00be81c0); float->u16 conversion band (00be9c50, see above).
- DONE. Resume point: none — lane complete, awaiting FIN.
