# S2-REHOME-SL3-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-SL3-ANALYSIS (VM-side, READ-ONLY analysis; no code changes, no ledger edits, no flips, no builds)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl3-analysis/

## VERDICT: RE-HOME 16 of 22 rows; 6 STAY-W27 (all of R24 + R25)
- RE-HOME: R8 ×4 (types 7/129/8/89), R22 ×3 (33/34/12), R23 ×3 (120/121/97), R52 ×2 (66/61), R53 ×2 (66/61), R54 ×2 (type 20) — all class A (additive): every construction the rows need already exists on the post-INT-20 int6 surface as an RA-proven `new_for_type_*` ctor or a variant `::new`; the ONLY new surface is 12 `set_payload_dword_at` arms at 0xC (the int6 store vehicle for these variants — see §Store vehicle) plus 6 private helpers + 16 wrappers composed from existing int6 primitives. No new variant. No existing int6 body is modified.
- STAY-W27: R24 ×3 + R25 ×3 (types 56/58/82). The child-key SEQUENCE — the payload model both groups stand on — needs variable-length payload storage. int6's variants for these types are single-dword structs (type 56 `ExtraDataValue38 { value: u32 }`, type 82 `ExtraDataValue52 { value: u32 }`, type 58 `ExtraDataValue3A { value: u32 }` — the last created by the w38 cap itself). A second appended key is a caller-supplied argument store with NO slot (STRICT line-248 class), and R25's emptiness test reads the +0x10 dword (next-pointer nullness) which likewise has no slot (SL12 line-502 class). Re-homing either group requires changing those variants' shape = a model change, outside a re-home's additive-only mandate. See §STAY.
- All six RA-SL3 disclosed models: the five that attach to re-homed rows (models 1, 3, 4, 5, 6) are PRESERVED IDENTICALLY by the re-home (per-group statements in the table + §RA models). Model 2 (child-key sequence) is NOT carried over — it remains attached to the w27 basis of the 6 STAY rows only; it is neither preserved nor re-opened on int6, because the model cannot be formed there at all.

## Sources read (exact) + identity proofs
Records: S2-GEN-S001-SL3-STATUS.md (impl @ b90c0b1, 22/22, +743, 108/0 tests); S2-RA-GEN-S001-SL3-STATUS.md (PASS 22/22, six disclosed models judged NON-BLOCKING); precedents S2-REHOME-GIGM-ANALYSIS-STATUS.md, S2-REHOME-SL12-ANALYSIS-STATUS.md, S2-REHOME-STRICT-ANALYSIS-STATUS.md, S2-REHOME-GDE-GFG-ANALYSIS-STATUS.md; cap statuses S2-REHOME-GIGM-STATUS.md (w36 4c289f3, +656, 23 tests), S2-REHOME-STRICT-STATUS.md (w37 b8c1e9f, +540, 10 tests), S2-REHOME-SL12-STATUS.md (w38 eea9c8e, +1261, 20 tests).
Code (identity proven by git blob SHA-1, recomputed locally over LF-normalised bytes):
- int6 extra_data.rs @ b206d0e (int6 HEAD at fetch; `git log` shows b206d0e = INT-19R atop 23d1ba9 INT-18) — blob 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3, IDENTICAL to the 23d1ba9 blob (PC `git rev-parse b206d0e:...extra_data.rs` returned exactly this): INT-19R did not touch extra_data.rs. Local copy: scratch/int6-b206d0e-extra_data.rs (6,754 lines, 56 in-file tests).
- w27 extra_data.rs @ b90c0b1 — blob b33ce4d28a79cc1720adbbc77f8512204e22e127 == the RA-SL3-proven blob; SHA-256 of the fetched file f31fb5bb…62ee == the impl lane's recorded pre-build hash ✓. Local copy: scratch/w27-b90c0b1-extra_data.rs (4,972 lines). All six SL-3 helper bodies + wrappers re-read from this file.
- The three caps as full diffs against 23d1ba9 (scratch/cap-w36.diff, cap-w37.diff, cap-w38.diff; +656/+540/+1261 lines, all pure insertions per their statuses). **Post-INT-20 surface = blob 3bfde4f2 + these three caps' additions.** Per-cap surface facts relied on below are attributed inline: [base] = b206d0e blob; [w36] = GIGM cap; [w37] = STRICT cap; [w38] = SL12 cap.
Census computed programmatically over the base file (scratch/census.txt) + arm-by-arm greps over the three cap diffs.

### The post-INT-20 int6 surface this re-home stands on (all re-read)
- `get_by_type` / `get_by_type_mut` (:276) / `has_type` — GA-proven 0x40a4c0 contract (w27's `get_extra_data(_mut)` counterpart). [base]
- `add` (:239) — whole 0x40a320: prepend {0x0C,0x0D,0x0E,0x15,0x2B}, else push. **This dissolves w27's `at_head` parameters**: SL-3's only head case is R22 type 12 (0x0C ∈ prepend set); every other SL-3 create type is tail. [base]
- `remove_by_type` (:251) — 0x40a3f0 (w27 `remove_extra_data` counterpart). [base]
- `remove_found_entry` (private, :5062) — gated `get_by_type` → first-match `position()` → `drop(remove_entry(pos))`; RA-GFG-proven 0x40ecb0 composition. This is R8's/R22's/R54's remove element, present verbatim. [base]
- `payload_dword_at` — arms EXIST at 0xC for every SL-3 variant in scope (census: types 7, 8, 12, 20, 33, 34, 56, 61, 66, 82, 89, 97, 120, 121, 129). R53's read element needs no new arm. [base]
- `set_payload_dword_at` (:2212) — the store vehicle (see below); 10 arms [base] + 5 arms [w38: ExtraScript ×2, ExtraPackage ×2, ExtraPoison] — NONE for any SL-3 variant, so 12 new arms are spec'd (§Seams).
- `set_field_dword` private helper (get_by_type_mut + set_payload_dword_at) — EXISTS post-[w38]; the SL-3 helpers inline the same composition inside their branch structures (they need the store as one element among several, not as a standalone present-only setter).
- Constructors already on the surface [base, GBGC set — all RA-proven]: `new_for_type_7(payload)`, `new_for_type_129(payload)`, `new_for_type_8(payload)`, `new_for_type_89(payload)`, `new_for_type_33(payload)`, `new_for_type_34(payload)`, `new_for_type_12(payload)` — all `fn(u32) -> ExtraData`, EXACTLY the w27 R8/R22 `construct: fn(u32) -> BsExtraData` shape; `new_for_type_66()`, `new_for_type_61()`, `new_for_type_20()` — all no-arg returning payload [0], EXACTLY the w27 R52 `construct: fn()` shape and R54's `BsExtraData::new(20, vec![0])`. R23 types have NO `new_for_type_*` — construction delegates to the variants' own `::new(0)` (GDE-GFG type-55 / SL12 inline precedent): `ExtraDataValue78::new(0)`, `ExtraRoom::new(0)` (field `room: FormRef`, and `FormRef = u32` type alias :14), `ExtraDataValue61::new(0)`.
- Cap additions touching SL-3 types, exhaustive grep: [w36] test-only plants of ExtraCellMusicType (type 7) — no new seam; [w37] none; [w38] creates `ExtraDataValue3A` for type 58 (load-bearing for §STAY) + the `set_field_dword` helper above. No cap adds a `set_payload_dword_at` / `payload_dword_mut` arm for any SL-3 variant.

### §Store vehicle — why `set_payload_dword_at`, NOT `payload_dword_mut`
w27's SL-3 helpers store through `*entry.payload_dword_mut(PAYLOAD_OFFSET) = value` — on w27 every entry can lend that reference. On int6, `payload_dword_mut` (:2194) has exactly 6 arms [base], ALL lending genuine `u32` fields (ExtraTimedValue words[0], ExtraPair57.data, ExtraDataValue65/66/38/52.value). SL-3's type-7 field is `value: i32` (ExtraCellMusicType) and type-12's is `value: i32` (ExtraIntValue0C) — a signed field cannot be lent as `&mut u32`. int6's own convention for signed fields is `set_payload_dword_at` with the `value as i32` bit-reinterpretation (its doc comment :2206–2211 states this; arms ExtraDataValue3C/63 do exactly it), and its `payload_dword_at` reads are the exact inverse (`as u32`). The re-home therefore stores through NEW `set_payload_dword_at` arms at 0xC for all 12 store-needing variants (FormRef fields are `u32` by alias; u32 fields store directly; the two i32 fields store `value as i32`). Bit-exactness is the same in both directions. This is a vehicle substitution forced by int6's type system, NOT a trace change: the stored bits at +0xC are identical. (Types 56/82 already HAVE `payload_dword_mut` arms [base, GDE-GFG] — irrelevant: their rows are STAY for the sequence reason, not for want of a store vehicle.)

---

## Per-row classification table (22)
Class: A = RE-HOME additive on existing variant + existing ctor (new set arm / helper composition only). STAY = w27 basis b90c0b1 remains valid.
RA-model column: the RA-SL3 disclosed model(s) attached to the row and the re-home's effect on that judgement.

| line | VA | grp | type (dec/hex) | class | int6 basis / STAY reason | RA model |
|---|---|---|---|---|---|---|
| 553 | 0x00411170 | R8 | 7 / 0x07 | A | Variant ExtraCellMusicType { value: i32 } [base]; ctor `new_for_type_7(u32)` EXISTS; remove = `remove_found_entry` [base]; create via `add` (tail); store via NEW set arm (i32) | 6 (alloc-fail) — preserved |
| 556 | 0x00411340 | R8 | 129 / 0x81 | A | ExtraDataValue81 { value: u32 }; `new_for_type_129(u32)` EXISTS; rest as L553 | 6 — preserved |
| 557 | 0x00411420 | R8 | 8 / 0x08 | A | ExtraCellClimate { climate: FormRef }; `new_for_type_8(u32)` EXISTS; rest as L553 | 6 — preserved |
| 558 | 0x00411500 | R8 | 89 / 0x59 | A | ExtraCellImageSpace { image_space: FormRef }; `new_for_type_89(u32)` EXISTS; rest as L553 | 6 — preserved |
| 528 | 0x0040ff30 | R22 | 33 / 0x21 | A | ExtraOwnership { owner: FormRef }; `new_for_type_33(u32)` EXISTS; lookup-first helper (§Seams); tail via `add` | 6 — preserved |
| 529 | 0x0040fff0 | R22 | 34 / 0x22 | A | ExtraGlobal { global: FormRef }; `new_for_type_34(u32)` EXISTS; rest as L528 | 6 — preserved |
| 567 | 0x00411890 | R22 | 12 / 0x0C | A | ExtraIntValue0C { value: i32 }; `new_for_type_12(u32)` EXISTS; head-insert produced by `add` itself (0x0C ∈ prepend set) — NO at_head parameter; store via NEW set arm (i32) | 6 — preserved |
| 583 | 0x00412020 | R23 | 120 / 0x78 | A | ExtraDataValue78 { value: u32 }; construct = variant `::new(0)` inline; 0 → `remove_by_type`; found → NEW set arm store; absent → construct + store + `add` (assign-before-add) | 1 (refcount) — preserved identically (§RA models) |
| 585 | 0x00412110 | R23 | 121 / 0x79 | A | ExtraRoom { room: FormRef }; construct = `ExtraRoom::new(0)`; rest as L583 | 1 — preserved |
| 589 | 0x00412290 | R23 | 97 / 0x61 | A | ExtraDataValue61 { value: u32 }; construct = `::new(0)`; rest as L583 | 1 — preserved |
| 617 | 0x00413c60 | R24 | 56 / 0x38 | **STAY** | Child-key sequence: 2nd+ key has no slot in ExtraDataValue38 { value: u32 } — §STAY | 2 — stays on w27 (not formed on int6) |
| 618 | 0x00413d10 | R24 | 58 / 0x3A | **STAY** | Same; variant ExtraDataValue3A { value: u32 } created by [w38] cap is single-dword — §STAY | 2 — stays on w27 |
| 619 | 0x00413dc0 | R24 | 82 / 0x52 | **STAY** | Same; ExtraDataValue52 { value: u32 } — §STAY | 2 — stays on w27 |
| 646 | 0x00417100 | R25 | 56 / 0x38 | **STAY** | Extract-remove over the sequence + emptiness test reads +0x10 dword (next nullness) — no slot — §STAY | 2 — stays on w27 |
| 647 | 0x00417150 | R25 | 58 / 0x3A | **STAY** | Same as L646 | 2 — stays on w27 |
| 648 | 0x004171a0 | R25 | 82 / 0x52 | **STAY** | Same as L646 | 2 — stays on w27 |
| 470 | 0x0040ddf0 | R52 | 66 / 0x42 | A | ExtraSavedAnimation { data: u32 }; ctor `new_for_type_66()` EXISTS (payload [0]); 0 → `remove_by_type`; found → NEW set arm store; absent → `add(ctor)` THEN store (canon's add→store order) | 3 (notify+free) — preserved identically |
| 474 | 0x0040df30 | R52 | 61 / 0x3D | A | ExtraSavedHavokData { data: u32 }; `new_for_type_61()` EXISTS; rest as L470 | 3 — preserved |
| 472 | 0x0040ded0 | R53 | 66 / 0x42 | A | Read via EXISTING `payload_dword_at(0xC)` arm; zero via NEW set arm; `remove_by_type`; return true; absent → false — order exact | 4 (vcall helper) — preserved identically |
| 476 | 0x0040e010 | R53 | 61 / 0x3D | A | Same as L472 | 4 — preserved |
| 568 | 0x00411950 | R54 | 20 / 0x14 | A | ExtraRagDollData { data: u32 }; ctor `new_for_type_20()` EXISTS (payload [0] ≡ modelled sub-object pointer 0); found+nonzero → NO entry change (assign writes only into the pointee); found+0 → `remove_found_entry`; absent+nonzero → `add(new_for_type_20())`; absent+0 → nothing. NO set arm needed for type 20. Wrapper `_value_` (assign 0x48f770) | 5 (pointee pointer 0) — preserved identically |
| 569 | 0x00411a50 | R54 | 20 / 0x14 | A | Same; wrapper `_object_` (assign 0x48ec60) — two wrappers kept for the two distinct assign callees, as on w27 | 5 — preserved |

Count check: RE-HOME = 4+3+3+2+2+2 = 16; STAY = 6; total 22 ✓.

## §STAY — the child-key sequence (R24 ×3, R25 ×3; lines 617, 618, 619, 646, 647, 648)
Canon (RA-SL3 re-derived): the entry payload heads a linked list — key at payload+0, next pointer at payload+4 (+0x10 entry-relative); append 0x49fac0 PREPENDS by value-shuffle, allocating an 8-byte node per extra key; extract 0x421610 removes the first matching key, shuffling/unlinking nodes; R25's emptiness test is `dword1 == 0` FIRST (next-pointer nullness), then `dword0 == 0`. Multi-key states are canon-reachable through R24 itself (append two distinct keys). On w27 the sequence lives in the entry's generic `Vec<u32>` payload — disclosed model 2, judged NON-BLOCKING there because the vehicle can hold every reachable state.
On int6 the vehicle cannot: types 56/82's variants are pre-existing single-dword structs [base] standing behind flipped GDE-GFG rows (their `payload_dword_mut` arms are flipped surface), and type 58's variant is the single-dword `ExtraDataValue3A` the [w38] cap itself just created. There is no second dword, no node storage, and no sequence anywhere in the entry representation. Concretely:
- R24's append of a key to a list already holding one key is a caller-supplied argument store with no slot — the STRICT line-248 exclusion class (NOT the A* class: the value is not a constant zero).
- R25's emptiness test's FIRST element reads the +0x10 dword, which has no storage — the SL12 line-502 exclusion class; and its extract operates on sequence positions that do not exist in the model.
- A 1-key-only approximation would silently diverge on canon-reachable 2-key states (R24 builds them; R25's head-shuffle after extracting from a 2-key list leaves a non-zero head key in canon and nothing representable on int6). Partial-row re-homing is not a precedent-sanctioned disposition (the SL12 502/503 split was by ROW, never within a row).
Unblock path (coordinator decision, Q-ADJ-1): give the three types sequence storage — e.g. change ExtraDataValue38 / ExtraDataValue3A / ExtraDataValue52 to a key-sequence representation — a model change touching flipped GDE-GFG surface (types 56/82) and the just-landed [w38] variant (type 58), plus their is_not_equal / save-load surfaces. That is a separate audited change, not this re-home. All 6 rows keep their flips on the w27 basis b90c0b1; no `add_child_key*` / `remove_child_key*` wrapper is created on int6.

## §RA models — preservation statements (for the re-home RA)
1. **Model 1 (R23 container-assign refcount release/incref not modelled) — PRESERVED IDENTICALLY.** The re-home performs the same single payload-visible element (the +0xC store) through the new set arm / construct-store-add sequence; the pointee refcount operations remain outside the model exactly as on w27. No element of the R23 traces reads the refcount (RA-SL3). The judgement does NOT re-open.
2. **Model 2 (R24/R25 child list as payload key-sequence) — NOT CARRIED OVER.** The rows are STAY (§STAY); the model and its NON-BLOCKING judgement remain attached to the w27 basis only. Nothing on int6 claims the sequence model, so there is nothing for the re-home RA to re-judge — and the re-home RA must confirm no int6 surface claims these 6 rows.
3. **Model 3 (R52 global-manager notification + old-pointer free not modelled) — PRESERVED IDENTICALLY.** 0x6cd570 never reads the entry or either value; 0x41e300 is a bare heap free of the old pointee (RA-SL3). The re-home's entry-visible trace (remove-by-type on 0 / store on found / add-then-store on absent) is element-identical. Does NOT re-open.
4. **Model 4 (R53 detached-value vcall helper on the caller's object not modelled) — PRESERVED IDENTICALLY.** The re-home performs the full list-side trace in canon order (read via the existing `payload_dword_at` arm → zero via the new set arm → `remove_by_type` → true; absent → false), output taken as the same opaque u32 token. The helper writes nothing to the list or entry (RA-SL3). Does NOT re-open.
5. **Model 5 (R54 created sub-object pointer modelled 0) — PRESERVED IDENTICALLY.** The created entry comes from int6's own `new_for_type_20()` whose payload is 0 — the same modelled 0 as w27's `vec![0]`, now carried by an RA-proven GBGC ctor. Within both R54 traces the stored pointer is never read back as a value (RA-SL3). Does NOT re-open.
6. **Model 6 (alloc-failure tails) — CLASS PRESERVED.** Same crash / no-defined-result paths, same owner 2026-12-05 UB ruling; the port allocator remains infallible on both models. Does NOT re-open.
No re-homed row CHANGES any disclosed model; none of the six judgements needs fresh RA re-derivation beyond the standard element audit of the new arms/helpers (§RA scope). The one genuinely new surface the RA must pin is the 12 set arms' field identity (§Seams S-pin).

---

## §Seams — complete specification for the implementation lane
Base: post-INT-20 int6 HEAD (b206d0e + w36 4c289f3 + w37 b8c1e9f + w38 eea9c8e as merged by INT-20; the impl lane measures the actual HEAD/blob at dispatch — §Slice plan). ONE file changes: crates/fo3_gamebryo_core/src/extra_data.rs. All additions additive; NO existing body, arm, struct, or test is modified.

### New arms in `set_payload_dword_at` (12, all at byte_offset 0xC, contract as existing: store + return true)
| variant (type) | arm body |
|---|---|
| ExtraCellMusicType (7) | `v.value = value as i32` |
| ExtraDataValue81 (129) | `v.value = value` |
| ExtraCellClimate (8) | `v.climate = value` |
| ExtraCellImageSpace (89) | `v.image_space = value` |
| ExtraOwnership (33) | `v.owner = value` |
| ExtraGlobal (34) | `v.global = value` |
| ExtraIntValue0C (12) | `v.value = value as i32` |
| ExtraDataValue78 (120) | `v.value = value` |
| ExtraRoom (121) | `v.room = value` |
| ExtraDataValue61 (97) | `v.value = value` |
| ExtraSavedAnimation (66) | `v.data = value` |
| ExtraSavedHavokData (61) | `v.data = value` |
NO arm for: type 20 (R54 never stores into the entry), types 56/58/82 (§STAY — an arm would invite a sequence claim the model cannot back), any other variant.
**S-pin (mandatory RA check):** each arm's field must be the variant's +0xC dword — for every one of the 12, the EXISTING `payload_dword_at` 0xC arm [base] already reads that same field (census-verified by this lane), so the pin is: set arm field ≡ read arm field, per variant. The two i32 arms must bit-round-trip (plant 0x89AB_CDEF, read back identical bits via `payload_dword_at`).

### New private helpers on `ExtraDataList` (w27 names/signatures kept; `BsExtraData` → `ExtraData`, w27 `get_extra_data(_mut)` → `get_by_type(_mut)`, w27 `remove_extra_data` → `remove_by_type`, w27 `add_entry_at_tail`/`add_entry` → `add` with NO at_head parameter)
```rust
fn set_or_remove_value_value_first(&mut self, data_type: u8, value: u32, construct: fn(u32) -> ExtraData) {
    if value == 0 { self.remove_found_entry(data_type); return; }
    if let Some(entry) = self.get_by_type_mut(data_type) { entry.set_payload_dword_at(0xC, value); return; }
    self.add(construct(value));
}
fn set_or_remove_value_lookup_first(&mut self, data_type: u8, value: u32, construct: fn(u32) -> ExtraData) {
    if self.get_by_type(data_type).is_some() {
        if value == 0 { self.remove_found_entry(data_type); }
        else if let Some(entry) = self.get_by_type_mut(data_type) { entry.set_payload_dword_at(0xC, value); }
        return;
    }
    if value == 0 { return; }
    self.add(construct(value));   // type 12 prepends inside add; 33/34 tail
}
fn set_or_remove_container_pointer(&mut self, data_type: u8, value: u32, construct: fn() -> ExtraData) {
    if value == 0 { self.remove_by_type(data_type); return; }
    if let Some(entry) = self.get_by_type_mut(data_type) { entry.set_payload_dword_at(0xC, value); return; }
    let mut entry = construct();
    entry.set_payload_dword_at(0xC, value);
    self.add(entry);               // assign-before-add, canon order
}
fn set_or_remove_saved_pointer(&mut self, data_type: u8, value: u32, construct: fn() -> ExtraData) {
    if value == 0 { self.remove_by_type(data_type); return; }
    if self.get_by_type(data_type).is_some() {
        if let Some(entry) = self.get_by_type_mut(data_type) { entry.set_payload_dword_at(0xC, value); }
        return;
    }
    self.add(construct());
    if let Some(entry) = self.get_by_type_mut(data_type) { entry.set_payload_dword_at(0xC, value); }  // add→store, canon order
}
fn take_saved_pointer(&mut self, data_type: u8, output: u32) -> bool {
    let detached = match self.get_by_type(data_type) {
        Some(entry) => entry.payload_dword_at(0xC).unwrap_or(0),
        None => return false,
    };
    let _ = (detached, output);    // outside-model helper consumes both (model 4)
    if let Some(entry) = self.get_by_type_mut(data_type) { entry.set_payload_dword_at(0xC, 0); }
    self.remove_by_type(data_type);
    true
}
fn set_or_remove_paired_pointer(&mut self, data_type: u8, value: u32) {
    if self.get_by_type(data_type).is_some() {
        if value == 0 { self.remove_found_entry(data_type); }
        return;                    // found+nonzero: assign writes only into the pointee — entry untouched
    }
    if value == 0 { return; }
    self.add(ExtraData::new_for_type_20());
}
```
The R8/R22 helper SPLIT is load-bearing (RA-SL3: genuinely distinct evaluation orders — value-test-first with lookup-gated remove vs lookup-result-test-first); do NOT merge them, exactly as on w27.

### Wrappers (16, w27 names verbatim)
- R8: `set_or_remove_value_for_type_7` (construct `ExtraData::new_for_type_7`), `_for_type_129` (`new_for_type_129`), `_for_type_8` (`new_for_type_8`), `_for_type_89` (`new_for_type_89`) — all via value_first.
- R22: `set_or_remove_value_for_type_33` (`new_for_type_33`), `_for_type_34` (`new_for_type_34`), `_for_type_12` (`new_for_type_12`) — all via lookup_first.
- R23: `set_or_remove_container_pointer_for_type_120` (construct `|| ExtraData::ExtraDataValue78(ExtraDataValue78::new(0))` — as a fn item: a small private `construct_type_120()` or pass the variant construction via a closure-free fn; impl lane picks the file's idiom), `_for_type_121` (`ExtraRoom::new(0)`), `_for_type_97` (`ExtraDataValue61::new(0)`).
- R52: `set_or_remove_saved_pointer_for_type_66` (`ExtraData::new_for_type_66`), `_for_type_61` (`new_for_type_61`).
- R53: `take_saved_pointer_for_type_66`, `take_saved_pointer_for_type_61` (both `-> bool`, param `output: u32`).
- R54: `set_or_remove_paired_value_for_type_20`, `set_or_remove_paired_object_for_type_20`.
Do NOT create: any `add_child_key*` / `remove_child_key*` wrapper or helper, any `new_for_type_*` (all needed ctors exist), any `payload_dword_mut` arm, a set arm for type 20 or types 56/58/82. Do NOT modify `get_by_type`, `get_by_type_mut`, `remove_by_type`, `remove_found_entry`, `remove_entry`, `add`, or any existing body/arm/test.

### Test plan (new module `sl3_rehome_tests`, in-file child module; flag-surgery via direct `entries`/`presence` access per GA/GBGC sanction; all other planting through `add`)
Ported from w27 @ b90c0b1's SL-3 tests, adapted to typed construction (expected values unchanged):
1. `set_or_remove_tables_cover_every_row` — REDUCED to the re-homed tables: R8 {7,129,8,89}, R22 {33,34,12} (the w27 original covered only these two tables already).
2. `set_or_remove_creates_stores_and_removes` — ported: create-at-tail vs type-12 create-at-HEAD (now produced by `add` itself — the test pins that int6's add gives canon's position with no at_head parameter), payload contents via `payload_dword_at(0xC)`, in-place store, remove-on-0, absent+0 no-op, table/wrapper type cross-check.
3. `set_or_remove_zero_keeps_entry_hidden_behind_flag_gate` — ported verbatim in substance (THE discriminator: entry planted without its presence flag; R8/R22 setter(0) must NOT remove it — a remove-by-type implementation fails).
4. `container_pointer_set_or_remove` — ported (R23: create shape [value], store, remove-by-type on 0 incl. the flag-less contrast, absent+0).
5. `saved_pointer_set_remove_and_take` — ported (R52/R53: set/store/take-true/entry-gone/take-absent-false + the by-type flag-gate contrast against test 3's lookup-gated behaviour).
6. `paired_pointer_set_or_remove` — ported (R54: absent+0 no-op, create with payload [0], found+nonzero leaves a planted payload 0x5EED_0001 untouched, found+0 removes — for BOTH wrappers).
New pins the re-home itself needs:
7. `set_arms_store_bit_exact_for_every_rehomed_type` (NEW) — all 12 new set arms: plant each variant (typed construction), store 0x89AB_CDEF through the type's wrapper/helper path, read back `payload_dword_at(0xC) == Some(0x89AB_CDEF)` (pins the i32 arms' bit round-trip and every arm's field identity — the S-pin as a test).
8. `child_key_rows_are_not_claimed` (NEW pin, STRICT test-9 pattern) — the wrapper tables in tests 1–6 contain none of types 56/58/82; and for planted entries of types 56 (`ExtraDataValue38`), 58 (`ExtraDataValue3A`), 82 (`ExtraDataValue52`): `payload_dword_at(0x10) == None` and `set_payload_dword_at(0x10, …) == false`, documenting the missing second-dword slot that keeps R24/R25 on w27.
NOT ported: w27's `child_key_add_walks_and_prepends` and `child_key_remove_extracts_and_drops_empty_entry` (their rows are STAY; the w27 originals also carry the RA-flagged canon-unreachable planted-state segment — nothing is lost by leaving them on w27).
Expected totals: fo3_gamebryo_core scoped run = post-INT-20 baseline (impl lane records the crate total at the merged HEAD before editing; arithmetic expectation 84 @ 23d1ba9 + 23 [w36] + 10 [w37] + 20 [w38] = 137, subject to INT-20's actual merge) + 8 new tests, 0 failed.

### Fresh RA scope (required before flips re-point)
Re-derive the 22 rows' traces from the exe (RA-SL3's table is expected values, not inherited proof); element-audit: the 12 new set arms against the existing read arms (the S-pin, incl. i32 bit round-trip); the R8/R22 order distinction preserved structurally (value-first vs lookup-first helpers, NOT merged); type 12's head position produced by `add`; R23's assign-before-add and R52's add-then-store orders; R53's read→zero→remove→true order; R54's found+nonzero entry-untouched element; the §STAY exclusion (no child-key wrapper/helper/set-arm exists on int6; types 56/58/82 carry no sequence claim); and confirmation that models 1/3/4/5/6 stand unchanged (§RA models) — no re-derivation of the models themselves is required, only that the re-home's elements match the w27 elements they were judged on.

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 16 rows listed in S2-REHOME-SL3-ANALYSIS-STATUS.md (ledger-S001 lines 470, 472, 474, 476, 528, 529, 553, 556, 557, 558, 567, 568, 569, 583, 585, 589) now stand on commit <REHOME-SL3 commit> (branch <impl branch>, based on int6 post-INT-20 HEAD <measured at dispatch>), with evidence chain S2-REHOME-SL3-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent re-audit) + <CK status> + <batch status> (PC snapshot build/test PASS), superseding commit b90c0b173f8b5e0e8417b8589761aa87ab568b6e on port/s2-w27 as the evidence basis for those rows. Ledger-S001 lines 617, 618, 619, 646, 647, 648 (R24/R25 child-key rows, types 56/58/82) are NOT re-pointed — their flips remain on the w27 basis (b90c0b1), child-key-sequence storage exclusion, justified in this analysis (§STAY). No ledger edits were made by the analysis lane."
(Count check: re-homed lines = 470, 472, 474, 476, 528, 529, 553, 556, 557, 558, 567, 568, 569, 583, 585, 589 = 16 ✓; STAY = 617, 618, 619, 646, 647, 648 = 6 ✓.)

---

## Seams (all NON-BLOCKING for the 16 re-homed rows unless stated)
- **S1 Store-vehicle substitution (carried, §Store vehicle).** w27 lends `&mut u32` through its generic payload; int6 stores through `set_payload_dword_at` because types 7/12 hold `i32` fields. Stored bits identical; the substitution is forced by int6's typed fields and follows int6's own signed-field convention. RA pins it via test 7 / the S-pin. NON-BLOCKING.
- **S2 Name traps — key everything by TYPE BYTE.** int6's names for types 37/48 are swapped vs canon RTTI (standing trap; not in this slice, noted because the census keys on bytes throughout). Within this slice: type 97's variant is `ExtraDataValue61` (hex 0x61 = 97 dec — the DECIMAL type in the name position is a coincidence of naming, the variant's type_id is 0x61); type 120's is `ExtraDataValue78` (0x78 = 120); type 129's is `ExtraDataValue81`. The impl lane must not "correct" any of these by name. NON-BLOCKING; RA re-verifies arms by type byte.
- **S3 R23 construction has no `new_for_type_*`.** Inline variant construction (`::new(0)`) per the GDE-GFG type-55 / SL12 precedent; do NOT add `new_for_type_120/121/97` (no other row needs them; GBGC's do-not-add-surface-no-row-needs rule). NON-BLOCKING.
- **S4 `add` absorbs link position (carried).** R8/R23/R52/R54 creates are tail types; R22's type 12 is a prepend type — all produced by the single `add`. The w27 helpers' `at_head` parameter has no int6 counterpart and must not be recreated. NON-BLOCKING.
- **S5 Presence width 18 vs 21 (latent debt, carried).** Widest type in slice: 129 (flag byte 16 — inside the stored 18). All flag access goes through `has_type`/`mark_type` under canon's <0x12 guard. NON-BLOCKING; debt stays recorded against future save/load rows only.
- **S6 Destroy = drop (carried).** R8/R22/R54's found-entry destroys and R23/R52/R53's by-type destroys are Rust drops of typed variants — the GB seam (a) position. NON-BLOCKING.
- **S7 Cache/epoch/lock (carried).** All helpers read through the scan or invalidate; int6's cache is never populated (GA proof). NON-BLOCKING.
- **S8 SEH (carried from RA-SL3).** 17 framed rows' frames guard no destructor-bearing local (unwind substrate → modernization layer); R25/R53 are frameless — R53 re-homes here with plain control flow, identical on both models. (R25 is STAY for §STAY's reason, not for SEH.) NON-BLOCKING.

## Questions for coordinator adjudication (named as such)
- **Q-ADJ-1 (child-key sequence storage — the 6 STAY rows).** Accept the 6 STAY rows (617/618/619/646/647/648), or order a sequence-storage model change for types 56/58/82 (ExtraDataValue38 / ExtraDataValue3A / ExtraDataValue52 → a key-sequence representation) as a separate audited change — noting it touches flipped GDE-GFG surface (56/82) and the [w38] cap's brand-new variant (58), plus those variants' is_not_equal and save/load surfaces — after which all 6 re-home with the w27 helpers ported nearly verbatim (their `payload_dword_mut` arms for 56/82 already exist). Analysis recommendation: accept STAY for this batch; if the sequence change is wanted, schedule it with the child-list class's own audit (other chunks' rows read these lists too — the sequence representation is a class-level decision, not an SL-3-local one).
- **Q-ADJ-2 (R23 construct idiom — minor, impl-lane-visible).** The three R23 constructions are spec'd as inline variant `::new(0)` (S3). If the coordinator prefers named private construct fns for symmetry with R52's `construct: fn()` shape, that is a naming-only change inside the same disposition — no analysis impact either way. Analysis recommendation: inline, per precedent.

## Slice plan (for the re-home implementation lane — no further design decisions needed, modulo Q-ADJ-2's naming taste)
- **Worktree base:** post-INT-20 int6 HEAD — to be MEASURED at dispatch (expected: b206d0e with w36 4c289f3 + w37 b8c1e9f + w38 eea9c8e merged; verify the merged extra_data.rs contains all three caps' test modules — `gi_gj_gk1_gl_gm_rehome_tests`, `strict_ctor_rehome_tests`, `sl12_rehome_tests` — and re-run this analysis's census if the merged blob differs from base+caps in any SL-3-relevant arm). New worktree as a LOCAL clone of A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator assigns), git identity set immediately.
- **Changes:** ONE file, crates/fo3_gamebryo_core/src/extra_data.rs: 12 new `set_payload_dword_at` arms + 6 private helpers + 16 wrappers (§Seams) + the `sl3_rehome_tests` module (8 tests). Pure insertions; no existing body/arm/struct/test modified.
- **Expected test-count delta:** +8 (crate total = post-INT-20 baseline, expected 137, measured at dispatch → expected 145; 0 failed).
- **New-test naming prefix:** module `sl3_rehome_tests`; test fns keep the w27 SL-3 names where ported (`set_or_remove_*`, `container_pointer_*`, `saved_pointer_*`, `paired_pointer_*`) + the two new pins (`set_arms_store_bit_exact_for_every_rehomed_type`, `child_key_rows_are_not_claimed`).
- **Build/test:** scoped PC only — `cargo check -p fo3_gamebryo_core` + `cargo test -p fo3_gamebryo_core` (private CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless). Record the baseline crate total at the merged HEAD before editing.
- **Commit:** local only, no push, no ledger edits, no flips. Then: fresh RA (scope in §Seams) → CK → batch lane re-points per the statement above (16 rows; 6 rows stay on b90c0b1).

## Stage log
- [x] Stage 0: early status written; inputs read (SL-3 impl + RA records; GIGM/SL12/STRICT/GDE-GFG precedents; w36/w37/w38 cap statuses).
- [x] Stage 1: int6 @ b206d0e + w27 @ b90c0b1 fetched via PC git show + scp (inline quoted options, proxy route); blob SHA-1 identity proven for both (int6 blob == 23d1ba9 blob — INT-19R did not touch extra_data.rs; w27 blob == RA-SL3-proven blob, SHA-256 == impl lane's recorded hash). Three cap diffs fetched; post-INT-20 surface = base blob + caps, attributed per fact.
- [x] Stage 2: variant/arm/ctor census over the base file + cap diffs; all six w27 SL-3 helper bodies re-read; store-vehicle question resolved (set_payload_dword_at, §Store vehicle); per-row classification complete: 16 RE-HOME (all class A) / 6 STAY (§STAY).
- [x] Stage 3: RA-model preservation stated per row (models 1/3/4/5/6 preserved identically; model 2 stays on w27 with its rows); seam specs (12 arms, 6 helpers, 16 wrappers), test plan (8), RA scope, re-point statement, 8 seams, 2 adjudication questions, slice plan — deliverable complete.
