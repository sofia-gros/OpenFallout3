# S2-RA-REHOME-SL3 — Independent element re-audit (VM, read-only)

Lane: S2-RA-REHOME-SL3 | Target: commit 6a988820243c25fa34b0bcf3c3ec23203668e871 on port/s2-w39 (based on int6 @ b791dd7), file crates/fo3_gamebryo_core/src/extra_data.rs
Canon: Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (VM copy playercam-work/, re-verified by this lane)
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-sl3/ (sl3.diff, extra_data_6a98882.rs, added.txt, canon_dump.txt)

## VERDICT: PASS 16/16 re-homed rows; STAY exclusion confirmed; no FAIL

## Identity / diff verification (this lane)
- PC `git show --stat 6a98882` = exactly one file, 597 insertions, 0 deletions ✓. Local diff: 597 added lines (+ header only on the minus side) — purely additive, confined to extra_data.rs ✓.
- SHA-256 verified after scp wait-for-completion: diff 439336a3…e7c8 and full file 0878cffe…8fe match the PC-computed hashes exactly ✓.
- Exe MD5 re-verified: cca1519163124089e768cfe336c416a5 ✓.

## Canon re-derivation (this lane, capstone on the exe)
Call-target census over all 16 bodies (first-segment + branch targets in canon_dump.txt): R8×4 and R22×3 and R54×2 call lookup 0x40a4c0 + found-entry remove 0x40ecb0 only (no 0x40a3f0 remove-by-type anywhere) ✓; R23×3 call 0x40a4c0 + container-assign 0x8e9650 at [entry+0xc] ✓; R52×2 call remove-by-type 0x40a3f0 on the zero path ✓; R53×2 call 0x40a4c0 + per-row helper (0x6e0f50 / 0x6e0bf0) + 0x40a3f0 ✓.
- R8 type 7 (0x411170) re-read instruction-by-instruction: lookup(7) result held in eax, THEN arg tested (test esi) — arg==0 → found ? 0x40ecb0(found,1) : return. Value-test precedes lookup-RESULT test ✓ (matches prior RA-SL3 full-body reading for the store/create branches).
- R22 type 33 (0x40ff30) / type 12 (0x411890): `test eax,eax` on the lookup result IMMEDIATELY after the call, arg not yet loaded — genuinely lookup-first, distinct from R8 ✓. Type bytes pushed: 0x21 / 0x0c ✓.
- R23 type 120 (0x412020): arg (ebx) compared to 0 BEFORE lookup; nonzero → lookup, found → lea ecx,[eax+0xc]; call 0x8e9650 ✓.
- R53 type 66 (0x40ded0) order re-read verbatim: eax=[esi+0xc] → call 0x6e0f50 → mov [esi+0xc],0 → call 0x40a3f0 → al=1. Read→helper→zero→remove→true ✓.
- R54 both (0x411950/0x411a50): lookup(0x14) first; found+arg==0 → 0x40ecb0; found+nonzero branches to the pointee-assign path (entry untouched in the body segment) ✓.
- R52 type 66 (0x40ddf0): push 0x42; zero path → call 0x40a3f0 directly ✓.

## S-pin: 12 set arms vs read arms (this lane, full-file grep)
Every new `set_payload_dword_at` arm at 0xC writes EXACTLY the field the pre-existing `payload_dword_at` 0xC arm reads, per variant: ExtraCellMusicType.value (read `v.value as u32` / write `value as i32`), ExtraDataValue81.value, ExtraCellClimate.climate, ExtraCellImageSpace.image_space, ExtraOwnership.owner, ExtraGlobal.global, ExtraIntValue0C.value (as u32 / as i32), ExtraDataValue78.value, ExtraRoom.room, ExtraDataValue61.value, ExtraSavedAnimation.data, ExtraSavedHavokData.data ✓✓. Types 7/12 i32 bit-round-trip: store `value as i32`, read `as u32` — stored bits identical for all u32 patterns ✓. NO set arm for type 20, 56, 58, or 82 anywhere in the file ✓.

## Helper audit (added code read line-by-line)
- `set_or_remove_value_value_first` (R8): value==0 → `remove_found_entry` (gated: get_by_type check → position → remove_entry, whose flag-clear via mark_type happens ONLY on the found path — NOT remove-by-type) ✓; nonzero → get_by_type_mut store, else add(construct(value)) ✓.
- `set_or_remove_value_lookup_first` (R22): get_by_type tested first; found → remove_found_entry / store; absent+0 → nothing; absent+nonzero → add(construct). Structurally DISTINCT from value-first — not merged ✓.
- Type 12 head position: comes from `add` itself — verified in the full file: `add` inserts at 0 for {0x0C,0x0D,0x0E,0x15,0x2B}, push otherwise; no at_head parameter exists ✓.
- `set_or_remove_container_pointer` (R23): 0 → remove_by_type; found → store; absent → construct() → store → add (assign-before-add) ✓.
- `set_or_remove_saved_pointer` (R52): 0 → remove_by_type; found → store; absent → add(construct()) THEN store (add-then-store) ✓.
- `take_saved_pointer` (R53): read via payload_dword_at → zero via set arm → remove_by_type → true; absent → false ✓ order exact.
- `set_or_remove_paired_pointer` (R54): found+nonzero → return with entry completely untouched; found+0 → remove_found_entry; absent+nonzero → add(new_for_type_20()); absent+0 → nothing ✓. `new_for_type_20()` verified = ExtraRagDollData::new(0), payload 0 ✓.
- 16 wrappers present with w27 names verbatim; R23 uses inline variant ::new(0) closures (ExtraDataValue78 / ExtraRoom / ExtraDataValue61) ✓.

## Model carry-over verification
- Model 1 (R23 refcount): PRESERVED IDENTICALLY — re-home performs only the +0xC store element; refcount ops remain outside the model exactly as judged in RA-SL3 (NON-BLOCKING there, reason: assign 0x8e9650's decref/incref act on the pointee, no trace element reads it). No change, judgement does not re-open.
- Model 3 (R52 notify/free): PRESERVED IDENTICALLY — entry-visible trace identical; 0x6cd570/0x41e300 remain outside-model (NON-BLOCKING in RA-SL3: neither reads the entry or values). Does not re-open.
- Model 4 (R53 helper): PRESERVED IDENTICALLY — helper consumed as opaque (detached, output) token; full list-side trace performed in canon order (NON-BLOCKING in RA-SL3: helper writes nothing to list/entry). Does not re-open.
- Model 5 (R54 sub-object pointer 0): PRESERVED IDENTICALLY — created entry payload is the ctor's 0, same modelled 0 as w27's vec![0] (NON-BLOCKING in RA-SL3: pointer never read back as a value in these traces). Does not re-open.
- Model 6 (alloc-failure): CLASS PRESERVED — infallible port allocator, same UB class under the owner's 2026-12-05 ruling (NON-BLOCKING). Does not re-open.
- Model 2 (child-key sequence): NOT smuggled in — grep of the +597 lines and the full file finds NO add_child_key/remove_child_key wrapper or helper and NO set arm for types 56/58/82; the only 56/58/82 mentions in added lines are the test module's planted_entry arms and the not-claimed assertions. The 6 STAY rows (617,618,619,646,647,648) have no int6 implementation ✓.

## Naming grep
Over all 597 added lines: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses (0x004…, 0x40a…, 0x40e… all absent) ✓ CLEAN. Only hex literals are test constants and offset 0xC/0x10.

## Test audit (8 new sl3_rehome_tests; impl-reported 139 → 147, 0 failed — counts taken from the impl lane's PC run record, not re-run by this read-only lane)
All 8 discriminate in substance:
- set_or_remove_creates_stores_and_removes: create/store/remove/absent+0 per type for both tables, pins type-12 head vs others tail ✓.
- set_or_remove_zero_keeps_entry_hidden_behind_flag_gate: THE discriminator — flag-cleared planted entry survives setter(0) for both R8/R22 shapes; a remove-by-type impl fails ✓.
- container_pointer_set_or_remove: create shape/store/remove + by-type flag-gate contrast (flag-less entry IS removed) ✓.
- saved_pointer_set_remove_and_take: set/store/take-true/entry-gone/take-absent-false + flag-gate contrast ✓.
- paired_pointer_set_or_remove: found+nonzero leaves planted 0x5EED_0001 untouched (a payload-store impl fails), both wrappers ✓.
- set_arms_store_bit_exact_for_every_rehomed_type (NEW pin): 0x89AB_CDEF (high bit set) round-trips through all 12 arms via wrappers AND direct set/read; also pins type 20 has NO set arm ✓ strong.
- child_key_rows_are_not_claimed (NEW pin): no table carries 56/58/82; planted 56/58/82 entries return None/false at offset 0x10 for read and store ✓.
- Weakness named (non-blocking): set_or_remove_tables_cover_every_row is structural only (lengths 4/3 + within-table uniqueness) — same weakness RA-SL3 named on w27; coverage is actually carried by the iterating tests above. No other weakness found; the w27 child-key tests' canon-unreachable planted segment was correctly NOT ported.

## Per-row verdicts
| line | VA | grp/type | verdict | evidence |
|---|---|---|---|---|
| 553 | 0x00411170 | R8 t7 | PASS | Canon value-first + 0x40ecb0 (re-read); value_first helper + i32 set arm ≡ read arm |
| 556 | 0x00411340 | R8 t129 | PASS | Call census 0x40a4c0+0x40ecb0 only; helper + ExtraDataValue81 arm ≡ read arm |
| 557 | 0x00411420 | R8 t8 | PASS | Same census; climate arm ≡ read arm |
| 558 | 0x00411500 | R8 t89 | PASS | Same census; image_space arm ≡ read arm |
| 528 | 0x0040ff30 | R22 t33 | PASS | Lookup-result tested first (re-read); lookup_first helper distinct; owner arm ≡ read |
| 529 | 0x0040fff0 | R22 t34 | PASS | Same census/shape; global arm ≡ read |
| 567 | 0x00411890 | R22 t12 | PASS | Lookup-first (re-read, push 0xc); head from add's prepend set; i32 arm bit-exact |
| 583 | 0x00412020 | R23 t120 | PASS | Arg-zero before lookup, assign at +0xc (re-read); assign-before-add; model 1 preserved |
| 585 | 0x00412110 | R23 t121 | PASS | Same census; ExtraRoom::new(0) construct; room arm ≡ read |
| 589 | 0x00412290 | R23 t97 | PASS | Same census; ExtraDataValue61 arm ≡ read |
| 470 | 0x0040ddf0 | R52 t66 | PASS | Zero→0x40a3f0 (re-read); add-then-store; model 3 preserved |
| 474 | 0x0040df30 | R52 t61 | PASS | Same census; data arm ≡ read |
| 472 | 0x0040ded0 | R53 t66 | PASS | Read→0x6e0f50→zero→remove→true verbatim (re-read); model 4 preserved |
| 476 | 0x0040e010 | R53 t61 | PASS | Same; helper 0x6e0bf0 in census |
| 568 | 0x00411950 | R54 t20 | PASS | Lookup-first, found+0→0x40ecb0 (re-read); found+nonzero entry-untouched; model 5 preserved |
| 569 | 0x00411a50 | R54 t20 | PASS | Same shape (re-read); separate wrapper kept |

**TOTAL: 16 PASS / 0 FAIL.** STAY rows confirmed unimplemented on int6. Models 1/3/4/5/6 carried over identically (judgements stand, NON-BLOCKING with RA-SL3 reasons restated above); model 2 not formed on int6. Marker-set disclosure: the carried-over items above are the disclosed modelled items from RA-SL3, unchanged by the re-home — no new unproven or modelled item was introduced by this lane's audit. No code changes, no ledger edits, no flips.

## Stage log
- [x] Stage 0: early status; inputs read; exe MD5 verified.
- [x] Stage 1: impl fetched (git show --stat + archive-form diff/full file via PC, scp completed, SHA-256 matched); +597/−0, one file confirmed.
- [x] Stage 2: canon re-derived (capstone census + full re-reads of R8/R22/R23/R52/R53/R54 representatives); S-pin, helpers, add prepend set, remove_found_entry, new_for_type_20 all verified in the fetched file.
- [x] Stage 3: model carry-over, STAY exclusion, naming grep, test audit — verdict PASS 16/16.
