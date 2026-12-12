# S2-RA-NEXTWAVE-B002-2 — STATUS (light independent re-audit of 3 fixed rows, VM-only, read-only) — DONE

Re-audit of the 3 FAIL rows from RA-NEXTWAVE-B002 after FIX commit **66d307d**
(branch nextwave-b002-draft, clone step2-scratch-nextwave-b002/work).
Draft tree NOT modified (verified clean, HEAD=66d307d at end of audit).

## Headline: PASS 3 / FAIL 0 — B002 flip-eligible total becomes 25 (22 + 3)

## (1) Signed %i element — VERIFIED element-by-element
Ledger traces read directly by this lane (audit/chunks/ledger-G017.tsv):
- :314 (006d1320): `FUN_006cd570("DEFAULT: Unknown global data type %i in FinishLoadGlobalData()", type)`, type = unsigned int.
- :315 (006d1c50): `FUN_006cd570("SAVELOAD: Unknown global data type %i in SaveGlobalData()", type)`, type = unsigned.
- :316 (006d2250): `FUN_006cd570("DEFAULT: Unknown global data type %i in RevertGlobalData()", type)`, type = unsigned int.
Canon bodies in step2-scratch-nextwave-b002/bodies/{006d1320,006d1c50,006d2250}.txt
agree verbatim. C %i on the unsigned argument = signed reinterpretation.
Port now formats `data_type as i32` in all three format! calls — Rust's
two's-complement `as` cast is exactly that reinterpretation:
- 0xFFFFFFFF -> "-1": pinned by the new test for Save and Revert (full
  strings "SAVELOAD: Unknown global data type -1 in SaveGlobalData()",
  "DEFAULT: Unknown global data type -1 in RevertGlobalData()"), green.
- 0x80000000 -> "-2147483648": pinned for FinishLoad and Revert (full
  strings), green.
- Small values: for any value < 2^31, `as i32` is the identity, so %i and
  %u agree — proven in the running suite by the pre-existing tests
  (77 -> "77" Save, 55 -> "55" FinishLoad, 999 -> "999" Revert, all full
  strings, all green). Note: the literal value 7 never reaches the log in
  any dispatcher (Save/Revert dispatch it to a handler; FinishLoad returns
  false silently), so 77/55/999 are the correct small-value witnesses.

## (2) Everything else unchanged — VERIFIED via the FIX diff
`git show 66d307d`: exactly 1 file (crates/fo3_save/src/global_data_dispatch.rs),
26 insertions / 3 deletions = the 3 format sites (each `{data_type}` ->
`{}` + `data_type as i32`) plus the new test (20 lines). No other hunk.
The current file was also read in full and re-checked against canon:
- Save: cases 0-11 + 1000, handler per type and order as canon body
  (1,2,3,4,5,6,7,0,8,9,10,11,1000 — match arms, order irrelevant to trace),
  all return true; default logs + false. Exact.
- FinishLoad: only 2/5/6/10 call handlers and return true; 0/1/3/4/7/8/9/11/1000
  return false with NO log; default logs + false. Exact vs canon body.
- Revert: type 3 flag gate (`if !flag return false` before the no-arg
  handler) present and first; types 1/8 return false; 0/2/4/5/6/7/9/10/11/1000
  handlers with data (7 and 3 no-arg) return true; default logs + false. Exact.
- Log templates character-exact in all three (prefix SAVELOAD:/DEFAULT:,
  function names, parentheses) — unchanged by the fix.

## (3) New test literals + pre-fix evidence — VERIFIED, independently reproduced
- Test `unknown_type_logs_signed_value` literals ("-1", "-2147483648") are
  derived from %i semantics on 0xFFFFFFFF / 0x80000000, independent of the
  implementation (they are the canon strings, not fitted outputs).
- Caveat on the FIX lane's own evidence: its prefix-test.log file is
  **0 bytes** — the pre-fix failure survives only as quoted text in its
  STATUS. This lane therefore reproduced it independently: a local clone
  at 66d307d with ONLY the 3 format sites reverted to `{data_type}`
  (diff = exact inverse of the fix's format hunks) fails the new test with
  left = ["... type 4294967295 in SaveGlobalData()",
  "... type 2147483648 in FinishLoadGlobalData()",
  "... type 4294967295 in RevertGlobalData()",
  "... type 2147483648 in RevertGlobalData()"] — character-identical to the
  FIX lane's quoted left side. Evidence SOUND.
  Log: step2-scratch-ra-b002-2/prefix-repro.log.

## (4) Scoped suite re-run by this lane — REPRODUCED
flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR
(step2-scratch-ra-b002-2/target, deleted after the run):
`cargo test -p fo3_save` = **27 passed / 0 failed** (22 lib incl. the new
test + 5 integration roundtrip + 0 doc) — exactly the FIX lane's 27/0.
Log: step2-scratch-ra-b002-2/test.log. No EDQUOT encountered.

## Per-row verdicts
| VA | ledger:line | verdict |
|---|---|---|
| 006d1320 | ledger-G017.tsv:314 | PASS |
| 006d1c50 | ledger-G017.tsv:315 | PASS |
| 006d2250 | ledger-G017.tsv:316 | PASS |

All 3 rows are flip-eligible. B002 total: 22 (prior audit) + 3 = **25**.
