# S2-REHOME-GBGC-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-GBGC-ANALYSIS (READ-ONLY analysis, VM-side; no code changes, no ledger edits, no PC builds)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-gbgc-analysis/

## VERDICT: RE-HOME 77 of 78 rows; 1 EXCLUDED (ledger line 685, G-C2 type 43 Teleport ctor)
G-B: 36/36 re-home (33 on existing int6 variants, 5 rows needing 4 new single-dword variants).
G-C: 41/42 re-home (38 on existing variants, 3 needing new single-dword variants, 1 excluded).
New variants required (7): types 0x09, 0x12, 0x2D, 0x3E, 0x5E, 0x60, 0x82 — all via the REHOME-GA
single-dword pattern. No other model change is needed: int6 already has a canon-equal remove
primitive (`remove_by_type`) and the GA-proven lookup (`get_by_type`).

## Sources read (exact)
Records: S2-GEN-S001-GB-IMPL-STATUS.md; S2-RA-GEN-S001-GB-STATUS.md (36/36 PASS, remove
callee 0x40a3f0 element-proven); S2-GEN-S001-GC-IMPL-STATUS.md; S2-RA-GEN-S001-GC-STATUS.md
(42/42 PASS, all 42 RTTI kind names); S2-REHOME-GA-ANALYSIS-STATUS.md (method template);
S2-REHOME-GA-IMPL-STATUS.md (commit 36d8dce, 50 re-homed / 4 excluded 276/279/468/579);
S2-RA-REHOME-GA-STATUS.md (PASS 50/50, exclusions justified, seams S1–S3);
S2-BATCH-REHOME-GA-STATUS.md (PC snapshot PASS, re-point statement form); S2-INT-14-STATUS.md
(int6 @ 2a18c2c merges w33 36d8dce, merged extra_data.rs blob byte-identical to w33's);
STEP2-STATUS.md INT-15 note (GB/GC integration waits on this analysis).
Code (identity proven by git blob SHA-1, recomputed locally and cross-checked on PC):
- int6 extra_data.rs @ 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51 — blob
  56eb0039a483f922c869649ea708fe98fcb5e2b3 (PC `git rev-parse 2a18c2c:...extra_data.rs`
  returned exactly this; == w33 36d8dce blob per RA-REHOME-GA). Local copy:
  scratch/int6-2a18c2c-extra_data.rs (4,536 lines).
- w27 extra_data.rs @ 291d55f (G-B) — blob 9b15fd0fc271bd6ded01328e29c1d95f42986f30
  (== RA-GB-proven blob). Local copy: scratch/w27-291d55f-extra_data.rs.
- w27 extra_data.rs @ 7319068 (G-C) — blob e34b7b7428539c51fb6bd89b3796acd6aae3afa7
  (== RA-GC-proven blob). Local copy: scratch/w27-7319068-extra_data.rs.
Variant/field/projection census computed programmatically over the int6 file
(scratch typeid.json / variants.json / structs.json): 109 enum variants with type_id arms.

---

## Q1 — G-B remove (callee 0x40a3f0) and the 12 lookups (callee 0x40a4c0)

**int6 HAS a remove primitive, and it is already trace-equal to the RA-proven canon
contract.** `ExtraDataList::remove_by_type` (int6 file :248-254):
```rust
pub fn remove_by_type(&mut self, type_id: u8) {
    self.invalidate_cache();
    if let Some(pos) = self.entries.iter().position(|e| e.type_id() == type_id) {
        self.entries.remove(pos);
    }
    self.mark_type(type_id, false);
}
```
Element-by-element vs RA-GB's disassembly of 0x40a3f0:
| Canon element (RA-GB Audit 2) | int6 remove_by_type | Equal? |
|---|---|---|
| NO presence-flag gate before the walk | No `has_type` call anywhere in the body; the scan is unconditional | YES |
| Walk head chain, first type-byte match wins | `iter().position(type_id ==)` = first match in Vec order | YES (order proof below) |
| Unlink first match (head or predecessor link) | `entries.remove(pos)` removes exactly that slot, shifting the tail — same resulting sequence | YES |
| Destroy via vtable deleting-destructor (flag 1) | The removed `ExtraData` value is dropped at end of the statement (typed variant Drop = the in-model destructor; RA-GB seam (a), non-blocking, §Q4-S5) | YES in-model |
| Presence-bit clear on BOTH found and not-found paths, AFTER walk/destroy | `mark_type(type_id, false)` is unconditional and runs after the removal | YES |
| Clear gated only by `(type>>3) < 0x12` | `mark_type` (:204-216) guards `index < 0x12` internally, same bit math (`1 << (type % 8)`, byte `type >> 3`) | YES |
| Walk/destroy still run when `(type>>3) >= 0x12`; only the clear is skipped | Scan is ungated; only `mark_type` no-ops. (No variant exists for type ≥ 144, so no match is constructible — vacuously equal.) | YES |
| Duplicate case: removing first duplicate still clears the bit, survivor becomes lookup-invisible | Identical instruction order (remove first, clear bit unconditionally); already exercised by REHOME-GA's ported `presence_flag_gates_the_lookup` test on this very body | YES |
| Epoch bump / TLS cache-slot zeroing / lock | `invalidate_cache()` on the dead cache (never populated — REHOME-GA Q1 proof); rest unmodelled, GA/GB-proven non-observable | YES |
**Vec order ≡ chain order for the affected types:** RA-REHOME-GA re-disassembled canon add
0x40a320 and verified int6 `add` (:236-246) reproduces it exactly — prepend set
{0x0C, 0x0D, 0x0E, 0x15, 0x2B} via `insert(0)`, all other types `push`, no dedup, presence
set under the same <0x12 guard. G-B remove types in the prepend set: only 13 (0x0D). All
other G-B types append. Therefore for every state built through int6's `add`, Vec order is
canon chain order and first-match coincides, duplicates included. (States built any other
way are not canon-reachable; w27's always-prepend `add_entry` was the divergent one, and
re-homing removes that divergence exactly as it did for GA.)

**The 12 lookups:** int6 `get_by_type` IS the RA-proven 0x40a4c0 contract (REHOME-GA
ANALYSIS Q1 + RA-REHOME-GA callee re-disassembly: gate 1 + presence gate fused in
`has_type` in canon order, dead cache, first-match scan). Each w27 wrapper
`entry_for_type_<T>() -> Option<&BsExtraData>` re-homes verbatim as a method on
`ExtraDataList` delegating to `get_by_type(T)` and returning `Option<&ExtraData>`.
Per-row variant check (needed so the lookup is not vacuous — a type with no int6 variant
can never be present, which is NOT canon behaviour; this is exactly why REHOME-GA added
its 10 variants): 9 of 12 lookup types have variants; types 45, 94, 96 have NONE and need
new single-dword variants first (class B in the table).

**Disposition rule for all 36 G-B rows:** add the w27-named wrapper on int6's
`ExtraDataList` — `entry_for_type_<T>(&self) -> Option<&ExtraData> { self.get_by_type(T) }`
/ `remove_entry_for_type_<T>(&mut self) { self.remove_by_type(T) }`. Do NOT rename the
existing primitives (GA precedent: 296 fns of callers use the current names). No change to
`remove_by_type` / `get_by_type` bodies is needed or permitted in this batch.

### G-B per-row table (36)
Class: A = wrapper on existing int6 variant/primitive; B = needs new single-dword variant first.
| line | VA | type | shape | class | int6 basis |
|---|---|---|---|---|---|
| 272 | 0x0040a980 | 45 | lookup | B | new ExtraDataValue2D (see §New variants); then get_by_type(45) |
| 289 | 0x0040ac60 | 47 | lookup | A | ExtraIntValue2F {value:i32, flag:u8} |
| 465 | 0x0040dd80 | 29 | lookup | A | ExtraFollower {followers: Vec<FormRef>} (payload shape irrelevant to lookup) |
| 467 | 0x0040ddb0 | 72 | lookup | A | ExtraFloatValue48 {value:f32} |
| 486 | 0x0040e350 | 85 | lookup | A | ExtraObject55 (unit) |
| 491 | 0x0040e410 | 90 | lookup | A | ExtraNavMeshPortal {portal:u32} |
| 494 | 0x0040e4f0 | 94 | lookup | B | new ExtraDataValue5E |
| 496 | 0x0040e570 | 95 | lookup | A | ExtraObject5F (unit) |
| 497 | 0x0040e580 | 96 | lookup | B | new ExtraDataValue60 |
| 500 | 0x0040e620 | 110 | lookup | A | ExtraAmmo {ammo:FormRef, count:i32} |
| 504 | 0x0040e6f0 | 117 | lookup | A | ExtraDataValue75 {value:i32} |
| 505 | 0x0040e700 | 115 | lookup | A | ExtraSayTopicInfoOnceADay {pairs: Vec<..>} |
| 323 | 0x0040b880 | 16 | remove | A | ExtraDataValue10 |
| 324 | 0x0040b890 | 45 | remove | B | new ExtraDataValue2D (shared with line 272) |
| 325 | 0x0040b8a0 | 41 | remove | A | ExtraDataValue29 |
| 326 | 0x0040b8b0 | 64 | remove | A | ExtraDataValue40 (REHOME-GA variant) |
| 327 | 0x0040b8c0 | 42 | remove | A | ExtraLock {data: LockData} — payload representation irrelevant: remove only unlinks+drops the node (contrast GA accessor row 276, which READ the pointer dword and stays excluded) |
| 328 | 0x0040b8d0 | 43 | remove | A | ExtraTeleport {data: TeleportData} — same reasoning as line 327 (contrast G-C ctor line 685, excluded because it must WRITE the pointer dword) |
| 329 | 0x0040b8e0 | 21 | remove | A | ExtraIntValue15 |
| 330 | 0x0040b8f0 | 33 | remove | A | ExtraOwnership |
| 331 | 0x0040b900 | 37 | remove | A | ExtraHealthPercentage {health:f32} |
| 332 | 0x0040b910 | 36 | remove | A | ExtraCount {count:i16} |
| 333 | 0x0040b920 | 63 | remove | A | ExtraPoison |
| 334 | 0x0040b930 | 13 | remove | A | ExtraScript (prepend-set type; Vec≡chain order proven above) |
| 336 | 0x0040b960 | 48 | remove | A | ExtraHealth {health:f32} |
| 338 | 0x0040b9a0 | 62 | remove | B | new ExtraDataValue3E |
| 350 | 0x0040bbd0 | 86 | remove | A | ExtraFloatValue56 {value:f32} |
| 437 | 0x0040d2b0 | 78 | remove | A | ExtraByteData {value:u8} |
| 464 | 0x0040dd70 | 69 | remove | A | ExtraObject45 (unit) |
| 469 | 0x0040dde0 | 65 | remove | A | ExtraLastFinishedSequence {sequence: String} — drop frees the String = in-model destructor (contrast GA accessor row 468, excluded because it READ the char* dword) |
| 473 | 0x0040df20 | 66 | remove | A | ExtraSavedAnimation |
| 477 | 0x0040e060 | 61 | remove | A | ExtraSavedHavokData |
| 483 | 0x0040e280 | 74 | remove | A | ExtraByteValue4A {value:u8} |
| 485 | 0x0040e340 | 77 | remove | A | ExtraInfoGeneralTopic |
| 487 | 0x0040e360 | 85 | remove | A | ExtraObject55 (unit) |
| 490 | 0x0040e400 | 91 | remove | A | ExtraPair5B {first:i32, second:i32} |

---

## Q2 — G-C ctors (42): construction on int6's typed model

Canon shape (RA-GC element-proven on all 42): store vtable +0, type byte +4, next=0 +8,
payload dword +0xC (= 0 for G-C1 / = the caller's dword argument for G-C2), return this.
On int6's model: vtable ≡ the enum variant itself; type byte ≡ `type_id()`; next ≡
absence from any list (a constructed `ExtraData` is unlinked by construction); payload
dword ≡ the variant's +0xC field. The re-homed form is an associated constructor on the
`ExtraData` enum keeping w27's names: `ExtraData::new_for_type_<T>() -> Self` (G-C1) /
`ExtraData::new_for_type_<T>(payload: u32) -> Self` (G-C2), delegating to the variant
struct's existing `::new` (every variant struct below HAS a `::new` with exactly the
needed signature — verified per struct). **G-C2 argument carriage confirmed per row:**
each construction stores `payload` into the variant's +0xC field — directly for
u32/FormRef fields (FormRef is a u32 alias in this file), as `payload as i32` for i32
fields (bit-reinterpretation, the exact inverse of the GA projection arms, which read
the same fields `as u32`). No G-C2 kind has an f32 +0xC field, so no float-bits case arises.
Classes: (a) existing variant whose construction matches; (b) new single-dword variant
via the payload_dword_at pattern (REHOME-GA precedent); (c) EXCLUDED (pointer/structured
payload int6 inlines differently — the GA 276/279/468/579 class).

### G-C1 per-row table (22, no-arg; payload dword = 0)
| line | VA | type | RTTI kind (RA-GC) | class | construction on int6 |
|---|---|---|---|---|---|
| 224 | 0x00409390 | 140 | ExtraCellImpactSwap | a | ExtraDataValue8C::new(0) |
| 226 | 0x00409420 | 3 | ExtraCellWaterType | a | ExtraDataValue03::new(0) |
| 228 | 0x00409490 | 9 | ExtraProcessMiddleLow | b | NEW ExtraDataValue09::new(0) |
| 229 | 0x004094b0 | 5 | ExtraSeenData | a | ExtraDataValue05::new(0) (REHOME-GA variant) |
| 232 | 0x00409550 | 11 | ExtraDetachTime | a | ExtraDataValue0B::new(0) (REHOME-GA variant) |
| 675 | 0x0041cc80 | 73 | ExtraStartingWorldOrCell | a | ExtraDataValue49::new(0) (REHOME-GA variant) |
| 735 | 0x0041db20 | 20 | ExtraRagDollData | a | ExtraRagDollData::new(0) (field `data`; GA arm projects it at 0xC) |
| 737 | 0x0041dbb0 | 116 | ExtraEncounterZone | a | ExtraDataValue74::new(0) (field `data`) |
| 739 | 0x0041dc20 | 18 | ExtraUsedMarkers | b | NEW ExtraDataValue12::new(0) |
| 740 | 0x0041dc40 | 130 | ExtraReservedMarkers | b | NEW ExtraDataValue82::new(0) |
| 745 | 0x0041dd60 | 59 | ExtraRandomTeleportMarker | a | ExtraDataValue3B::new(0) |
| 747 | 0x0041ddc0 | 81 | ExtraLinkedRef | a | ExtraDataValue51::new(0) (field `data`) |
| 749 | 0x0041de20 | 137 | ExtraAshPileRef | a | ExtraDataValue89::new(0) |
| 750 | 0x0041de40 | 60 | ExtraMerchantContainer | a | ExtraDataValue3C::new(0i32) |
| 761 | 0x0041e120 | 68 | ExtraXTarget | a | ExtraDataValue44::new(0) |
| 763 | 0x0041e180 | 103 | ExtraEmittanceSource | a | ExtraDataValue67::new(0) |
| 765 | 0x0041e1e0 | 99 | ExtraMultiBoundRef | a | ExtraDataValue63::new(0i32) |
| 767 | 0x0041e240 | 98 | ExtraMultiBoundData | a | ExtraDataValue62::new(0) (field `data`; see seam S3 on names) |
| 769 | 0x0041e2a0 | 57 | ExtraItemDropper | a | ExtraMultiBoundData::new(0) (int6's struct name for type 0x39; field `data`; see seam S3) |
| 770 | 0x0041e2c0 | 66 | ExtraSavedAnimation | a | ExtraSavedAnimation::new(0) (field `data`) |
| 771 | 0x0041e2e0 | 61 | ExtraSavedHavokData | a | ExtraSavedHavokData::new(0) (field `data`) |
| 785 | 0x0041e740 | 85 | ExtraTalkingActor | a* | ExtraObject55 (unit struct) — construction matches on type identity; the ctor's payload-zero store has no field to land in (int6 models no 0x55 payload dword; its own doc: "ctor zeroes an actor field; plain getter returns the entry"). Caveat seam S4 — RA must re-confirm no int6 path reads a 0x55 payload dword. |

### G-C2 per-row table (20, one-arg; payload dword = argument)
| line | VA | type | RTTI kind (RA-GC) | class | construction on int6 (arg → +0xC field) |
|---|---|---|---|---|---|
| 215 | 0x004091b0 | 4 | ExtraRegionList | a | ExtraRegionList::new(payload) (field `region_list`) |
| 216 | 0x004091d0 | 7 | ExtraCellMusicType | a | ExtraCellMusicType::new(payload as i32) |
| 218 | 0x00409240 | 129 | ExtraCellAcousticSpace | a | ExtraDataValue81::new(payload) |
| 220 | 0x004092b0 | 8 | ExtraCellClimate | a | ExtraCellClimate::new(payload) (field `climate`: FormRef) |
| 222 | 0x00409320 | 89 | ExtraCellImageSpace | a | ExtraCellImageSpace::new(payload) (field `image_space`: FormRef) |
| 672 | 0x0041cb70 | 16 | ExtraAnim | a | ExtraDataValue10::new(payload) |
| 676 | 0x0041cca0 | 41 | ExtraLight | a | ExtraDataValue29::new(payload) |
| 685 | 0x0041cf30 | 43 | ExtraTeleport | **c EXCLUDED** | Canon stores the argument — a `TeleportData*` pointer — at +0xC. int6 inlines the pointed-to object: `ExtraTeleport { data: TeleportData { door, position[3], rotation[3], serialized_len } }` and holds no dword for the pointer itself. Identical class (and identical type) to GA's justified exclusion of accessor row 279. No `new_for_type_43` is created; the row is NOT re-pointed (stays on w27 basis 7319068). |
| 687 | 0x0041cfb0 | 44 | ExtraMapMarker | a | ExtraMapMarkerData::new(payload) (field `value`) |
| 691 | 0x0041d0a0 | 21 | ExtraContainerChanges | a | ExtraIntValue15::new(payload as i32) |
| 692 | 0x0041d0c0 | 32 | ExtraOriginalReference | a | ExtraDataValue20::new(payload as i32) |
| 694 | 0x0041d130 | 33 | ExtraOwnership | a | ExtraOwnership::new(payload) (field `owner`: FormRef) |
| 696 | 0x0041d1a0 | 34 | ExtraGlobal | a | ExtraGlobal::new(payload) (field `global`: FormRef) |
| 698 | 0x0041d210 | 35 | ExtraRank | a | ExtraIntValue23::new(payload as i32) |
| 721 | 0x0041d710 | 77 | ExtraInfoGeneralTopic | a | ExtraInfoGeneralTopic::new(payload as i32, 0) — second field `data_serialized_len: u16` is int6's auxiliary save-size field (the ExtraPackage pattern, REHOME-GA-IMPL proof), NOT a canon entry field; canon ctor writes only +0xC. Seam S6. |
| 728 | 0x0041d990 | 28 | ExtraReferencePointer | a | ExtraDataValue1C::new(payload) |
| 731 | 0x0041da20 | 26 | ExtraTresPassPackage | a | ExtraValue::new(payload as i32) |
| 734 | 0x0041db00 | 12 | ExtraPersistentCell | a | ExtraIntValue0C::new(payload as i32) |
| 756 | 0x0041df60 | 63 | ExtraPoison | a | ExtraPoison::new(payload) (field `poison`: FormRef) |
| 773 | 0x0041e310 | 70 | ExtraHeadingTarget | a | ExtraHeadingTarget::new(payload) (field `target`: FormRef; int6 doc: "ctor installs the target reference") |

### New variants (7 total across G-B + G-C)
Following REHOME-GA-IMPL exactly (struct `ExtraDataValue<HEX> { value: u32 }` with
`::new(value)`, enum arm, `type_id()` arm, `is_not_equal` arm `a != b`, `payload_dword_at`
arm at 0xC only, typed getter per the file's generated pattern; doc comment marking the
variant partial — single payload dword at +0xC; full class payload is a separate,
still-unimplemented row elsewhere):
- For G-B: 0x2D (lines 272/324), 0x3E (line 338), 0x5E (line 494), 0x60 (line 497).
- For G-C: 0x09 (line 228), 0x12 (line 739), 0x82 (line 740).
RTTI kind names exist for the G-C three (ExtraProcessMiddleLow / ExtraUsedMarkers /
ExtraReservedMarkers) but int6's established convention for nameless-in-decomp classes is
`ExtraDataValue<HEX>` (REHOME-GA-IMPL naming section: the traces give no subtype name);
use the HEX names uniformly for all 7 — do not invent per-kind struct names.

---

## Q3 — Test plan and flip re-point statement

### Tests to port from w27 (adapted to int6 construction paths)
New test module `gb_gc_rehome_tests` in int6's extra_data.rs (in-file child module — it
may touch `entries`/`presence` directly for the two flag-surgery tests, the adaptation
REHOME-GA-ANALYSIS §5.4 already sanctioned; all other planting goes through the public
`add` so canon insertion order is exercised):
From G-B's 8 tests (w27 @ 291d55f):
1. `entry_table_covers_every_row` — ENTRY_TABLE = the 12 (line, type) pairs; distinct types.
2. `remove_table_covers_every_row` — REMOVE_TABLE = the 24 pairs; distinct types.
3. `every_entry_accessor_returns_planted_entry` — plant each type via its typed
   constructor / variant literal + `add`; assert `entry_for_type_<T>()` returns that entry
   (compare by type_id + payload field). For unit variants (85, 95) compare by type_id.
4. `every_entry_accessor_returns_none_when_type_absent` — empty list + unrelated-type list.
5. `every_remove_accessor_removes_only_its_type` — target planted BEHIND another entry
   (interior Vec slot); other entry and its flag survive; removed type's flag cleared;
   lookup then reports absent.
6. `remove_clears_presence_flag_even_when_entry_absent` — adapt: `add` an entry of the
   type (sets the flag), clear `entries` directly (test-only surgery), call the remove
   wrapper, assert flag cleared and list still empty.
7. `remove_walks_chain_without_presence_flag_gate` — plant via `add`, clear the presence
   bit directly, assert `get_by_type` is None yet the remove wrapper still removes it.
8. `remove_first_duplicate_still_clears_presence_flag` — two entries of type 45 (the new
   ExtraDataValue2D, payloads distinguished); head-side one removed (payload check),
   flag cleared, survivor lookup-invisible. (Type 45 doubles as the new-variant proof.)
From G-C's 4 tests (w27 @ 7319068):
9. `ctor_tables_cover_every_row` — NOARG_CTOR_TABLE = 22 types, ARG_CTOR_TABLE = 19 types
   (20 minus excluded 43); cross-table distinctness; assert 43 appears in NEITHER table.
10. `every_noarg_ctor_builds_zeroed_entry` — all 22: `type_id()` == type and +0xC field
    == 0. Assert via `payload_dword_at(0xC) == Some(0)` where an arm exists (16 of the 22
    today, plus types 9/18/130 once their new variants add arms = 19); for the remaining
    three assert the typed field / identity directly: type 140 (ExtraDataValue8C has NO
    projection arm — pattern-match its `value`), type 57 (ExtraMultiBoundData `data`),
    type 85 (ExtraObject55 — type_id only, seam S4).
11. `every_arg_ctor_stores_its_argument` — all 19: 0xDEADBEEF stored verbatim
    (payload_dword_at(0xC) == Some(0xDEADBEEF) where an arm exists; types 4, 7, 8, 35,
    77, 89, 129 lack arms today — for those assert the typed field by pattern match
    instead; do NOT add projection arms for them in this batch — no row needs one),
    and 0 → 0.
12. `constructed_entries_are_found_by_lookup` — all 41: `add` the constructed entry,
    `get_by_type` returns it with the ctor's payload. (Types 12, 21 are prepend-set —
    exercises canon insertion order on ctor-built entries.)
New tests the re-home itself needs:
13. `new_variant_types_round_trip_through_list` — for types 0x2D, 0x3E, 0x5E, 0x60, 0x09,
    0x12, 0x82: construct → add → get_by_type present with planted dword → remove wrapper
    (0x2D/0x3E) or remove_by_type → absent + flag cleared.
14. `teleport_ctor_row_is_not_claimed` — `ExtraTeleport::default().payload_dword_at(0xC)
    == None` (extends GA's exclusion test) and ARG_CTOR_TABLE excludes 43 (in test 9).
Expected totals: fo3_gamebryo_core scoped run = previous int6 total + 14 new tests, 0 failed
(the impl lane records the exact baseline from 2a18c2c before changing anything).

### Fresh RA scope (required before flips re-point)
Re-derive the 36 thunk (type, callee) pairs and 42 ctor (type, shape) pairs from the exe
(RA-GB/RA-GC tables are the expected values, not inherited proof); element-audit the 7 new
variants' type bytes and the 41 ctor constructions against the canon +0xC field of each
kind (mandatory: InfoGeneralTopic aux-field argument, ExtraObject55 caveat S4, the
0x39/0x62 name seam S3); re-run the Q1 remove seam argument on int6's actual
`remove_by_type` body (expected short — established above from the merged file itself).

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 77 rows listed in S2-REHOME-GBGC-ANALYSIS-STATUS.md (ledger-S001 G-B lines 272, 289,
323, 324, 325, 326, 327, 328, 329, 330, 331, 332, 333, 334, 336, 338, 350, 437, 464, 465,
467, 469, 473, 477, 483, 485, 486, 487, 490, 491, 494, 496, 497, 500, 504, 505 and G-C
lines 215, 216, 218, 220, 222, 224, 226, 228, 229, 232, 672, 675, 676, 687, 691, 692, 694,
696, 698, 721, 728, 731, 734, 735, 737, 739, 740, 745, 747, 749, 750, 756, 761, 763, 765,
767, 769, 770, 771, 773, 785) now stand on commit <REHOME-GBGC commit> (branch
<impl branch>, based on int6 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51), with evidence chain
S2-REHOME-GBGC-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent re-audit) +
<CK status> + <batch status> (PC snapshot build/test PASS), superseding commits 291d55f
(G-B) and 7319068 (G-C) on port/s2-w27 as the evidence basis for those 77 rows.
Ledger-S001 line 685 (0x0041cf30, type 43 ExtraTeleport ctor) is NOT re-pointed — its
flip remains on the w27 basis (7319068), pointer-flattened exclusion, RA-justified in
this analysis (Q2). No ledger edits were made by the analysis lane."

---

## Q4 — Seams (all NON-BLOCKING for these 78 rows, with reasons)
- **S1 Presence width 18 vs 21, as it touches remove's bit-clear.** Canon remove clears
  the bit only under `(type>>3) < 0x12`; int6's `mark_type` has the identical guard, so
  the width difference cannot diverge on the clear path. Widest types in scope: G-B
  remove ≤ 91 (flag byte ≤ 11), G-B lookup ≤ 117 (byte 14), G-C ctor type 140 (byte 17 —
  the LAST byte int6 stores; `add`/`mark_type` handle it, and REHOME-GA's row 399 already
  flipped type 137 on this array). No row reaches byte 18+. The latent debt stays
  recorded against the future save/load rows only (REHOME-GA Q4). NON-BLOCKING.
- **S2 RoomData portals (RA-REHOME-GA seam S3).** int6's RoomData omits canon's portals
  list. Type 0x7B (123) appears in NO G-B/G-C row (nearest: G-B lookup type 117, remove
  type 91; G-C type 130 is ExtraReservedMarkers, a different kind). No path in this batch
  reads portals. Belongs to the RoomData class rows' own future audit (already recorded
  in STEP2-STATUS at EXE-14). NON-BLOCKING, does not touch these rows.
- **S3 Type-name mismatch 0x39 / 0x62.** RA-GC's binary RTTI proof: type 57 (0x39) =
  ExtraItemDropper, type 98 (0x62) = ExtraMultiBoundData. int6 names its 0x39 struct
  `ExtraMultiBoundData` and its 0x62 struct `ExtraDataValue62`. Both are single-dword
  (`data: u32`) — every observable in the ctor/remove/lookup traces is identical; only
  the Rust identifier differs from the RTTI name. The impl lane must NOT rename either
  struct in this batch (other flipped rows and getters cite the current names); record
  for the coordinator as a naming-debt note. NON-BLOCKING.
- **S4 ExtraObject55 (type 85) unit payload.** Canon's TalkingActor ctor zeroes an actor
  field at +0xC; int6's unit struct stores nothing, so that one store is unmodelled.
  Within int6's closed surface no path reads a 0x55 payload dword (no projection arm;
  the typed getter returns the entry itself, per the struct's own doc). The ctor's
  return (the entry, with correct type identity) is exact. G-B lines 486/487 (lookup /
  remove of type 85) operate on the entry, not the payload — unaffected. The batch RA
  must re-confirm the no-reader claim; if a future 0x55 payload row is audited it will
  need the field added then. NON-BLOCKING for line 785.
- **S5 Remove destroy = drop vs canon vtable deleting-destructor (RA-GB seam (a)).**
  Carries over unchanged: derived-entry destructor side effects belong to derived types
  whose payloads are dwords/typed fields in this module; for the heap-payload variants
  among G-B remove types (type 65 String, type 13 Script handles) Rust drop IS the
  in-model destructor. Nothing observable within the modelled surface is lost.
  NON-BLOCKING.
- **S6 ExtraInfoGeneralTopic auxiliary `data_serialized_len`.** The ctor construction
  passes 0 for it. It is int6's own save-size auxiliary (ExtraPackage pattern, proven in
  REHOME-GA-IMPL), not a canon entry field; the canon ctor body stores only +0xC
  (RA-GC: exactly 7 instructions). NON-BLOCKING; RA confirms as part of its ctor audit.
- **S7 Remove/lookup cache + epoch (RA-GB seam (b)).** Canon remove bumps the epoch and
  zeroes a TLS cache slot (type ≤ 0x8C); int6's cache is never populated and
  `remove_by_type` invalidates it. GA proved the cache can never return an entry the
  walk would not; remove only invalidates. NON-BLOCKING.

---

## Implementation plan (for the impl lane — no further design decisions needed)
Base: int6 @ 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51. New worktree as a LOCAL clone of
A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator
assigns), git identity set immediately. ONE file changes:
crates/fo3_gamebryo_core/src/extra_data.rs.
1. Add the 7 single-dword variants (0x09, 0x12, 0x2D, 0x3E, 0x5E, 0x60, 0x82) exactly per
   §New variants (struct + ::new, enum arm, type_id arm, is_not_equal arm,
   payload_dword_at arm at 0xC, typed getter, partial-variant doc comment).
2. Add the 36 G-B wrapper methods on `ExtraDataList` with w27's names
   (`entry_for_type_<T>` / `remove_entry_for_type_<T>`), one-line delegations to
   `get_by_type` / `remove_by_type`. Do NOT modify `get_by_type`, `remove_by_type`,
   `add`, or any existing body.
3. Add the 41 `ExtraData::new_for_type_<T>` associated constructors per the Q2 tables
   (22 no-arg, 19 one-arg). Do NOT create `new_for_type_43`.
4. Add the `gb_gc_rehome_tests` module with the 14 tests in Q3 (ENTRY_TABLE 12,
   REMOVE_TABLE 24, NOARG_CTOR_TABLE 22, ARG_CTOR_TABLE 19 as the row censuses).
5. Scoped PC build/test only: `cargo test -p fo3_gamebryo_core extra_data` (private
   CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless; VM flock rule if any VM-side check
   is run). Record baseline test total at 2a18c2c first; final = baseline + 14, 0 failed.
6. Local commit only, no push, no ledger edits. Then: fresh RA (scope in Q3) → CK →
   batch lane flips/re-points per the Q3 statement (77 rows; line 685 stays on w27).

## Progress
- [x] Early status written; scratch dir created.
- [x] Source records read (GB/GC impl + RA, GA analysis/impl/RA/batch, INT-14).
- [x] int6 + w27 code fetched; blob SHA-1 identity proven for all three files.
- [x] Q1 remove/lookup element proof against int6's actual bodies.
- [x] Q2 per-row tables complete (78/78 rows dispositioned: 77 re-home, 1 excluded).
- [x] Q3 test plan + re-point statement; Q4 seams (7, all non-blocking).
