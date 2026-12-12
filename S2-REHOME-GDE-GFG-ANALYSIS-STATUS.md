# S2-REHOME-GDE-GFG-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-GDE-GFG-ANALYSIS (READ-ONLY analysis, VM-side; no code changes, no ledger edits, no PC builds)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-gde-gfg-analysis/

## VERDICT: RE-HOME 32 of 36 slice rows; 4 G-D rows STAY on w27 basis (83, 84, 132, 133)
G-D: 6/10 re-home (2 needing new single-dword variants). G-E: 10/10 re-home.
G-F: 8/8 re-home (7 needing new `payload_dword_at` arms on existing variants, 1 new variant).
G-G: 8/8 re-home (no model change — a new gated seam composed from existing primitives).
Deferred 5 rows: ALL FIVE EXCLUSIONS STILL HOLD (lines 276, 279, 468, 579, 685) — GA+GBGC
changed nothing for them; GBGC re-homed only the unlink/drop-shaped rows of those types.
New variants required (3): types 0x06, 0x38, 0x52 — all via the REHOME-GA/GBGC single-dword
pattern. New projections required: `payload_dword_mut` (6 arms) and `set_payload_dword_at`
(10 arms). NO new lookup seam is needed: int6 already carries `get_by_type_mut`, and its
`remove_entry(index)` already reads the cleared type from the removed entry itself.

## Sources read (exact)
Records: S2-GEN-S001-GD-IMPL-STATUS.md + S2-RA-GEN-S001-GD-STATUS.md (10/10 PASS @ 1479609);
S2-GEN-S001-GE-IMPL-STATUS.md + S2-RA-GEN-S001-GE-STATUS.md (10/10 PASS @ d25330d, list-add
0x40a320 jump tables decoded); S2-GEN-S001-GFG-IMPL-STATUS.md + S2-RA-GEN-S001-GFG-STATUS.md
(16/16 PASS @ 231cf08, remove-by-entry callee 0x40ecb0 disassembled in full);
S2-REHOME-GA-ANALYSIS-STATUS.md + S2-REHOME-GBGC-ANALYSIS-STATUS.md (method templates);
S2-RA-REHOME-GBGC-STATUS.md (PASS 77/77 @ 7886575, line-685 exclusion re-justified);
STEP2-STATUS.md INT-16 record (int6 @ f28e94b contains GA 50 + GBGC 77).
Code (identity proven by git blob SHA-1, recomputed locally and cross-checked on PC):
- int6 extra_data.rs @ f28e94b43ee82ab03097cf9ede2d190a2ce5020e — blob
  c5bd7458c3345f83e058dd29fd4cdb1c26dee593 (PC `git rev-parse f28e94b:...extra_data.rs`
  returned exactly this). Local copy: scratch/int6-f28e94b-extra_data.rs (5,462 lines).
- w27 extra_data.rs @ 231cf08 — blob 663ce7c0c899dcf594338b4502ab2e91e6081cfe
  (== RA-GFG-proven blob). Local copy: scratch/w27-231cf08-extra_data.rs (1,960 lines).
Censuses computed programmatically over the int6 file (scratch/census.py, census2.py):
109+ variants with type_id arms; `new_for_type_<T>` present for exactly 41 types;
`payload_dword_at` arms enumerated arm by arm; per-scope-type variant/field tables below
are from that census, not from memory.

### The int6 primitives this re-home stands on (all re-read in the audited file)
- `get_by_type` (:259-271) — GA-proven 0x40a4c0 contract (has_type gate, dead cache, first-match).
- `get_by_type_mut` (:273-280) — ALREADY EXISTS:
  ```rust
  pub fn get_by_type_mut(&mut self, type_id: u8) -> Option<&mut ExtraData> {
      if !self.has_type(type_id) { return None; }
      let pos = self.entries.iter().position(|e| e.type_id() == type_id)?;
      Some(&mut self.entries[pos])
  }
  ```
  Element-equal to canon's lookup on the mutable path: `has_type` fuses gate 1
  (flag-byte ≥ 0x12 → false) and gate 2 (presence bit) in canon order; `position()` is the
  first-match walk in Vec order (≡ chain order under `add`, GA/GBGC-proven); no cache
  probe — the cache is never populated (GA proof), so the probe's absence is unobservable.
  It predates the re-homes (W2 line) and has never been row-audited; the fresh RA for this
  batch element-audits it (expected short — 8 lines, argument above).
- `remove_by_type` (:248-254) — GBGC-proven 0x40a3f0 contract (ungated scan, unconditional
  post-removal bit clear under the <0x12 guard inside `mark_type` :204-216).
- `remove_entry(index)` (:300-308) — removes `entries[index]`, invalidates cache, and
  clears the bit for `removed.type_id()` — the type read FROM THE REMOVED ENTRY, exactly
  as canon's remove-by-entry callee reads the entry's own type byte (RA-GFG Audit 2.3).
- `add` (:236-246) — RA-GA/RA-GBGC-proven whole 0x40a320: prepend set
  {0x0C,0x0D,0x0E,0x15,0x2B} via insert(0), all other types push, presence set post-link
  under the same <0x12 guard.
- `field_dword_or_zero` (:4576-4583) — GA's helper, already on int6 in identical form.

---

## Q1 — G-D (10 rows): the mutable seam

**No new lookup seam is needed.** w27's `get_extra_data_mut` (RA-GD-proven textually
identical to the immutable lookup except mutability) is expressed on int6 by the EXISTING
`get_by_type_mut` (above). The only new code is the mutable payload projection, symmetric
to `payload_dword_at`:

```rust
pub fn payload_dword_mut(&mut self, byte_offset: usize) -> Option<&mut u32>
```
Arms at 0xC only, one per variant whose +0xC slot is a genuine u32/FormRef dword (or a
u32 array element documented as the +0xC word); **every other variant returns None** —
in particular ExtraLock / ExtraTeleport / ExtraLastFinishedSequence / ExtraRoomData,
extending GA's in-file exclusion pin (`inlined_object_payloads_have_no_dword_projection`)
to the mutable projection. Wrappers keep w27's names and form:
`field_ref_for_type_<T>_at_dword_0(&mut self) -> Option<&mut u32>
{ self.get_by_type_mut(T).and_then(|e| e.payload_dword_mut(0xC)) }`.
Trace: gate → presence → first-match (via get_by_type_mut) → Some(&mut dword) on hit,
None ≡ canon null on miss — identical to RA-GD's proven contract; the &mut-aliasing
judgement carries over unchanged (RA-GD Audit 2, non-blocking).

**Why 4 rows cannot take this vehicle** (the GA exclusion logic, applied per variant):
the uniform port vehicle for a returned dword address is `&mut u32`. Where int6's +0xC
slot is not u32 storage, no safe-Rust `&mut u32` to it exists (the file contains no
`unsafe`), and returning None on a present entry would be observably WRONG (canon
returns entry+0xC). Those rows stay on the w27 basis — the same disposition GA took for
its 4 pointer rows, and for the same reason: the dword has no u32 counterpart in this
representation. (For types 84/132 the underlying STATE is reachable through int6's
existing typed `_mut` getters — this is a signature-level exclusion of the uniform
vehicle, not a capability gap. Adopting per-type reference vehicles, e.g. &mut f32 /
&mut i32, would be a new design decision for the coordinator, not something a re-home
may invent; it is NOT taken here.)

### G-D per-row table (10) — all disp 0xC
Class: A = mut arm on existing variant; B = new single-dword variant first; X = EXCLUDED, stays w27.
| line | VA | type | class | int6 basis |
|---|---|---|---|---|
| 277 | 0x0040aa10 | 104 | A | ExtraTimedValue { timed: TimedValueData { words: [u32; 4] } } — mut arm `&mut v.timed.words[3]`: the file's own `TimedValueData::field_at_0c()` (:116-120) documents words[3] as "the word at offset 0x0C". RA MUST re-verify the words[3] ≡ entry+0xC indexing from the canon timed-value evidence (see seam S5) |
| 390 | 0x0040c5b0 | 56 | B | NO int6 variant → NEW ExtraDataValue38 { value: u32 } (GBGC pattern), then mut arm |
| 402 | 0x0040c9e0 | 82 | B | NO int6 variant → NEW ExtraDataValue52 { value: u32 }, then mut arm |
| 405 | 0x0040caa0 | 83 | **X** | ExtraObject53 is a UNIT struct ("keyed-map object; its map operations live in another unit", :996-998) — no +0xC dword storage exists to lend. Adding a field would change its is_not_equal (currently constant false) and equality surfaces, unaudited for this type. Stays on w27 basis 1479609 |
| 410 | 0x0040cbe0 | 84 | **X** | ExtraFloatValue54 { value: f32 } — the +0xC dword is f32 storage; no safe `&mut u32` to it. Stays on w27 basis 1479609 |
| 413 | 0x0040cc40 | 87 | A | ExtraPair57 { data: u32, extra: u32 } — mut arm `&mut v.data` |
| 415 | 0x0040cd00 | 101 | A | ExtraDataValue65 { value: u32 } — mut arm `&mut v.value` |
| 416 | 0x0040cd20 | 102 | A | ExtraDataValue66 { value: u32 } — mut arm `&mut v.value` |
| 417 | 0x0040cd40 | 132 | **X** | ExtraDataValue84 { value: i32 } — i32 storage; no safe `&mut u32` to it (value-level `as` reinterpretation exists for reads/stores, not for a lent reference). Stays on w27 basis 1479609 |
| 418 | 0x0040cd60 | 133 | **X** | ExtraLitWaterRefs { refs: Vec<FormRef> } — canon's +0xC word is the held object's internal list-head pointer; int6's Vec has no u32 slot for it. Pointer-class, same as GA's 4. Stays on w27 basis 1479609 |

---

## Q2 — G-E (10 rows): set-or-create-or-remove setters

Canon shape (RA-GE element-proven): value tested FIRST — zero → remove callee 0x40a3f0;
nonzero → lookup; found → store at +0xC; miss → per-type no-arg ctor → store at +0xC →
list-add 0x40a320. On int6, every element already exists or is specified here:

(a) **Lookup**: `get_by_type_mut` (Q1) — same proven contract the found-path store needs.
(b) **Store**: one new value-projection, the exact inverse of `payload_dword_at`'s reads:
    ```rust
    pub fn set_payload_dword_at(&mut self, byte_offset: usize, value: u32) -> bool
    ```
    Arms at 0xC for the 10 setter types' variants: direct store for u32/FormRef fields,
    `value as i32` for the two i32 fields (types 60, 99 — bit-exact, the inverse of the
    `as u32` reads the GA/GBGC projections perform on the same fields). This is why G-E
    re-homes 10/10 while G-D cannot: a store needs only bit reinterpretation, never a
    lent reference. The helper returns whether a slot existed; the setter's control flow
    never branches on it (every reachable entry has the slot — RA verifies per type).
(c) **Construction on miss**: verified against the int6 `new_for_type_<T>` census —
    **all 9 G-C1 ctors the slice uses are present after GBGC**: types 3, 59, 81, 60, 11,
    68, 116, 103, 99 all appear in the 41-type census. Type 55's ctor is NOT among them
    (see below).
(d) **Tail-link add**: NO new seam. w27 needed `add_entry_at_tail` because its
    `add_entry` was a head-link construction helper; int6's `add` IS the whole canon
    0x40a320 (RA-GA re-disassembly + RA-GBGC re-verification). RA-GE decoded the jump
    tables: head-insert set = {12,13,14,21,43}; **none of the 10 G-E types is in that
    set, and none is even in the switch's 12..43 range** (3 and 11 underflow; 55, 59,
    60, 68, 81, 99, 103, 116 exceed it), so every created entry takes canon's tail
    branch = int6 `add`'s `push` branch, and the post-link presence set is `add`'s
    `mark_type(type, true)` under the identical <0x12 guard (all 10 types have
    flag-byte ≤ 14). Vec order ≡ chain order for created entries, duplicates included.
(e) **Zero→remove**: `remove_by_type` — RA-GBGC-verified element-equal to 0x40a3f0,
    including the unconditional bit clear. The setter calls it unconditionally on
    value == 0, exactly as canon calls the callee (RA-GE Audit 3).

Setter form (one private helper + 10 wrappers keeping w27's names):
```rust
fn set_or_create_value(&mut self, type_id: u8, value: u32, construct: fn() -> ExtraData) {
    if value == 0 { self.remove_by_type(type_id); return; }
    if let Some(entry) = self.get_by_type_mut(type_id) {
        entry.set_payload_dword_at(0xC, value); return;
    }
    let mut entry = construct();
    entry.set_payload_dword_at(0xC, value);
    self.add(entry);
}
```
**Type 55 construction (line 384)**: canon ctor 0x41dd00 (alloc 0x14) stores type byte,
next=0, dword@+0xC = 0, and zeroes the BYTE at +0x10 (RA-GE Audit 1.7). int6's variant is
ExtraEnableParentRef { reference: FormRef, flags: u8 } with `ExtraEnableParentRef::new(0)`
= { reference: 0, flags: 0 } (:1431) — reference is the +0xC dword (it already has a
`payload_dword_at` 0xC arm returning it) and flags is the +0x10 byte, so `::new(0)`
reproduces every defined store of the canon ctor, with no undefined remainder (int6's
flags byte is fully stored, where canon leaves +0x11..+0x13 uninitialised — no defined
behaviour differs). The setter therefore constructs INLINE via a small constructor
closure returning `ExtraData::ExtraEnableParentRef(ExtraEnableParentRef::new(0))` —
mirroring w27's inline `construct_entry_for_type_55`, and **no `new_for_type_55` is
created** (see seam S4 on the standalone ctor row).

### G-E per-row table (10) — all value disps +0xC
| line | VA | type | ctor on int6 (miss path) | +0xC field written (found & create) |
|---|---|---|---|---|
| 384 | 0x0040c440 | 55 | INLINE ExtraEnableParentRef::new(0) (no new_for_type_55; see S4) | reference: FormRef (direct) |
| 396 | 0x0040c710 | 3 | new_for_type_3 ✓ present | ExtraDataValue03.value: u32 |
| 398 | 0x0040c800 | 59 | new_for_type_59 ✓ present | ExtraDataValue3B.value: u32 |
| 401 | 0x0040c910 | 81 | new_for_type_81 ✓ present | ExtraDataValue51.data: u32 |
| 433 | 0x0040d040 | 60 | new_for_type_60 ✓ present | ExtraDataValue3C.value: i32 (`as i32`) |
| 443 | 0x0040d3d0 | 11 | new_for_type_11 ✓ present | ExtraDataValue0B.value: u32 |
| 449 | 0x0040d6d0 | 68 | new_for_type_68 ✓ present | ExtraDataValue44.value: u32 |
| 451 | 0x0040d7c0 | 116 | new_for_type_116 ✓ present | ExtraDataValue74.data: u32 |
| 453 | 0x0040d8b0 | 103 | new_for_type_103 ✓ present | ExtraDataValue67.value: u32 |
| 455 | 0x0040d9a0 | 99 | new_for_type_99 ✓ present | ExtraDataValue63.value: i32 (`as i32`) |

---

## Q3 — G-F (8 rows): branched accessors

Canon computation (RA-GFG Audit 1) is IDENTICAL to G-A's — lookup → dword at disp, absent
→ 0; only the branch form (jne vs je) differs, and the branch form is a vehicle. int6
already has the exact vehicle: the GA wrappers' `field_dword_or_zero` helper (above).
Each row re-homes as `field_for_type_<T>_at_dword_<N>(&self) -> u32
{ self.field_dword_or_zero(T, disp) }` — w27's names, which do not collide with any int6
name (verified: none of the 8 names exists in the int6 file). The only work is the
projection arms: `payload_dword_at` today has NO arm for 7 of the 8 types' variants, and
type 6 has no variant at all. Each needed field is the variant's +0xC field whose identity
the GBGC ctor audit already verified (the ctor stores its argument/zero into exactly that
field for types 4, 7, 8, 89, 129, 140), plus type 14's second field.

**Type 14 / +0x10 check (the brief's explicit question)**: variant ExtraIntValue0E
{ value: u32, field_10: u32 } — the struct itself documents field_10 as "Second field of
the action entry, at offset 0x10" (:~1040 area, census-extracted). `payload_dword_at`'s
offset parameter covers it once an arm is added in the established multi-offset form
(the ExtraPackage / ExtraPair2E / ExtraScript pattern): `0xC => v.value, 0x10 =>
v.field_10`. Covered — no model change.

### G-F per-row table (8)
Class: A = wrapper + new projection arm on existing variant; B = new variant first.
| line | VA | type | disp | class | int6 basis (arm to add) |
|---|---|---|---|---|---|
| 346 | 0x0040bb20 | 14 | 0x10 | A | ExtraIntValue0E — arm `0xC => value, 0x10 => field_10` |
| 351 | 0x0040bbe0 | 4 | 0xC | A | ExtraRegionList — arm `0xC => region_list` |
| 352 | 0x0040bbf0 | 7 | 0xC | A | ExtraCellMusicType — arm `0xC => value as u32` (i32 field) |
| 355 | 0x0040bc40 | 129 | 0xC | A | ExtraDataValue81 — arm `0xC => value` |
| 356 | 0x0040bc60 | 8 | 0xC | A | ExtraCellClimate — arm `0xC => climate` (FormRef) |
| 357 | 0x0040bc70 | 89 | 0xC | A | ExtraCellImageSpace — arm `0xC => image_space` (FormRef) |
| 358 | 0x0040bc80 | 140 | 0xC | A | ExtraDataValue8C — arm `0xC => value` (GBGC test 10 pattern-matched this field directly precisely because no arm existed; the arm now supersedes that workaround for THIS row only — do not touch the GBGC test) |
| 562 | 0x004117d0 | 6 | 0xC | B | NO int6 variant → NEW ExtraDataValue06 { value: u32 } (GBGC pattern, incl. its 0xC arm) |

Note (per GBGC precedent): adding these arms changes `payload_dword_at` results for
types 4, 7, 8, 89, 129, 140, 14 from None to Some — no flipped row reads those types
through the projection today (GBGC RA verified the no-reader position for the ctor
batch), so no existing row's evidence is disturbed; the fresh RA re-confirms this.

---

## Q4 — G-G (8 rows): remove-if-present (remove-by-entry)

Canon shape (RA-GFG Audit 2, callee 0x40ecb0 disassembled in full): the wrapper gates on
the flag-gated lookup FIRST; on found only, the callee unlinks the first match (via a
predecessor search), destroys it (deleting destructor, flag 1), and clears the presence
bit — with the type read FROM THE ENTRY's own byte, gated `(type>>3) < 0x12`, reached
ONLY on the found path. int6's `remove_by_type` is the WRONG primitive for this (ungated
scan, clear on both paths — RA-GBGC-verified as 0x40a3f0's contract), and no existing
int6 body has the gated shape. The seam is a new private helper composed from existing
primitives — no primitive is modified:

```rust
fn remove_found_entry(&mut self, data_type: u8) {
    if self.get_by_type(data_type).is_none() {
        return;
    }
    if let Some(pos) = self.entries.iter().position(|e| e.type_id() == data_type) {
        drop(self.remove_entry(pos));
    }
}
```
Element-by-element vs RA-GFG's callee audit:
| Canon element | int6 composition | Equal? |
|---|---|---|
| Wrapper gates on flag-gated lookup; absent ⇒ NOTHING happens (flag untouched, hidden entry survives) | `get_by_type` is the GA-proven gated lookup; early return before any mutation | YES |
| Callee null-entry early return before any flag clear | Unreachable in the composition (helper runs only after a found lookup); the early return covers it | YES (vacuous) |
| Unlink the FIRST match (predecessor's next, or head) | `position()` finds the first match in Vec order (≡ chain order under `add`); `entries.remove(pos)` via remove_entry yields the identical resulting sequence | YES |
| Destroy via vtable deleting destructor (flag 1) | `drop(...)` of the removed typed value = in-model destructor (GB seam (a) class) | YES in-model |
| Flag clear with type read FROM THE ENTRY | `remove_entry` clears `mark_type(removed.type_id(), false)` — the removed entry's own type, not the argument | YES |
| Clear gated `(type>>3) < 0x12` | Guard inside `mark_type` | YES |
| Clear on FOUND PATH ONLY | The clear sits inside `remove_entry`, called only after the gated lookup found an entry | YES |
| Duplicate case: first duplicate removed, flag cleared, survivor lookup-invisible | Identical instruction order (gate → first-match position → remove → clear) | YES |
| Epoch bump / TLS cache-slot zeroing (type ≤ 0x8C) / lock | `remove_entry` invalidates the never-populated cache; rest unmodelled, GA/GB-proven non-observable | YES |
| Delete-flag-0 branch (zero next, keep entry) | Not modelled — exercised by NO G-G row (all push 1, RA-GFG Audit 3) | n/a |
Wrappers keep w27's names: `remove_present_entry_for_type_<T>(&mut self)
{ self.remove_found_entry(T) }` (no name collisions on int6 — verified).

### G-G per-row table (8) — payload shape irrelevant (unlink+drop only); variant needed only for constructibility
| line | VA | type | int6 variant |
|---|---|---|---|
| 524 | 0x0040fce0 | 32 | ExtraDataValue20 ✓ |
| 563 | 0x004117e0 | 28 | ExtraDataValue1C ✓ |
| 564 | 0x00411800 | 25 | ExtraPackage ✓ |
| 566 | 0x00411870 | 47 | ExtraIntValue2F ✓ |
| 587 | 0x00412250 | 112 | ExtraDataValue70 ✓ |
| 598 | 0x00413160 | 90 | ExtraNavMeshPortal ✓ |
| 599 | 0x00413180 | 95 | ExtraObject5F (unit) ✓ — drop of a unit value is still the in-model destructor; nothing reads its payload |
| 601 | 0x00413250 | 117 | ExtraDataValue75 ✓ |

---

## Deferred 5 rows — does the exclusion still hold after GA+GBGC?

**Yes, for all five, unchanged.** GA+GBGC added: the `payload_dword_at` projection (arms
only for dword-carrying variants), 17 single-dword variants, 36 lookup/remove wrappers and
41 ctors. None of that gives the four pointer classes a dword slot: they remain inlined
structured objects, and the file's own test `inlined_object_payloads_have_no_dword_projection`
pins `payload_dword_at(0xC) == None` for all four. GBGC re-homed those types' REMOVE rows
(lines 327/328/469 class) precisely because remove never reads the dword — it changed
nothing about reading or writing it.

| line | VA | type / row | why the exclusion still holds |
|---|---|---|---|
| 276 | — | 42 Lock accessor, disp 0xC | Canon +0xC = the LockData* POINTER. int6 ExtraLock { data: LockData } inlines the object (LockData's own fields key/field_04/… are the pointed-to object's fields, not the entry's +0xC word). No dword slot; pinned None |
| 279 | — | 43 Teleport accessor, disp 0xC | Canon +0xC = TeleportData*. int6 ExtraTeleport { data: TeleportData } inlines it; RA-GBGC §3 re-verified there is no ExtraTeleport arm in payload_dword_at. Pinned None |
| 468 | — | 65 LastFinishedSequence accessor, disp 0xC | Canon +0xC = the string object's first word (char*). int6 { sequence: String } holds the text itself; no u32 slot. Pinned None |
| 579 | — | 123 RoomData accessor, disp 0xC | Canon +0xC = RoomData*. int6 ExtraRoomData { data: RoomData { flags: u8, refs: Vec } } inlines it. Pinned None. (The portals omission — seam S2 — is a separate, additional gap for this class's own rows; it is not what blocks this row: the pointer slot itself is absent.) |
| 685 | 0x0041cf30 | 43 ExtraTeleport ctor | Canon stores the argument — a TeleportData* — at +0xC. int6 has no slot for the pointer itself. RA-GBGC §3 justified this exclusion on the implemented code; GBGC deliberately created no new_for_type_43. Unchanged |

Disposition: all 5 stay exactly as they are — 276/279/468/579 remain flipped on the GA-era
position (excluded from the GA re-home, w27 basis 333da37 per REHOME-GA), and 685 remains
on w27 basis 7319068 per REHOME-GBGC. This batch's `payload_dword_mut` must likewise
return None for these four variants, and a new pin test asserts it (Q5 test 12).

---

## Q5 — Test plan and flip re-point statement

New test module `gd_ge_gf_gg_rehome_tests` in int6's extra_data.rs (in-file child module —
flag-surgery tests may touch `entries`/`presence` directly, the REHOME-GA/GBGC-sanctioned
adaptation; all other planting goes through the public `add`).

From G-D's 5 tests (w27 @ 1479609), adapted — FIELD_REF_TABLE now holds the 6 re-homed types:
1. `field_ref_table_covers_every_row` — table = {(277,104),(390,56),(402,82),(413,87),
   (415,101),(416,102)}; distinct types.
2. `every_field_ref_points_at_payload_dword_zero` — plant each type via its typed
   constructor / variant literal + `add` with distinguishable dwords; assert the ref
   reads dword 0, write 0x5A5A_5A5A through it, cross-read via `get_by_type` +
   `payload_dword_at(0xC)` (arms for 87/101/102/56/82 must therefore ALSO be added to
   payload_dword_at — see impl plan step 2; type 104 has no payload_dword_at arm and
   none is added: cross-read it via the typed getter's `timed.field_at_0c()`), and assert
   neighbouring state untouched (for 104: words[2]/words[?] unchanged — assert words[0..3]
   other elements; for 87: `extra` unchanged).
3. `every_field_ref_returns_none_when_type_absent` — empty list + unrelated-type list.
4. `field_ref_lookup_walks_past_nonmatching_entries` — non-matching entries planted ahead.
5. `field_ref_respects_presence_flag_gate` — entry planted via `add`, presence bit
   cleared directly, ref is None; bit restored, ref returns the planted dword.
From G-E's 6 tests (w27 @ d25330d):
6. `set_or_create_table_covers_every_row` — SET_OR_CREATE_TABLE = the 10 (line, type) pairs.
7. `every_setter_creates_entry_with_value_when_absent` — all 10: entry found afterwards
   with dword 0 == value (read via payload_dword_at where an arm exists — arms for
   3/59/81/68/116/103 exist from GA; for 55 use the existing arm (reference); for 60/99
   assert the typed field by pattern match — do NOT add payload_dword_at arms for them
   in this batch, no row needs one); chain == [type].
8. `every_setter_appends_created_entry_at_tail` — two planted entries, setter creates →
   order [planted1, planted2, type] (the distinguishing tail case; a head-insert model
   fails it). Note types 3/11 plant order: neither is in add's prepend set, so `add`
   order is the canon order throughout.
9. `every_setter_overwrites_existing_entry_in_place` — order/length unchanged, dword replaced.
10. `every_setter_with_zero_removes_entry` — planted entry removed + lookup-absent;
    zero on absent type creates nothing and (remove_by_type semantics) clears the bit.
11. `type_55_created_entry_has_zeroed_second_dword` — adapted: after create, the typed
    getter shows reference == value and flags == 0 (canon ctor55's +0x10 zero byte;
    int6's flags byte is the +0x10 byte — fully stored, no undefined remainder to model).
From G-F/G-G's 8 tests (w27 @ 231cf08):
12. `branched_accessor_table_covers_every_row` — (type, disp) set incl. (14, 0x10).
13. `every_branched_accessor_returns_planted_field_value` — plant [d0, d1] per type via
    typed constructors (type 14: ExtraIntValue0E::new(d0, d1) — check its ::new signature
    in the impl pass; others single-field); type 14 expects d1, the rest d0.
14. `every_branched_accessor_returns_zero_when_type_absent` — empty list AND
    flag-cleared-entry list → 0.
15. `remove_if_present_table_covers_every_row` — the 8 types.
16. `every_remove_if_present_removes_only_its_type` — target behind another entry.
17. `remove_if_present_does_nothing_when_type_absent` (**distinguishing**) — flag SET,
    no entry: chain unchanged and flag STILL SET (a remove_by_type model fails this).
18. `remove_if_present_respects_presence_flag_gate` (**distinguishing**) — entry planted,
    flag cleared directly: entry SURVIVES (a remove_by_type model fails this).
19. `remove_if_present_removes_first_duplicate_and_clears_flag` — two same-type entries:
    head-side first match removed (survivor payload proves which), flag cleared,
    survivor lookup-invisible.
New tests the re-home itself needs:
20. `new_variant_types_round_trip_through_mut_and_read_paths` — types 0x06, 0x38, 0x52:
    construct → add → get_by_type present with planted dword → payload_dword_at(0xC) ==
    planted (0x06 via its G-F wrapper; 0x38/0x52 via field_ref write then read back) →
    remove_by_type → absent + flag cleared.
21. `pointer_payloads_have_no_mutable_dword_projection` — extends GA's exclusion pin:
    `payload_dword_mut(0xC) == None` for ExtraLock / ExtraTeleport /
    ExtraLastFinishedSequence / ExtraRoomData (default-constructed), AND no
    field_ref wrapper exists for types 83/84/132/133 (asserted structurally: the
    FIELD_REF_TABLE in test 1 contains exactly the 6 re-homed types).
22. `excluded_gd_types_are_not_claimed` — a table-level pin: EXCLUDED_FIELD_REF_TYPES =
    {83, 84, 132, 133} disjoint from FIELD_REF_TABLE.
Expected totals: fo3_gamebryo_core scoped run = int6 baseline at f28e94b (impl lane
records it before changing anything; the file carries 21 tests today per census) + 22
new tests, 0 failed.

### Fresh RA scope (required before flips re-point)
Re-derive the 36 rows' (type, disp/shape) parameters from the exe (the RA-GD/GE/GFG
tables are expected values, not inherited proof); element-audit: `get_by_type_mut`
against 0x40a4c0; the 6 `payload_dword_mut` arms (mandatory: the TimedValue words[3]
indexing, S5); the 10 `set_payload_dword_at` arms against each variant's GBGC-verified
+0xC field; the 8 new `payload_dword_at` arms (mandatory: ExtraIntValue0E field_10 at
0x10); the 3 new variants' type bytes; the `remove_found_entry` composition against
0x40ecb0 (expected short — established above from the merged file itself); and the
no-existing-reader re-confirmation for the newly-armed types (Q3 note).

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 32 rows listed in S2-REHOME-GDE-GFG-ANALYSIS-STATUS.md (ledger-S001 G-D lines 277,
390, 402, 413, 415, 416; G-E lines 384, 396, 398, 401, 433, 443, 449, 451, 453, 455;
G-F lines 346, 351, 352, 355, 356, 357, 358, 562; G-G lines 524, 563, 564, 566, 587,
598, 599, 601) now stand on commit <REHOME-GDE-GFG commit> (branch <impl branch>, based
on int6 f28e94b43ee82ab03097cf9ede2d190a2ce5020e), with evidence chain
S2-REHOME-GDE-GFG-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent
re-audit) + <CK status> + <batch status> (PC snapshot build/test PASS), superseding
commits 1479609 (G-D), d25330d (G-E) and 231cf08 (G-F/G-G) on port/s2-w27 as the
evidence basis for those 32 rows. Ledger-S001 lines 405 (type 83), 410 (type 84), 417
(type 132) and 418 (type 133) are NOT re-pointed — their flips remain on the w27 basis
(1479609), exclusions RA-justified in this analysis (Q1). Lines 276, 279, 468, 579 and
685 are likewise NOT re-pointed and remain as previously recorded. No ledger edits were
made by the analysis lane."

---

## Q6 — Seams (one BLOCKING-adjacent note for the coordinator; the rest NON-BLOCKING)

- **S1 Presence width 18 vs 21 (latent debt, carried from REHOME-GA Q4).** Widest types
  in this batch: G-D 133 (flag byte 16), G-F 140 (byte 17 — the LAST byte int6 stores),
  G-G 117 (byte 14), G-E 116 (byte 14). No row reaches byte 18+, and every flag access
  in the four seams goes through `has_type`/`mark_type`, whose <0x12 guard matches
  canon's on both the read and clear paths. The debt stays recorded against the future
  save/load rows only. NON-BLOCKING.
- **S2 RoomData portals.** int6's RoomData { flags, refs } still omits canon's portals
  list. Type 123 appears in NO G-D/G-E/G-F/G-G row; the deferred accessor row 579 is
  blocked by the absent pointer slot (deferred table), not by portals. Belongs to the
  RoomData class rows' own future audit (already recorded in STEP2-STATUS at EXE-14).
  NON-BLOCKING for these 36 rows; does not unblock row 579 either.
- **S3 Cache/epoch/lock coherence.** Canon's lookup cache, the remove-by-entry callee's
  epoch bumps + TLS slot zeroing, and the list lock are unmodelled in all four seams —
  the GA/GB-proven class: int6's cache is never populated, and every seam here only
  reads through the scan or invalidates. `get_by_type_mut` omits even the (dead) cache
  probe that `get_by_type` performs — unobservable by the same proof. NON-BLOCKING.
- **S4 The type-55 standalone ctor row is NOT claimed by this re-home.** The G-E slice
  explicitly did not claim it (no `new_for_type_55` on w27), and this re-home follows
  suit: the type-55 setter constructs inline via the pre-existing
  `ExtraEnableParentRef::new(0)`, and no `new_for_type_55` is created. The standalone
  ctor body (0x41dd00) therefore remains an unimplemented row for its own lane,
  exactly as the G-E record left it. (This lane could not locate a 0x0041dd00 row in
  ledger-S001 — the VA appears there only inside line 384's trace text — so the row
  likely sits in a sibling chunk's census; the coordinator confirms its ledger home.
  Either way it is out of this batch's scope and untouched by it.) NON-BLOCKING for
  the 36 rows; the setter's construction is fully expressed without it.
- **S5 TimedValue words[3] indexing (type 104).** The mut arm targets
  `timed.words[3]` on the strength of int6's own documented convention
  (`TimedValueData::field_at_0c` :116-120: "The word at offset 0x0C"). That convention
  was asserted by whichever unit flipped the timed-value rows; it has no caller inside
  this file. The fresh RA MUST re-verify it against the canon timed-value evidence —
  if the indexing were off, the fix is a one-token index change inside the same
  disposition (the row stays class A either way, since words[] is u32 storage).
  NON-BLOCKING for the analysis; a mandatory RA check for the flip.
- **S6 G-D exclusions are vehicle-level, not capability-level (types 84/132).** The
  underlying state is mutable today via int6's typed `_mut` getters
  (get_extra_float_value54_mut, get_extra_data_value84_mut). If the coordinator ever
  adopts per-type reference vehicles for the field-address family, rows 410/417 become
  re-homable with NO model change; rows 405 (unit — needs a storage field + comparator
  audit) and 418 (pointer-class) would still need model work. Recorded so the
  exclusion is not misread as "int6 cannot hold these values". NON-BLOCKING; no action
  in this batch.
- **S7 Destroy = drop (carried).** G-G's destroy and G-E's zero-path destroy use Rust
  drop of the typed variant as the in-model deleting destructor — the GB seam (a)
  position, unchanged. For G-G's heap-payload types in scope (type 25 ExtraPackage's
  scalar fields) nothing observable within the modelled surface is lost. NON-BLOCKING.
- **S8 Alloc-failure / SEH (G-E, carried from RA-GE Audit 4).** Canon's alloc-failure
  path is an unconditional null dereference (crash class); the port's allocator aborts
  — same observable class under the standing crash-equivalence rule. SEH frames are
  vehicles. NON-BLOCKING.

---

## Implementation plan (for the impl lane — no further design decisions needed)
Base: int6 @ f28e94b43ee82ab03097cf9ede2d190a2ce5020e. New worktree as a LOCAL clone of
A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator
assigns), git identity set immediately. ONE file changes:
crates/fo3_gamebryo_core/src/extra_data.rs.
1. Add the 3 single-dword variants (0x06, 0x38, 0x52) exactly per the GBGC §New-variants
   pattern (struct ExtraDataValue<HEX> { value: u32 } + ::new, enum arm, type_id arm,
   is_not_equal arm `a != b`, payload_dword_at arm at 0xC, typed getter, partial-variant
   doc comment).
2. Add `payload_dword_at` arms: ExtraIntValue0E (0xC|0x10), ExtraRegionList,
   ExtraCellMusicType (`as u32`), ExtraDataValue81, ExtraCellClimate, ExtraCellImageSpace,
   ExtraDataValue8C (all 0xC) — for Q3; plus 0xC arms for ExtraPair57 (data),
   ExtraDataValue65, ExtraDataValue66 — needed only as the read-back path for Q1's
   write-through test; do NOT add arms for types 60/99 or the four pointer variants.
3. Add `ExtraData::payload_dword_mut` with the 6 arms of Q1 (104 words[3], 87, 101, 102,
   0x38, 0x52); None for everything else.
4. Add `ExtraData::set_payload_dword_at` with the 10 arms of Q2 (i32 arms for types
   60/99 via `as i32`).
5. Add the 6 G-D wrappers (`field_ref_for_type_<T>_at_dword_0`), the private
   `set_or_create_value` helper + 10 G-E wrappers (`set_or_remove_value_for_type_<T>`,
   type 55's constructor closure inline per Q2), the 8 G-F wrappers
   (`field_for_type_<T>_at_dword_<N>` over the existing `field_dword_or_zero`), and the
   private `remove_found_entry` helper + 8 G-G wrappers
   (`remove_present_entry_for_type_<T>`). Do NOT modify `get_by_type`,
   `get_by_type_mut`, `remove_by_type`, `remove_entry`, `add`, or any existing body.
   Do NOT create `new_for_type_55` or any field_ref wrapper for types 83/84/132/133.
6. Add the `gd_ge_gf_gg_rehome_tests` module with the 22 tests of Q5 (FIELD_REF_TABLE 6,
   SET_OR_CREATE_TABLE 10, BRANCHED_ACCESSOR_TABLE 8, REMOVE_IF_PRESENT_TABLE 8).
7. Scoped PC build/test only: `cargo test -p fo3_gamebryo_core extra_data` (private
   CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless; VM flock rule if any VM-side check
   is run). Record the baseline test total at f28e94b first; final = baseline + 22,
   0 failed.
8. Local commit only, no push, no ledger edits. Then: fresh RA (scope in Q5) → CK →
   batch lane flips/re-points per the Q5 statement (32 rows; lines 405/410/417/418 and
   the 5 deferred rows stay on their existing bases).

## Progress
- [x] Early status written; scratch dir created.
- [x] Source records read (GD/GE/GFG impl + RA, GA + GBGC analyses, RA-GBGC, INT-16 record).
- [x] int6 + w27 code fetched; blob SHA-1 identity proven for both files.
- [x] Q1 mutable seam specified (existing get_by_type_mut + new payload_dword_mut); 10/10 rows dispositioned (6 re-home, 4 excluded).
- [x] Q2 setters: all 9 ctors verified present, type 55 inlined, add ≡ tail branch verified; 10/10 dispositioned.
- [x] Q3 branched accessors: 8/8 dispositioned (7 new arms, 1 new variant; type-14 0x10 covered by field_10).
- [x] Q4 remove-by-entry seam composed from get_by_type + remove_entry; 8/8 dispositioned.
- [x] Deferred 5 rows: all exclusions re-verified as still holding.
- [x] Q5 test plan (22 tests) + re-point statement; Q6 seams (8, all non-blocking for the batch).
