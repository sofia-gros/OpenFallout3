# S2-RA-63 STATUS — RE-AUDIT of VV-54F (canon src/f3staging/f3blk_00480000_o2.cpp, ledger-G012)

Lane start 2026-12-07 19:10 JST. Judge lane: no port code modified, ledger NOT flipped.
Target: commit b041830 in ~/workspace/openfallout3/vv-54f/clone (on B108 draft 62276b3).
Canon read directly: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00480000_o2.cpp.
Binary checked directly: ~/workspace/openfallout3/playercam-work/Fallout3.exe, SHA-256 03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107 (matches brief).

## Adjudication 1 — row 00483b00 datum: VV-54F CORRECT, VV-54 spec WRONG
- Canon L25214: `extern float DAT_00db38b8;` directly above the body; Owner struct L25221 declares `float value, previous;`. Body L25228-29: `previous = value; value = DAT_00db38b8;`.
- Binary (verified by this lane, PE section walk): VA 0x00db38b8 → .rdata file offset 0x9b22b8; bytes `00 00 80 BF` = f32 **-1.0** exactly; followed by 4 zero bytes, then an unrelated string at +8. 0xbf800000 is not a string pointer. It is NOT a string datum.
- Applied form `previous = value; value = -1.0f` before the loop = canon exactly. Read seam: canon read call takes source + &count only (L25233) — port's no-arg read seam matches; the old seam's `remaining` argument is correctly gone. count≤0 break: canon count==0 loops forever (non-termination, outside target per UB rule) and count<0 grows remaining; the port's write-then-break deviates ONLY in that UB territory — acceptable as a non-termination guard, recorded.

## Adjudication 2 — row 0049f740: (a) drafted-match. VV-54F CORRECT, VV-54's (b) verdict WRONG
- Canon L4587-4603: `if (unk08) { if (unk08->unk04.Length()) { if (_stricmp(GetName(), src)==0) goto ret_false; } unk08->unk04.Set(newName.m_data, 0); return true; } return false;` — the length gate wraps ONLY the compare. Empty length skips the compare, then Set is called and true returned.
- Existing port (nw_b108_mid3b.rs rename_if_different, unchanged by VV-54F): None→false; Some(cur): `if !cur.is_empty() && cur.eq_ignore_ascii_case(new_name) → false`; else set_name + true. Element-for-element = canon, including the empty case. Non-application of spec #12 was correct; applying it would have created a mismatch.

## Per-row verdicts (element-level, vs canon source lines cited)
- 00491730 rand_unit — PASS. Canon L841-842: `(float)value`, double-literal product − 1.0, cast at return. Port: `(value as f64 * 4.656612873077393e-10 - 1.0) as f32`.
- 00491770 rand_fraction_le — PASS. Canon L4733: `fraction=(float)((float)value * 2.3283064365386963e-10)`, then `<= threshold`. Port identical shape.
- 0048fdf0 gamma_rebuild_ramp — PASS. Canon L18353-59: mirror=gamma first, dirty=0, `float x = i/255.0`, `float v = pow(x, gamma)`, ramp `(ushort)(v*65535.0+0.5)`, single SetGammaRamp after loop. Port: mirror before dirty=0, x/v f32-truncated with pow in f64, ramp from f64(v), single apply after loop.
- 00483b00 copy_chunks — PASS (see Adjudication 1; count≤0 guard deviates only in canon-UB territory).
- 0049faa0 chain_process_all — PASS. Canon L1715-27: do-while re-reading the single item field each iteration, null item → true, Process false → return false. Port re-read seam loop matches.
- 00494150 release_global_once — PASS. Canon L4763-69: two separate guarded blocks — cleanup call under first if, then re-check, Release + clear under second if. Port: cleanup() before recheck, release() inside recheck before clearing.
- 00491840 four_copy — PASS. Canon L3939-44: leading call with the global precedes the 4 copies in order (vtable assign = representation, exempt). Port prepare() seam first, then copies 0,1,2,3.
- 0049b050 apply_xform — PASS. Canon L3916-21: GetXform called twice, pos from 1st, rot from 2nd, apply called with the reference. Port identical.
- 0049b1d0 apply_node_xform — PASS. Canon L11879-81: GetNode called twice (position via 1st, rotation via 2nd), apply called with the object. Port identical.
- 0049c950 queue_and_notify — PASS. Canon L3664-65: push call, then notify call whose first argument is the virtual call's result; the second argument is an uninitialised local = canon UB, recorded only and correctly unmodelled (per brief). Port: push(); value = virtual_value(); notify(value).
- 0049e250 all_items_ok — PASS. Canon L2399-2408: short-circuit `!node || !owner || !owner-check-call` → false; null item breaks loop → true; predicate called with constant `true`, false → return false. Port: owner_check closure evaluated in that order, Option items with None→break-to-true, pred(true).
- Data 00f4ca28 LIP weights — PASS. Port table (16×f32) matches ledger-G012 record exactly AND this lane's direct binary extraction at VA 0x00f4ca28 (file offset 0xb4ac28): 0.7, 0.95, 0, 0, 0, 0.4, 0.4, 0, 0.6, 0, 0, 0.6, 0.95, 0.2, 0.2, 0.4 (f32 bit patterns identical).
- Data 0106f2f8 misc-stat names — PASS. Port table (26 names, in order) matches ledger-G012 record exactly AND this lane's direct binary extraction via the pointer array at 0x00f4ca80: 'Quests Completed' … 'Mysterious Stranger Visits', all 26 strings identical in content and order.

## Summary
- 13/13 re-verified applied fixes/data rows: PASS. 0 MISMATCH.
- 0049f740: (a) drafted-match — feeds the partial flip as a PASS; VV-54's (b) verdict for this row is overturned.
- Total rows this lane judges PASS: 14 (13 VV-54F items + 0049f740).
- Untouched dispositions stand as recorded in the brief (49 (a) by VV-54; 154 stub rows = implementation backlog; 2 special-classification candidates coordinator-accepted). This file does NOT complete.

## Test leg
- DONE by this lane: `cargo test -p fo3_esm --test nw_b108_tests` in the vv-54f clone, under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under ~/workspace/openfallout3/ra-63/ (deleted after the run). Result: **15 passed, 0 failed** (independently reproduces VV-54F's 15/15). Only pre-existing lib warnings.
