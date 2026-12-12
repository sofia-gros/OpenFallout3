# S2-INT-32 — PC integration lane (int6)

Started: 2026-12-06 00:27 JST (lane start)
Tree: A:\Project\openfo3-int6, branch port/int-20261205
Required base: 31ec5b8188b5dd20ceebcb710fdfdaef8437d621 (clean tracked tree; INT-31 untracked leftovers allowed)
Merges (local only, NO PUSH), linear chain in order:
1. 3dd74a3b7fdeeae624489327c649f4e0e9c66113 (port/s2-w70, BESPOKE-8D1A: extra_data.rs +574/-97)
2. e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08 (port/s2-w71, BESPOKE-8D1B + L603 fix: extra_data.rs +1019/-192 then +35/-1)
Expected contained verified-PASS after both: 5,441 + 8 + 10 = 5,459

## Expected smokes
- Baseline (pre-merge): fo3_gamebryo_core 400 passed / 0 failed (INT-31 final)
- After merge 1: fo3_gamebryo_core 415 passed / 0 failed (400 + 15 bespoke8d1a), zero names lost
- After merge 2: fo3_gamebryo_core 429 passed / 0 failed (415 + 13 bespoke8d1b + 1 NaN fix), zero names lost
- After both: FULL all-crate smoke, every crate green vs INT-31 final counts plus gamebryo_core delta; all other crates unchanged

## Conflict rule
- Default: any conflict = ABORT, leave clean, report exact shape. Do NOT hand-resolve.
- ONE exception: single-hunk EOF append-vs-append of uniquely-named TEST MODULES in one shared file, both sides append-only, production region auto-merged cleanly — may resolve in-lane by sequential concatenation (existing modules first in merge order, then incoming), ONLY with proofs (a) production region byte-identical to auto-merge result (resolved minus other side's test block line-identical to incoming version, or equivalent described), (b) every expected test module present exactly once, (c) no conflict markers, (d) post-merge name-list smoke passes zero names lost. If ANY proof fails, abort and report.

## Stage log
- [x] Pre-state: int6 HEAD == 31ec5b8188b5dd20ceebcb710fdfdaef8437d621 OK, branch port/int-20261205 OK, tracked tree clean (only untracked INT-31 leftovers: int31-*.txt name lists + target-int31/). Sources verified: w70 HEAD 3dd74a3b7fdeeae624489327c649f4e0e9c66113 branch port/s2-w70 OK; w71 HEAD e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08 branch port/s2-w71 OK (only untracked target-fin/target-fix in sources). Telemetry start: A: 116.4 GB free, C: 34.9 GB free (both above 30 GB floors).
- [x] Baseline reproduced EXACTLY: fo3_gamebryo_core 400 passed / 0 failed; name list int32-base-core-names.txt = 400 names, set-identical to INT-31 final (int31-m2-core-names.txt, normalized). Private target dir: A:\Project\openfo3-int6\target-int32. Sources fetched LOCALLY into refs/int32/w70 (3dd74a3b) + refs/int32/w71 (e93e54ce); int6 HEAD/clean unchanged after fetch.
- [x] Merge 1 CONFLICT — single hunk only, resolved under the pre-authorized EOF append-vs-append exception (see below): merge commit cdb502d5e3df423282b4ec570c6af8824e60955d (parents 31ec5b8 + 3dd74a3b). Resolved vs HEAD diff = extra_data.rs +574/-97 EXACTLY as expected; resolved vs incoming = +162/-0 (HEAD-side bespoke8a addition) exactly.
- [x] Merge 1 smoke: fo3_gamebryo_core 415 passed / 0 failed EXACT. Name list 400 -> 415, lost 0, added exactly the 15 extra_data::bespoke8d1a_tests names.
- [x] Merge 2 CLEAN, no conflict (exception NOT needed for merge 2): merge commit b373511146331af3c3f9fe3a118abb5e2af7fd31 (parents cdb502d + e93e54ce); diff extra_data.rs +1053/-192 (8D1B +1019/-192 and L603 fix +35/-1, net of the one already-present shared line). Smoke: fo3_gamebryo_core 429 passed / 0 failed EXACT. Name list 415 -> 429, lost 0 (also lost 0 vs the 400-name baseline), added exactly 14 extra_data::bespoke8d1b_tests names (13 bespoke8d1b + the NaN fix test water_zone_map_add_nan_reading_never_becomes_current).
- [x] Final full all-crate smoke at HEAD b373511 (whole-workspace cargo test, private target dir target-int32) — ALL GREEN, 42 test-result lines, every one "ok", 0 failure lines:
  bsa 5/0; combat 108/0 (105+3); esm 385/0 (348+9+1+6+8+5+6+2+0); gamebryo_core 429/0; navigation 3/0; nif 118/0; physics 24/0 (21+1+2); render 73/0 (lib 72 + integration 1); save 17/0 (12+5); script 42/0; testbed 0/0; ui 220/0 (217+1+2); vfs 8/0 (1+7); viewer 54 passed / 0 failed (53 + 1 ignored, +1 integration); doc-tests all 0/0 (render doc 1 ignored).
  Every INT-31 final count matched exactly, plus the gamebryo_core delta (+29 across both merges); all other crates unchanged.
- [x] Final state: int6 HEAD b373511146331af3c3f9fe3a118abb5e2af7fd31, branch port/int-20261205, tracked tree clean (only untracked lane scratch: int31/int32 name lists + logs + target-int31/ + target-int32/). NO PUSH performed. Telemetry final: A: 112.7 GB free, C: 34.9 GB free (both above 30 GB floors).

## Conflict-exception usage
- Merge 1: USED (coordinator round-trips: 0). Conflict shape: ONE hunk only, in crates/fo3_gamebryo_core/src/extra_data.rs, markers at lines 13428 / 13529 / 13782 of 13784 (EOF). HEAD side = mod bespoke8a_get_or_create_tests body (100 lines, appended at EOF by INT-31 merge 1); incoming side = mod bespoke8d1a_tests body (252 lines, appended at EOF by w70); both share the trailing suffix ["    }", "}"] and the preceding #[cfg(test)] line. All other content auto-merged cleanly (only unmerged path was extra_data.rs).
- Resolution: sequential concatenation — auto-merged prefix, then #[cfg(test)] + bespoke8a block + shared suffix, blank line, #[cfg(test)] + bespoke8d1a block + shared suffix. Resolved file 13,785 lines.
- Proofs recorded (script A:\tmp\int32_resolve.py, run in check mode then write mode):
  (a) Production region untouched: resolved prefix (lines 1..13426, everything before the first module's #[cfg(test)]) is byte-identical to the auto-merge result (sha256 of prefix lines 24054b246b3bf6557c87b7733e490971349aebebd6ee698ae8814e8293d1b633, taken from the conflicted file itself; resolution only rewrote the region after it). Tail-segment equalities: HEAD version's tail == [cfg]+HEAD block+suffix EXACTLY (103 lines); incoming version's tail == [cfg]+incoming block+suffix EXACTLY (255 lines). Prefix vs incoming prefix diff = +58/-0 in exactly 1 hunk = HEAD-side's sole production addition (set_package, line ~4626). Post-commit cross-checks: resolved-vs-HEAD diff = +574/-97 (the incoming commit's exact expected diff); resolved-vs-incoming diff on extra_data.rs = +162/-0 (HEAD-side's exact bespoke8a addition).
  (b) Every test module present exactly once in resolved file: add_link_position_tests 1, bespoke_get_or_create_tests 1, bespoke7_get_or_create_tests 1, bespoke8a_get_or_create_tests 1, bespoke8d1a_tests 1; order bespoke8a (line 13428) before bespoke8d1a (line 13532) = merge order.
  (c) No conflict markers anywhere in resolved file (asserted in script; git status showed the path staged clean as M, no UU).
  (d) Post-merge name-list smoke PASSES: fo3_gamebryo_core 415 passed / 0 failed; name list 400 -> 415, LOST 0, ADDED exactly the 15 extra_data::bespoke8d1a_tests names.

## Result: COMPLETE
- Merge 1: cdb502d5e3df423282b4ec570c6af8824e60955d (31ec5b8 + 3dd74a3b, BESPOKE-8D1A, extra_data.rs +574/-97). One EOF append-vs-append conflict in extra_data.rs, resolved in-lane under the pre-authorized exception with all proofs recorded above; coordinator round-trips 0. Smoke core 415/0, names +15/-0.
- Merge 2: b373511146331af3c3f9fe3a118abb5e2af7fd31 (cdb502d + e93e54ce, BESPOKE-8D1B + L603 fix, extra_data.rs +1053/-192). CLEAN, no conflict. Smoke core 429/0, names +14/-0 (also -0 vs baseline).
- Contained verified-PASS: 5,441 + 8 (BESPOKE-8D1A) + 10 (BESPOKE-8D1B) = 5,459 CONFIRMED.
- Ready for EXE-27 dispatch from int6 HEAD b373511146331af3c3f9fe3a118abb5e2af7fd31 (coordinator builds the exe; this lane did not).
