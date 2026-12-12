# S2-RA-83 STATUS — independent re-audit of f3blk_00540000_o2.cpp, VV-72 "match" rows outside wv-b07 (66 rows)

Lane: RA-83 (judge only; no port edits, no ledger flips, no push, no PC work).
Canon read directly: `f3_decomp/src/f3staging/f3blk_00540000_o2.cpp` (51,339 lines; per-VA extracts in `ra-83/work/<va>.txt`, extracted from the canon file by RA-83, port side from the scratch crates).
Scope (from `vv-72/classification.tsv`, stage2_verdict=match): cparent 38 + adep2 14 + reatk-b1 13 + reatk-a2 1 = **66 rows**. Full per-row table: `ra-83/judgments.tsv`.

## Result: PASS 60 / MISMATCH 5 / HOLD 1

### MISMATCH (5) — fix specs for the implementation lanes

- **00555db0** (reatk-b1, g1i.rs `equip_all`): the `AllowChanges(false)` seam return is hard-coded — `saved_old = false` whenever a6==0. Canon: `bAllowed = AllowChanges(false)` returns the *actual* prior TLS allowed state `!(tls.flags&1)`, and the closing `AllowChanges(bAllowed)` restores exactly that. For a prior state of "allowed" the port restores with `false` (sets the inhibit flag) where canon restores `true`. FIX: carry the prior allowed state as an input and use it as `saved_old`.
- **00559110** (reatk-b1, g1h.rs `eye_swap`): two divergences.
  1. After the new-texturing-property path (texture loaded, no lighting fast path), canon does **not** return: it falls through to the hide-by-name section (`GetObjectByName("FaceGenEyeLeft"/"FaceGenEyeRight")` → `FUN_00ade300(obj,false,false)` each if found). Port returns `EyeOutcome::NewProperty` without the hide step. FIX: run the by-name hide step before returning NewProperty (as the NoTexture path already does).
  2. Child scan: canon assigns `spLeftEye = pobj->IsGeometry()` / `spRightEye = ...` on **every** name match, so a later same-named non-geometry child clears the eye pointer. Port only ever sets `left/right = true` (`name == ... && is_geo`). FIX: assign per match (last match wins, including null).
- **0055a790** (reatk-b1, g1f.rs `npc_copy`/`select_template`): the `else if (pTemplate->kData.FUN_005b8480() && !FUN_0044f5d0()) Reset(0)` branch is evaluated only against the *source* object (`source.has_data`/`flag_ok`). Canon evaluates it on the **selected template**, which is the self template when the source is absent or its type is not 0x2A; the port discards `self_has_data` (`let _ =`) and never evaluates the branch for the self-template case (and evaluates the wrong object when a type-mismatched source is present). FIX: carry has_data/flag_ok for whichever template is selected and evaluate the reset branch on it.
- **0055b110** (reatk-b1, g1g.rs `npc_load2`): hair-colour change compare loses canon's float conversion. Canon: `float fOldHairColor = uiHairColor;` then `fOldHairColor != uiHairColor` — both sides compared as **float** (f32). Port compares `hair_col_old != hair_col_new` as u32. For colour words ≥ 2^24 that differ only below f32 precision, canon reports "unchanged", port sets `changed |= 8`. FIX: compare `(hair_col_old as f32) != (hair_col_new as f32)`.
- **0055b750** (reatk-b1, g1g.rs `facegen_load`): sex-byte change compare is normalised to bool in the port: `flags_bit1 != (sex_byte != 0)`. Canon compares integers: `(sub30.unk04 & 1) != (unsigned char)b`. When the flag bit is set and the stream byte is ≥ 2, canon sets `changed = true`, port does not. FIX: compare `(flags_bit as u32) != (sex_byte as u32)`.

### HOLD (1)

- **0055ac50** (reatk-b1, g1h.rs `head_packet`): every other element traces equal (gates; not-ready child scan with attach→ready+break; packet flags fallback when packet flags 0 and ref flags present and non-empty; 8 iterations of primary/secondary/name adds with per-iteration node add under the global flag; enabled = global flag; apply prev then current). The one unverifiable element is the 4-char key-name compare: canon calls `FUN_00c020cb(key->Name(), &DAT_00de4f84, 4)` and keeps the child when it returns 0; the port implements this as a case-**insensitive** 4-byte compare (`eq_ignore_ascii_case`). The body of FUN_00c020cb is not present in the f3_decomp staging files searched (`f3blk_00c00000_o2.cpp`, `_o2_2`, `_o2_3`, `_od`, `_od_2` — no occurrence), so its case sensitivity cannot be confirmed from canon text. HOLD until the callee's compare semantics are established (binary/CRT identification); if it is a case-sensitive strncmp-family function this row becomes MISMATCH, if strnicmp-family it becomes PASS.

## PASS (60) — element-trace notes (abridged, per row)

cparent (38/38 PASS):
- 00541d20 sparse u32 swaps at dword indices 0,5,6,10–16,20 = offsets 00,14,18,28,2C,30,34,38,3C,40,50, ascending, others untouched.
- 00542b30 do-while exactly 15, non-null entries processed in order with (a,b).
- 005451e0 store-on-change only; value≠0 → slot18, else slot19, both arg 0x80000000.
- 00546b10 single virtual call at vtable byte offset 0x494 with `this`. 00546b30 single `Apply(this)` call (port comment says offset 0x494; canon places Apply in the slot after Slot494 — comment-only discrepancy, the call itself and its argument match; not a computation element).
- 00547180 list walk, non-null item → Apply(value) (slot 13).
- 005471b0 search: stop at null node/null entry; tag promoted to unsigned int, +1, == wanted (255+1=256 never matches) — port uses u32 promotion, correct (contrast VV-72's MISMATCH on sibling 00547130, which is not in this scope).
- 00547c50 15 u32 swaps in order; 00547cd0 4 u16 swaps in order; 00547d00 u16 a,b,c swapped, +0x06 word untouched, then u32 d,e,f,g.
- 00548350 item-count/triple compare, then string-count gate with `else if !diff` strcmp loop, then `diff || flag00` — port structure identical.
- 0054a3b0 12-group walk: right-empty → true, flag/value differ → true, trailing non-null node on either side → true; null other → true.
- 0054a860 component at +0xB0 Reset() (slot 4). 0054a8a0 / 0054a8d0 0x2B gates with flag bits 0/4/18 and 0/6 respectively, exact.
- 0054ae40 id equality gate, then target non-null, then Fn464(flag).
- 0054baf0 `index < count && ptr` short-circuit, store float at +0x08.
- 0054bcf0 position = value (3 floats). 0054bd10 f32 squares summed in f32, sqrt in f64, narrowed to f32 — matches canon `(float)sqrt(float square)`. 0054bd40 vector returned by value. 0054bdd0 code set {A9,AE,AF,B0,B1}.
- 0054d230 swap +0x10 first, then dwords [0..3]; 0054d260 swap +0x14 first, then 4-dword array.
- 0054d4a0 `(value-32) as u32 <= 13 || value == -1` (wrapping sub), store then MarkChanged(2).
- 0054dbc0 `(int)(float)floor(v08(arg))` — f64 floor of the f32 seam value, truncation cast; out-of-range cast is canon UB, excluded and documented in the draft.
- 0054deb0 / 0054df30 bit-8 gates on the +0x34 word, inverse of each other, value at +0x128.
- 005515e0 wrapping u32 add, then MarkChanged(0x80000000). 00554cb0 override-or-fallback pick. 00555900 two-hop link→next→result with both null checks.
- 00555c10 two smart-pointer fields assigned null in order 1A4, 1A8 (release via NiPointer assignment seam).
- 005573d0 checksum: rows (0,1) then (2,3); products truncated to i16 before the i16 sum, `word += (u16)(sum*4)` wrapping in u16, result + 21, high half zero.
- 0055c7b0 flags |= 1, barrier, MarkChanged(2), state = 0, in order.
- 0055ca80 max-scan: loop condition node && (next || data); active-only u8 max; store only if best > maximum. (Node with data null but next non-null dereferences null in canon — UB path, excluded; port's break condition is equivalent on every defined path.)
- 0055cbd0 first key match, null entries skipped. 0055f040 interleaved pair swaps then last. 0055f5e0 stop at null item, match on field +0x0C. 0055f610 break at null data, match on id.

adep2 (14/14 PASS):
- 00546190 ATAD size-8 gate, read 8, swap only `value` when big-endian (extra word raw), FKRP → true, advance-fail → true, tag 0 → true.
- 005463d0 size-4 gate, zero-initialised word read with size arg 0, swap when flag set, advance-fail breaks to true.
- 00546920 all tag constants verified (ATAD/CKRP/ADTC/TFPE + DFPE,2FPE,RHCS,ADCS,XTCS,ORCS,VRCS + FKRP); size gates 3 and 1; ADTC requires the condition set; the seven function tags log + return false when function data is missing.
- 00547920 QOBJ id read into owner word; MANN count≠0 → read + set-inner + return; count==0 → free-if-present, then clear ptr, w06, w04 in canon order; advance/next-tag tail returns on failure or tag 0.
- 0054a620 IDSC branch re-gets the tag for FDSC (port re-calls next_tag in the else-if, as canon), advances ignored in both branches, CDSC sort byte read + add → true, else entry deleted; missing-sound log on null cast only when id ≠ 0.
- 00551130 form/owner/contains gates in order; predicate 0 → !(flags&2), 1 → !(flags&4), else false.
- 00554cd0 predicate (on the this−0xDC base object, seam input) == 1 → global A else global B.
- 00555180 type 7 only; value==0 with sub-object → index = (unsigned)predicate, ≤1 → values[index] else 0.0; otherwise value; other types → other field.
- 00557cd0 list allocated first; equipment slots 0..20, previous = accepted slot-2 bound only, previous-check called before the (always-empty) seen check as in canon, model pushed when present; weapon model pushed when present.
- 0055e470 INDX gate; size 8 → store b1 then b0; else 2-byte read into &b0 (b0,b1 in memory order).
- 0055ead0 single switch: ORCS ref field 8 / VRCS field 0x0C / ADCS text with chunk size / RHCS header read + swap-if-flag / TDSQ word264 stored before the size-1 self read / DSLS-RVCS re-tag with create-or-name (0x200 read); advance-fail → false; '0MAN' → word70 + second advance gate.
- 0055efa0 QSTA gate; zeroed 8-byte record read with size arg 0; value swapped when flag set; stores value then flag byte (+0x04) in order.
- 0055f490 root walk (do-while stops at first parentless node); gender from the *reference's* predicate (==1 → Female); flagged form `%08x_%08XModBody%s` with owner id masked at print, root id pre-masked; plain form root only.
- 0055f640 n = type−2 unsigned ≤ 2; g = predicate or 0 with no form; empty name at n demotes idx 2→1, empty at final idx → false; "Textures\\" + element text (g*3+idx); player + idx∈{1,2} dot replacement with `_1st` + original extension. (For g = −1 the canon element pointer arithmetic leaves the modelled table — outside the modelled data layout; the names[21+g] indexing itself matches.)

reatk-b1 (7 PASS / 5 MISMATCH / 1 HOLD of 13):
- 005423d0 body-part load: optional BPTN/PNAM/BPNI, mandatory BPNN/BPNT/BPND in order, data swap–read 0x54–swap sandwich under the endian flag, 0.0→0.1 fixups in field order 0x50,0x28,0x18, MAN1 gate, version<3 MAN2/MAN3 chain returning version<2, MAN4 gate returning version<2 for all versions, MAN5 gate returning **true**, gore-model load under chunk size.
- 0054b3a0 actor-base load: blocked header check (magic 0x424C4F4B) with warn, size read, version ≥ 0x6D base load, sub-loads in order B8,30,7C,90, `flags & 0` dead branch correctly absent, flags&0x20 name section, final over/underrun verdict = pos vs base + (u16)size (blok_verdict).
- 0054bfa0 animation events: wrap window predicate identical; sound path flags word `(player?0x200000:0)|(looping?1:2)|playerFlag|extra|0x40000100`, volume float(type)/255.0 in f32; types 0–3 and 9/10 effect dispatch, 4–6 resolved sound with 0x40000102, 12 rumble (default 1.0, offset +17 text seam), 11 shockwave (offset +18, value>0 gate), 13 player hit, 16 attached sound. (Trace-event granularity differs between the 4–6 and 16 branches in the draft's own log labels; the underlying call conditions, constants and order match.)
- 0054e030 creature init: flags bit-3 early return; init calls f4,64,7C,70,90,30,104 in order; m34 &1 → &= 0xFF7BFF8F; sound-creature resolution gated on m34 bit 8 clear, self/sound-count invalid → warn + clear; combat-style default when absent after resolution; body-part/impact/list-form warns; collection count ≤ 0 → default(1); final mark(1).
- 0055cd10 quest change **write**: base write, blocked marker + size placeholder backpatched as (end − after-marker) truncated to u16 (size field itself included, as canon), flags&2 quest-flag byte, flags&0x80000000 stage/item counts backpatched per stage (date present → its 4 bytes, absent → zeroed date), flags&0x40000000 script write, debug report between script and backpatch as in canon.
- 0055cfa0 quest change **read**: base read, blocked header warn + base/size, flags&2 byte → unk3C, stage search in list order setting completed byte, missing stage → warn and entries still consumed, entry assign when Test1||Test2 else delete-and-clear, unk60=0 + relink call after the stage loop, script section (temp-run + stream flag 0x40000000 when absent), final over/underrun verdict.
- 0055f0f0 race init: initialised (flags bit 3) early return; six resolutions in order male-voice, female-voice, male-hair, female-hair, older, younger, each warn-on-missing; then spells init, reactions init, mark(1).

reatk-a2 (1/1 PASS):
- 0054a930 type byte == 0x2A → flags byte & 1, else −1. Exact (explicit_callees.rs `type_flag_predicate`).

## Placement note (recorded separately from the trace verdicts, per brief)

The cparent family has the known no-receiving-slot problem on the PC integration tree (same class as rows 008fb4e0 / 00723d70). This does not affect any trace verdict above; it is an integration-time placement decision for the MG lane flipping the 38 cparent PASS rows.

## Test evidence (own runs, this lane)

All runs: `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` under `ra-83/` (deleted after the runs). Logs in `ra-83/test-*.log`; counts read from those logs only:
- cparent crate (`step2-scratch-cparent/crate`): **60 passed, 0 failed**.
- adep2 crate (`step2-scratch-adep2/scratch_crate`): **21 passed, 0 failed**.
- reatk-b1 crate (`step2-scratch-reatk-b1-540000`): **30 passed, 0 failed**.
- reatk-a2 crate (`step2-scratch-reatk-a2/scratch_crate`): **10 passed, 0 failed**.
Total: 121 passed, 0 failed. (Tests pass even for the 5 MISMATCH rows — the divergences are in paths the lane tests do not cover; the verdicts rest on the element traces, not on test outcomes.)

No execution-risk stop occurred. No port code, ledger, or inventory was modified by this lane.
