# S2-ADEP2 STATUS (coding lane, VM only)

Updated: 2026-12-07 05:00 JST start; drafting in progress.

## Targets (15) — determination method
Source 1: step2-scratch-hold-cluster/cluster_a.tsv rows for callees
004487d0 (8 sole-blocked) and 0054a930 (7 sole-blocked); its
example_blocked_row_vas lists only the first 5 of each.
Source 2: claude-adep-work/BRIEF.md chunk A2b lists the full sets
(used only as an index; no Claude code used).
Cross-check: FUNCTION-INVENTORY.tsv — all 15 in
src/f3staging/f3blk_00540000_o2.cpp, status unimplemented.
- Blocker 004487d0 (8): 00546190, 005463d0, 00546920, 00547920,
  0054a620, 0055e470, 0055ead0, 0055efa0
- Blocker 0054a930 (7): 00551130, 00554cd0, 00555180, 005552e0,
  00557cd0, 0055f490, 0055f640

## Blocker callees state
- 004487d0 and 0054a930: BOTH already drafted and landed by the
  A2 lane in step2-scratch-reatk-a2/scratch_crate (explicit_callees.rs,
  10 tests passed per its test.log). No re-draft needed; this lane
  calls them as named seams / pure predicate model.

## Canon verification
- units.json: all 15 + 2 blockers bound to
  src/f3staging/f3blk_00540000_o2.cpp (blocker 004487d0 to
  f3blk_00440000_o2.cpp). Sizes match FUNCTION-INVENTORY.
- CANON-BODIES.md vs canon file: whitespace-normalised comparison
  MATCH for 14/15. 0055f640: MD text is a strict prefix — the canon
  file chunk continues with a DIFFERENT function (005491f0) that the
  MD correctly excludes; target body itself MATCH. 00557cd0: MD exact MATCH (re-verified).
  the canon text plus trailing length only (prefix-equal). Canon
  file treated as authoritative in all cases.
- Bodies recovered: 15/15 into bodies/canon_<va>.cpp, brace
  balance 0 for all 15 (see trace_check.tsv). Total chunk lines 2297
  (includes struct declarations; 005552e0 chunk is 851 lines of
  mostly field declarations, its function body is 21 lines).

## Already-landed check (Window 125)
- BASE crates grep for all 15 VAs: 0 hits. No drafted.tsv in any
  prior lane (A1-A7/R1-R5/D1/IDENT146/B141/B1) lists any of the 15.
  Seam ledger: no entries for the 15. => 0 fully landed, 0 partial.
  All 15 are drafted fresh here; count = 15 new drafts.

## Progress
- [x] targets, blockers, canon, landed check
- [ ] MAPPING.md (before first test run)
- [ ] modules + tests, flock cargo run, grep naming check

## Final (2026-12-07)
- [x] MAPPING.md + PLACEMENT.md written before first test run.
- [x] Drafted 15/15, named_holds 0. Modules (all <=400 lines):
  chunk_loaders_a.rs 274, chunk_loaders_b.rs 230,
  predicate_users.rs 309; tests/trace_tests.rs 21 tests.
- Cargo: PATH had no cargo; used the rustup toolchain bin
  /home/hatch/.rustup/toolchains/1.99.1-*/bin inside the flock
  command string. flock waits ~0-2 s per acquisition (flock.log).
  Intermediate checkpoint: separate `cargo check --offline
  --tests` ran after the modules were written (check1.log),
  before the final test run — not merged into it.
- Re-acquisitions: 3 flock runs total. (1) check: 1 compile
  error in the TEST file (borrow error in a test closure) —
  type/test-harness class, fixed in the test. (2) check+test:
  20 passed / 1 failed — the failure was a TEST EXPECTATION
  error (mine): canon formats are %08x/%08X (width 8, zero
  padded); my expectation omitted the padding. Implementation
  was correct; expectation fixed. Breakdown: expectation 1,
  boundary 0, type 1 (the closure borrow), real bugs 0.
  (3) final test run: green.
- Tests: 21 passed / 0 failed (test.log "test result: ok.
  21 passed; 0 failed"). Private target dir deleted after.
- Byte order enumeration: applied at the 3 byteswap sites
  (00546190/005463d0/0055efa0), bytes 01 02 03 04 -> LE
  0x04030201 / swapped 0x01020304, both directions tested.
  Effect: caught nothing new (canon swap is a plain u32
  byteswap), but pinned the extra-word exclusion in 00546190
  (only the first word swaps). No row serialises a multi-byte
  integer into a byte buffer (verified, recorded in MAPPING).
- Float->int: no float->int casts exist in the 15 bodies
  (verified by reading all 15). The int->unsigned index
  conversions at 00555180/005552e0/0055f640 are documented in
  MAPPING with canon semantics preserved.
- Seams / UB hand-off: all unidentified callees are named
  seams (host traits), nothing invented. Canon UB excluded
  and recorded: negative/out-of-range table index at
  005552e0 (port returns 0; FIN must not rewire this
  data-modelled choice), null-text strlen at 0055f640
  (port treats as length 0). Blocker callees 004487d0 /
  0054a930 need NO further drafting (landed by A2).
- Naming grep over own .rs (src + tests): 0 hits for the
  banned identifier patterns. No descriptive-word partial
  matches required a judgement call.
- Placement: fo3_esm in BASE (sight-verified), see
  PLACEMENT.md in the scratch dir. Mutual calls between the
  drafted rows: data-modelled (default).
