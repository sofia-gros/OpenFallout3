# S2-VV-74 STATUS — fix lane VV-74: f3blk_00540000_o2.cpp, 13 MISMATCH rows

Lane: VV-74 (implementation/fix only; no ledger flips, no push, no PC work).
Verdicts on the fixed rows are for a later independent re-audit lane.
Started/finished: 2026-12-07 JST.

## Method (per brief)

- Every fix spec was checked against the canon body in
  `f3_decomp/src/f3staging/f3blk_00540000_o2.cpp` BEFORE applying it.
  Per-row canon extracts are saved in `vv-74/canon/<va>.txt`.
  **All 13 specs agreed with canon; no spec-vs-canon divergence was found**,
  so no spec was overridden.
- wv-b07 rows 0054b030 / 0055cc00 were NOT touched (RA-82 running).
- The three scratch crates are not git repositories (verified with
  `git status` in each), so no commits were made; the changed-file list is
  recorded below instead.

## Changed files (unmanaged scratch crates, no git)

- `step2-scratch-adep2/scratch_crate/src/predicate_users.rs` (fix + doc)
- `step2-scratch-adep2/scratch_crate/tests/trace_tests.rs` (corrected test)
- `step2-scratch-cparent/crate/src/f54_a.rs` (2 fixes + 2 tests)
- `step2-scratch-cparent/crate/src/f54_b.rs` (2 fixes + 2 tests)
- `step2-scratch-reatk-b1-540000/src/g1a.rs` (fix)
- `step2-scratch-reatk-b1-540000/src/g1b.rs` (2 fixes)
- `step2-scratch-reatk-b1-540000/src/g1f.rs` (2 fixes, shared helper)
- `step2-scratch-reatk-b1-540000/src/g1g.rs` (2 fixes)
- `step2-scratch-reatk-b1-540000/src/g1h.rs` (2 fixes)
- `step2-scratch-reatk-b1-540000/src/g1i.rs` (fix, new input field)
- `step2-scratch-reatk-b1-540000/src/tests.rs` (1 corrected assertion + 5 tests)
- `step2-scratch-reatk-b1-540000/src/tests2.rs` (5 tests)

## Per-row disposition

### VV-72 rows (8)

1. **005552e0 (adep2, `sub_value`)** — Canon (extract lines: pred==0 →
   unk709==0 ? 0x0E : 0x0F; pred≠0 → unk709==0 ? 0x10 : 0x11) confirms the
   VV-72 spec. Fix: pred==0 branch `lookup(flag ? 0x0F : 0x0E)`, pred≠0
   branch `lookup(flag ? 0x11 : 0x10)`; doc comment corrected to match.
   Test: the pre-existing `sub_value_lookup_args` encoded the transposed
   matrix — corrected to canon values; it is the discriminating test
   (old code returns 0x10 for (pred 0, flag true) and 0x0F for
   (pred 1, flag false); canon wants 0x0F / 0x10 respectively).
2. **00547130 (cparent, `dispatch_by_kind`)** — Canon: `unsigned kind =
   item->kind + 1` compared against `unsigned char` params (int promotion;
   255+1=256 matches nothing). Fix: `kind = (*it as u32) + 1`, compare vs
   `first as u32` / `second as u32`, else-if order unchanged.
   Test `t_dispatch_promotion`: kind 255 with first=0/second=1 → no slot
   call (old wrapping form falsely emitted slot13); kind 254/first=255 →
   slot13; kind 0/second=1 → slot12.
3. **005471f0 (cparent, `save_by_category`)** — Canon one-liner:
   `item->category + 1 == category` with the same promotion. Fix:
   `(it.0 as u32) + 1 == category as u32`. Test
   `t_save_category_promotion`: (255, kind 2) with arg 0 → no save (old
   form saved); (254, 2) with arg 255 → save; (254, 1) → no save.
4. **005414b0 (cparent, `swap_record_14b0`)** — Canon is ONE function:
   v04 (u32), then v08..v16 (8 × u16), then v18/v1c/v20 (u32), in that
   order. Fix: signature now `(dwords: &mut [u32; 4], words: &mut [u16; 8])`
   (pre-fix words param was `[u8; 8]` and discarded); the function swaps
   dwords[0], all 8 words, then dwords[1..4]; the separate
   `swap_record_14b0_words` was deleted (no other callers existed).
   Test `t_swap_record_14b0`: all 4 dwords and all 8 words byte-swapped.
   Discriminability note (honest): the swaps act on disjoint fields, so the
   canon ORDER is not observable in the final state; what the test
   discriminates is the actual defect — the pre-fix single function left
   the words untouched.
5. **0055c7d0 (cparent, `find_by_ptr`)** — Canon loop: returns 0 only at
   the sentinel (no next AND no item) or when the advance reaches null; a
   null-item node with a successor is skipped. Fix: iterate
   `items.iter().flatten()` (skips None), return on key match, None only
   after the whole list. Test `t_find_by_ptr_skips_null`:
   `[None, Some(7)]` key 7 → Some(7) (pre-fix returned None);
   `[None, Some(7)]` key 9 → None.
6. **00554dc0 (reatk g1a, `npc_calc`)** — Canon tail: `if (m130) { if
   (v30()) call(unk14, 0); } else call(0,0)` — class present + v30 false →
   NO call. Fix: when `class_present && !ai_flag`, emit nothing (the
   class-absent "ai:0,0" arm is unreachable after the early return, kept
   as-is). Test: the pre-existing `calc_special_clamp_and_points`
   asserted the buggy "ai:0,0" event — corrected to assert NO "ai:" event;
   added `vv74_calc_ai_call_only_when_flag` for the true arm ("ai:77").
   Discriminability: via the corrected assertion (mutation-verified); the
   new true-arm test alone is not discriminating (that arm was already
   correct) — recorded honestly.
7. **0055dbc0 (reatk g1b, `quest_load`)** — Canon: (1) script-chunk arm
   `if (item) { item->Load; continue; }` — without an item it falls
   through to the advance call, which can break the loop; (2)
   `unsigned char itemIndex`, SetIndex then increment (wraps 255→0).
   Fixes: `consumed = item` in the script arm; `QuestLoadState.item_index`
   u32 → u8 with `wrapping_add(1)`. Tests:
   `vv74_quest_script_chunk_without_item_advances` (SCDA, no item,
   next_ok=false, followed by EDID → EDID never read; with an item, SCDA
   is consumed and EDID is read) and `vv74_quest_item_index_wraps_u8`
   (256 stage items → final index 0, events item:new:0 … item:new:255;
   pre-fix counter reached 256).
8. **00550950 (reatk g1f, `creature_copy`)** — Canon: the fallback is a
   local default creature whose ONLY preset is
   `combatStyle = FUN_004aaeb0()`; no race/class, no SetFlag(0x400), and
   the reset branch is not evaluated for it (else-arm only). Fix:
   `select_template` gained a `FallbackKind`; creature fallback now emits
   "template:fallback", "fallback:default-creature", "preset:combat-style"
   instead of the NPC events. NPC fallback unchanged. Test
   `vv74_creature_copy_fallback_is_default_creature`: asserts the new
   events and the absence of "fallback:race-class" / "setflag:1024" /
   "template:reset:0".

### RA-83 rows (5, all reatk-b1)

9. **00555db0 (g1i, `equip_all`)** — Canon: `bAllowed = AllowChanges(false)`
   returns the actual prior state; the callee body is in the same canon
   file (line 29502: `old = !(tls.flags & 1)`), and the closing
   `AllowChanges(bAllowed)` restores it. Fix: new input
   `EquipIn.prior_allowed`; `saved_old = inp.prior_allowed` when a6 is
   false (was hard-coded false). Test
   `vv74_equip_all_restores_prior_allowed_state`: prior true →
   "allow:restore:true" (pre-fix always false); prior false →
   "allow:restore:false"; a6 true → no allow events.
10. **00559110 (g1h, `eye_swap`)** — Canon confirms both divergences:
    (1) only the lighting fast path returns; the new-property path falls
    through to the GetObjectByName hide section; (2) the child scan
    assigns `spLeftEye = pobj->IsGeometry()` on every name match (last
    match wins, including a clearing non-geometry match). Fixes: scan
    assigns `left = *is_geo` / `right = *is_geo` per match; the
    NewProperty path now runs the hide-by-name step before returning.
    Tests `vv74_eye_swap_new_property_falls_through_to_hide` (property:new
    + hide:left + hide:right, outcome NewProperty) and
    `vv74_eye_swap_last_name_match_wins` (children Left-geo, Right-geo,
    Left-non-geo → NoPair, no texture work; pre-fix outcome was
    NewProperty).
11. **0055a790 (g1f, `npc_copy` via `select_template`)** — Canon:
    pTemplate = self seam result, overwritten by pSource only when its
    type is 0x2A; the `FUN_005b8480() && !FUN_0044f5d0() → Reset(0)` branch
    is evaluated on the SELECTED template. Fix: `select_template` now
    resolves the selected template (type-matching source > self template
    > fallback) and evaluates the reset branch on it; new input
    `self_flag_ok` on both copy inputs carries the self template's
    flag-query result (the port previously discarded `self_has_data` with
    `let _ =` and only ever tested the source). Test
    `vv74_npc_copy_reset_on_selected_template`: type-mismatched source +
    self template with has_data && !flag_ok → "template:reset:0" (pre-fix:
    none); self flag_ok=true + source that would trigger → no reset
    (pre-fix: reset, wrong object); NPC fallback shape re-asserted.
12. **0055b110 (g1g, `npc_load2`)** — Canon: `float fOldHairColor =
    uiHairColor; … fOldHairColor != uiHairColor` — both sides compared as
    f32. Fix: `(hair_col_old as f32) != (hair_col_new as f32)`. Test
    `vv74_npc_load_hair_colour_float_compare`: old 0x01000001 vs new
    0x01000000 differ as u32 but both convert to 16777216.0f32 → change
    bit 8 NOT set (pre-fix set it); 0x01000002 vs 0x01000000 (16777218.0
    vs 16777216.0) → bit 8 set.
13. **0055b750 (g1g, `facegen_load`)** — Canon: `(sub30.unk04 & 1) !=
    (unsigned char)b` — integer compare. Fix:
    `(flags_bit1 as u32) != (sex_byte as u32)` (was bool-normalised).
    Test `vv74_facegen_sex_byte_integer_compare`: flag bit set + sex byte
    2 → changed (pre-fix: not changed); bit set + byte 1 → unchanged.

## Test evidence (own runs, this lane)

All runs: `flock -w 1800 ~/workspace/.cargo-build.lock`,
`CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` under `vv-74/`
(deleted after the runs, as were the mutation copies). Logs in
`vv-74/test-*.log`; counts read from those logs only:

- cparent crate: **64 passed, 0 failed** (RA-83 baseline 60; +4 new tests).
- adep2 crate: **21 passed, 0 failed** (baseline 21; the corrected
  `sub_value_lookup_args` is among them).
- reatk-b1 crate: **40 passed, 0 failed** (baseline 30; +10 new tests,
  including the corrected `calc_special_clamp_and_points` assertion).

### Mutation (discriminability) check

Each crate was copied to `vv-74/mutation*`, the fixes reverted to the
pre-fix semantics there, and the suites re-run (logs
`vv-74/test-mutation-*.log`; copies deleted after):

- cparent reverted: **60 passed, 4 failed** — exactly the 4 new tests
  (t_dispatch_promotion, t_save_category_promotion, t_swap_record_14b0,
  t_find_by_ptr_skips_null).
- adep2 reverted: **20 passed, 1 failed** — `sub_value_lookup_args`.
- reatk-b1 reverted: **30 passed, 10 failed** — 9 of the 10 vv74 tests
  plus the corrected `calc_special_clamp_and_points`. The one vv74 test
  that also passes on pre-fix code is `vv74_calc_ai_call_only_when_flag`
  (the ai_flag=true arm was already correct; 00554dc0's discriminating
  assertion is the corrected one in `calc_special_clamp_and_points`, as
  noted in row 6 above).

So every row has at least one test that fails on the pre-fix shape and
passes on the fixed shape, with the two honest qualifications recorded
in rows 4 (swap order unobservable; the ignored-words defect is what is
discriminated) and 6 (which test carries the discrimination).

No execution-risk stop occurred. No ledger, inventory, or STEP2-STATUS
was modified by this lane; no push; no PC work.
