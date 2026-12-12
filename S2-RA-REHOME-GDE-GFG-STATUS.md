# S2-RA-REHOME-GDE-GFG — STATUS (independent element re-audit) — COMPLETE

Lane: S2-RA-REHOME-GDE-GFG (VM-side, READ-ONLY; no code changes, no ledger edits, no flips)
Completed: 2026-12-05 JST
Target: REHOME-GDE-GFG-IMPL commit 49fef2a57cba286249d8a78e405dfc25618ba6f4 on port/s2-w35, parent f28e94b (int6). One file: crates/fo3_gamebryo_core/src/extra_data.rs (+836/-0).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-gde-gfg/ (sweep.py, sweep2.py, sweep3.py, sweep4.py, added.txt, diff_new.txt)

## VERDICT: 31/32 PASS — 1 FAIL (line 277, type 104, seam S5 is BLOCKING for that row)

## Identity / diff confinement (proven, not inherited)
- PC (via ssh-pc.sh): w35 HEAD = 49fef2a57cba286249d8a78e405dfc25618ba6f4; `git show --stat` = exactly 1 file, 836 insertions; blob of extra_data.rs at HEAD = 9c53fd90ebc8eb4bfee5cb0107b3afe98749251a.
- The impl lane's local work copy (step2-scratch-rehome-gde-gfg-impl/work.rs) recomputes to git blob 9c53fd90… — identical to the committed blob. All code audit below is on that byte-identical copy.
- Local diff vs the analysis-proven int6 base blob (c5bd7458…): exactly +836 / −0, one file. ✓ as claimed.
- Exe: VM copy Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — canon binary, verified.

## Stages
- [x] Stage 0: early status
- [x] Stage 1: commit/diff identity + full read of the 836 added lines
- [x] Stage 2: original RA canon traces (GD/GE/GFG read in full) + OWN capstone sweep of all 32 bodies
- [x] Stage 3: per-group element audits (G-D incl. S5 binary re-derivation; get_by_type_mut; G-E; G-F; G-G vs 0x40ecb0)
- [x] Stage 4: 22 tests audited; exclusions; naming grep (0 hits on added lines: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses — incl. 40a4c0/40a320/40a3f0/40ecb0/41dd00/vtable constants)
- [x] Stage 5: verdicts below

## Own binary sweep (all 32 bodies re-derived from the exe by this lane)
- G-D 6/6: `push <type>; call 0x40a4c0; test; je null; add eax,0xC; ret` — types 104, 56, 82, 87, 101, 102 == port wrappers == RA-GD.
- G-F 8/8: jne form; disp 0x10 for type 14 ONLY, 0xC for 4, 7, 129, 8, 89, 140, 6 == port (type,disp) table == RA-GFG.
- G-G 8/8: lookup first, `je done`, `push 1; call 0x40ecb0` — types 32, 28, 25, 47, 112, 90, 95, 117 == port == RA-GFG.
- G-E 10/10: value loaded and `test edi,edi` FIRST, type pushed before `je` → remove block (call 0x40a3f0); found → `mov [eax+0xC], edi`; miss → alloc 0x86b930 → per-type ctor → store [eax+0xC] → call 0x40a320. Ctor targets re-extracted: 55→0x41dd00, 3→0x409420, 59→0x41dd60, 81→0x41ddc0, 60→0x41de40, 11→0x409550, 68→0x41e120, 116→0x41dbb0, 103→0x41e180, 99→0x41e1e0 — all == RA-GE == the port's new_for_type_<T> set (all 9 present in int6; no new_for_type_55 exists ✓).
- Line 384 body disassembled in full by this lane: zero branch at 0x40c4f5 = `call 0x40a3f0`; alloc size 0x14 for type 55 ✓.
- Type-55 ctor 0x41dd00 re-disassembled in full: type byte 0x37 @+4, next=0 @+8, vtable @+0, dword @+0xC = 0, BYTE @+0x10 = 0 — every defined store == RA-GE Audit 1.7.
- List-add 0x40a320 switch re-decoded by this lane (byte table @0x40a3c8 + jump table @0x40a3c0): head-insert target selected exactly for types {12,13,14,21,43}; all other types tail. None of the 10 G-E types is in the set (3 and 11 underflow the type−0xC compare; 55,59,60,68,81,99,103,116 exceed 43) → int6 `add`'s push branch ≡ canon for all 10 creates ✓ (independently confirms RA-GE Audit 2).

## get_by_type_mut audit (first row-audit of this pre-existing primitive) — PASS
Code (int6 base, unchanged by the diff): `if !self.has_type(type_id) { return None; } let pos = self.entries.iter().position(|e| e.type_id() == type_id)?; Some(&mut self.entries[pos])`.
Element vs canon mutable lookup path (0x40a4c0, RA-GA-proven contract):
- Gate: has_type fuses canon's two gates in order — flag-byte bound ((type>>3) >= 0x12 → false) then presence bit — identical outcomes for every input.
- First-match: position() over Vec order ≡ chain order under `add` (GA/GBGC-proven); first match wins, chain end → None.
- Cache: get_by_type_mut omits the (dead) cache probe that get_by_type performs; the cache is never populated (no path stores an index; every mutator invalidates), so the omission is unobservable — same proof as analysis S3.
- Mutability changes no gate, order, or match choice (RA-GD's textual-identity argument carries: this body is the mutable twin of the proven get_by_type scan).
Verdict: **PASS, NON-BLOCKING** (the &mut-aliasing discipline is caller-side modelling, per RA-GD Audit 2; no row's trace changes).

## G-D audit — 5 PASS, 1 FAIL
- payload_dword_mut arms (all at 0xC only): ExtraPair57 → &mut v.data (first field, +0xC ✓); ExtraDataValue65/66 → &mut v.value ✓; new ExtraDataValue38/52 → &mut v.value, type_id arms 0x38/0x52 == exe immediates, ::new stores the value — matches the G-C single-dword census shape and the GBGC variant pattern ✓. Wrappers field_ref_for_type_<T>_at_dword_0 = get_by_type_mut + payload_dword_mut(0xC) — gate→presence→first-match→Some/None ≡ canon (lookup → entry+0xC / null) ✓.
- **Line 277 (type 104) — FAIL. The ExtraTimedValue arm targets the wrong word.**
  - Canon trace (binary, this lane): body 0x40aa10 returns **entry+0xC** (push 0x68; call 0x40a4c0; add eax,0xC).
  - Entry layout (binary, this lane): the apply function 0x40aa30 calls the TimedValue copy 0x41e8a0 with `this = entry+0xC` (`lea ecx,[eax+0xc]`) on both found and create paths, and its ctor path allocates **0x1C** bytes and stores payload words at entry+0xC, +0x10, +0x14, +0x18 in that order. Copy 0x41e8a0 itself is straight-order (this+0←src+0 float, +4←+4, +8←+8 float, +0xC←+0xC) — no field scrambling. Corroborated by the byte-identical decomp source: `ExtraTimedValue : ExtraBase { TimedValue data; }` with `TimedValue { float value @+0; int unk04 @+4; float time @+8; int unk0C @+0xC }`, data inline after the 0xC header.
  - Therefore entry+0xC = TimedValue.value = payload word 0. In int6's TimedValueData, words[k] sits at payload offset 4k (the file's own convention: field_at_0c() = words[3] = "the word at offset 0x0C **of the payload**" = entry+0x18 = TimedValue.unk0C).
  - The re-homed arm returns `&mut v.timed.words[3]` — entry+0x18, the unk0C word — NOT the entry+0xC word canon returns. The analysis seam S5's suspicion is confirmed: the doc comment's offset is payload-relative, the G-D row's +0xC is entry-relative, and the arm conflates them.
  - The covering test does not catch it: `every_field_ref_points_at_payload_dword_zero` plants type 104 as words [d1,d1,d1,d0] and cross-reads via field_at_0c() — plant and readback share the same payload-relative convention, so the test is self-consistent with the wrong arm and would FAIL against the correct one (words[0]). For this row the test tests the implementation's surface, not the canon trace.
  - Fix shape (impl lane's, not this lane's): one-token change words[3] → words[0] in the payload_dword_mut ExtraTimedValue arm, plus the test plant/cross-read for type 104 made entry-relative. The row stays class A; no other row is affected (no other arm or reader uses words[3] for an entry-relative purpose; field_at_0c itself is payload-relative by definition and is not touched by this verdict).

## G-E audit — 10/10 PASS
- set_or_create_value order: value tested FIRST (value==0 → remove_by_type, unconditional — canon calls 0x40a3f0 with no setter-side gate ✓); nonzero → get_by_type_mut → set_payload_dword_at(0xC) store; miss → construct() → store → add. Element-equal to the canon bodies re-swept above (ctor → store → list-add order ✓).
- set_payload_dword_at 10 arms, all at 0xC, each on the variant's GBGC-verified +0xC field: 55→ExtraEnableParentRef.reference, 3→Value03.value, 59→Value3B.value, 81→Value51.data, 60→Value3C.value (i32), 11→Value0B.value, 68→Value44.value, 116→Value74.data, 103→Value67.value, 99→Value63.value (i32) — variant/field identities re-read in the file ✓.
- Types 60/99 i32 arms (`value as i32`): canon stores the raw 32 bits of edi at [eax+0xC] with no conversion; the port stores all 32 bits bit-reinterpreted — a STORE needs only reinterpretation, and no conversion element exists in canon to lose. The test readback (`stored_dword` via `as u32` pattern match) is the exact inverse ✓.
- Creation via int6 `add`: push branch ≡ canon tail link for all 10 types (switch re-decoded above); post-link presence set under the same <0x12 guard (all 10 flag-bytes ≤ 14) ✓.
- Type 55 inline construction: ExtraEnableParentRef::new(0) = { reference: 0, flags: 0 } reproduces every defined store of canon ctor 0x41dd00 (re-disassembled above: +0xC dword 0; +0x10 byte 0 = the flags byte, fully stored in-model; canon's +0x11..+0x13 are undefined and unmodelled) ✓. No new_for_type_55 created — the standalone ctor row is NOT claimed ✓ (seam S4 stands).

## G-F audit — 8/8 PASS
- Wrappers = field_dword_or_zero(T, disp) over the GA-proven helper (get_by_type → payload_dword_at or 0; miss incl. flag-clear → 0 ≡ canon's null→0 in eax) ✓.
- 7 new payload_dword_at arms on existing variants, each the variant's +0xC first field re-read in the file: ExtraRegionList.region_list, ExtraCellMusicType.value (`as u32` — canon loads the raw dword; bit-exact), ExtraDataValue81.value, ExtraCellClimate.climate (FormRef), ExtraCellImageSpace.image_space (FormRef), ExtraDataValue8C.value ✓; new variant ExtraDataValue06 (type byte 0x06 == exe immediate; GBGC pattern) ✓.
- Type 14 @ 0x10: ExtraIntValue0E { value, field_10 } — two u32 fields after the 0xC header, so value @+0xC and field_10 @+0x10 by the struct layout itself; the multi-offset arm (0xC→value, 0x10→field_10) matches the exe's [eax+0x10] load at 0x40bb20 ✓.
- No-existing-reader position: the newly-armed types previously returned None from payload_dword_at; the only in-file readers are field_dword_or_zero (the G-F wrappers themselves) and test helpers — no flipped row's evidence is disturbed ✓.

## G-G audit — 8/8 PASS
remove_found_entry = get_by_type gate → first-match position → drop(remove_entry(pos)), element-compared against RA-GFG's full 0x40ecb0 disassembly:
- Gate first: lookup None → return before ANY mutation — flag untouched, entry behind a cleared flag survives ✓ (canon: callee never runs on the not-found path).
- First-match unlink: position() + Vec remove ≡ predecessor-unlink of the first match; resulting sequence identical ✓.
- Destroy: drop of the removed typed entry ≡ deleting-destructor (flag 1) in-model (seam S7 class) ✓.
- Presence clear: remove_entry clears mark_type(removed.type_id(), false) — the type read FROM THE REMOVED ENTRY, gated (type>>3) < 0x12 inside mark_type, on the found path ONLY ✓. All 8 types pass the gate (type>>3 = 4,3,3,5,14,11,11,14).
- The two distinguishing tests genuinely distinguish: `remove_if_present_does_nothing_when_type_absent` (flag SET, entry list cleared → flag STILL SET after remover; a remove_by_type model clears it → would FAIL) and `remove_if_present_respects_presence_flag_gate` (entry planted, flag cleared → entry SURVIVES; a remove_by_type model unlinks it → would FAIL). Both constructions verified in the test source ✓. Duplicate test (first match removed, survivor payload proves which, flag cleared, survivor lookup-invisible) also matches the callee ✓.

## Tests audit (22, module gd_ge_gf_gg_rehome_tests — count verified = 22)
21 of 22 test the canon trace (canon-derived expected values: tail-append distinguishing case, in-place overwrite, zero-remove incl. remove_by_type's both-paths bit clear, type-55 zeroed flags byte, branched planted-field incl. (14,0x10)→second field, zero-on-absent incl. flag-cleared, the two distinguishing G-G tests, duplicate-first-match, new-variant round-trips). The exception is the type-104 leg of `every_field_ref_points_at_payload_dword_zero` (see G-D FAIL) — self-consistent, not canon for row 277.
- None-pins hold: `pointer_payloads_have_no_mutable_dword_projection` asserts payload_dword_mut(0xC) == None for ExtraLock / ExtraTeleport / ExtraLastFinishedSequence / ExtraRoomData (the lines 276/279/468/579 classes; type 43 = ExtraTeleport ✓), and the code has no mut/set arms for those variants ✓. `excluded_gd_types_are_not_claimed` pins {83,84,132,133} disjoint from the field-ref table ✓.
- Impl lane reports the scoped PC run green (69 passed / 0 failed = 47 baseline + 22 new); this RA is read-only and did not re-run it — verdicts rest on the byte/code audit. Note the green run does NOT cover the 277 defect, because the covering test encodes the same wrong convention.

## Exclusions — all stand
G-D types 83/84/132/133: no wrappers, no projection arms added for them (unit / f32 / i32-by-reference / inline-ref-list — vehicle-level, seam S6) ✓. Deferred 5 (276, 279, 468, 579, 685): untouched by the diff ✓. Type-55 standalone ctor: not claimed ✓.

## Seam judgements
- **S5 (TimedValue words indexing) — BLOCKING for line 277.** Confirmed by binary evidence above: the arm reads/writes entry+0x18 where canon's row addresses entry+0xC. Blocks only row 277's re-point; the fix is one token + test-plant correction inside the same disposition.
- S1 (presence width 18 vs 21) — NON-BLOCKING: widest batch type is 140 (flag byte 17, the last stored byte); every flag access goes through the <0x12-guarded has_type/mark_type.
- S2 (RoomData portals) — NON-BLOCKING: type 123 in no row of this batch.
- S3 (cache/epoch/lock) — NON-BLOCKING: cache never populated; get_by_type_mut's omitted probe unobservable (see its audit).
- S4 (type-55 standalone ctor not claimed) — NON-BLOCKING, confirmed in the diff.
- S6 (G-D exclusions are vehicle-level) — NON-BLOCKING, confirmed.
- S7 (destroy = drop) — NON-BLOCKING (GB seam class; type 25's scalar payload loses nothing observable in-model).
- S8 (alloc-failure/SEH) — NON-BLOCKING (crash-equivalence, RA-GE Audit 4).
- &mut aliasing (RA-GD Audit 2) — NON-BLOCKING, carries over unchanged.

## Per-row verdict table (32)
| line | group | type | verdict |
|---|---|---|---|
| 277 | G-D | 104 | **FAIL** — payload_dword_mut arm targets timed.words[3] (entry+0x18, TimedValue.unk0C); canon 0x40aa10 returns entry+0xC (TimedValue.value = words[0]). Binary: 0x40aa10 body; 0x40aa30 apply/ctor (alloc 0x1C, this=entry+0xC for copy 0x41e8a0, straight-order copy) |
| 390 | G-D | 56 | PASS |
| 402 | G-D | 82 | PASS |
| 413 | G-D | 87 | PASS |
| 415 | G-D | 101 | PASS |
| 416 | G-D | 102 | PASS |
| 384 | G-E | 55 | PASS |
| 396 | G-E | 3 | PASS |
| 398 | G-E | 59 | PASS |
| 401 | G-E | 81 | PASS |
| 433 | G-E | 60 | PASS |
| 443 | G-E | 11 | PASS |
| 449 | G-E | 68 | PASS |
| 451 | G-E | 116 | PASS |
| 453 | G-E | 103 | PASS |
| 455 | G-E | 99 | PASS |
| 346 | G-F | 14 | PASS |
| 351 | G-F | 4 | PASS |
| 352 | G-F | 7 | PASS |
| 355 | G-F | 129 | PASS |
| 356 | G-F | 8 | PASS |
| 357 | G-F | 89 | PASS |
| 358 | G-F | 140 | PASS |
| 562 | G-F | 6 | PASS |
| 524 | G-G | 32 | PASS |
| 563 | G-G | 28 | PASS |
| 564 | G-G | 25 | PASS |
| 566 | G-G | 47 | PASS |
| 587 | G-G | 112 | PASS |
| 598 | G-G | 90 | PASS |
| 599 | G-G | 95 | PASS |
| 601 | G-G | 117 | PASS |

## Re-point statement — CONFIRMED in form, with one row blocked
The analysis's re-point statement is accurate as written: the 32 listed rows (G-D 277, 390, 402, 413, 415, 416; G-E 384, 396, 398, 401, 433, 443, 449, 451, 453, 455; G-F 346, 351, 352, 355, 356, 357, 358, 562; G-G 524, 563, 564, 566, 587, 598, 599, 601) are exactly the rows the diff implements, and lines 405/410/417/418 plus the deferred 276/279/468/579/685 have no code in the diff and stay on their existing bases (w27 1479609 for the four G-D rows; GA/GBGC-era bases for the deferred five) ✓.
**Exception: line 277 must NOT be re-pointed to 49fef2a** — its arm is wrong (FAIL above). The other 31 rows may re-point to 49fef2a57cba286249d8a78e405dfc25618ba6f4 on this RA. Line 277 re-points only after the words[3]→words[0] fix (plus the type-104 test plant made entry-relative) lands in a successor commit and is re-audited.
