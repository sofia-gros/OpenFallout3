# S2-BESPOKE-6-PREP — get-or-create seam family (ledger-S001) — implementation-ready prep record

Lane: S2-BESPOKE-6-PREP (read-only preparation, VM-side, NO code changes)
Date: 2026-12-05
Sources read first: S2-RA-GEN-S001-BESPOKE-5-STATUS.md (incl. its 0x40a320 assessment),
S2-GEN-S001-BESPOKE-5-STATUS.md, S2-GEN-S001-BESPOKE-5-FIX-STATUS.md, S2-RA-GEN-S001-BESPOKE-5-FIX-STATUS.md.
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane.
Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv, CURRENT state recounted this lane:
843 rows = 488 合格 / 276 関数がない未実装 / 79 現代化層 / 0 中身が違う.
Scratch (all scripts + raw outputs): ~/workspace/openfallout3/step2-scratch-bespoke6-prep/
(census.py, bincensus.py, extract.py, extract2.py, ctors.py, table.py, family_table.tsv, ctors_out.txt, extra_data_int6.rs)
int6 model read from PC read-only: A:\Project\openfo3-int6 HEAD e4ba0ba, crates/fo3_gamebryo_core/src/extra_data.rs (11,557 lines).

---

## 1. Row census — the family is 84 seam-touching unflipped rows, NOT ~36

Method: (a) trace-literal grep for `40a320` in ledger-S001.tsv, then (b) a full binary census
(capstone disassembly of all 843 S001 bodies, truncated at each function's ret+int3 padding;
direct call targets counted). The binary census arbitrates: several family rows name the seam
only through decompiler aliases (`Add(...)`, `GetByType(...)`, `HasType(...)`) and never mention
`40a320` in their trace, so trace-grep alone undercounts (70 hits) and also overcounts nothing.

### 1.1 Reconciliation against the ~36 estimate

BESPOKE-5's exclusion list (36 items) was a by-product of scanning small candidate rows
(insns 5–107) for its own slice selection — it was never a census. Of its 36 items:
- 33 are class-A rows in the table below, 2 are class-T (0x414490 / 0x414520),
- 1 item ("0x403100-family", together with the separately listed 0x403080) is the
  GameSettingCollection **global-singleton** get-or-create (ledger L80 0x403080 + L81 0x403100):
  binary-verified alloc call but **no 0x40a320 call** — a different seam, NOT this family.
- L312 0x40b160, the family's proof case, is absent from that list because BESPOKE-5 included
  it (truncated) and BESPOKE-5-FIX completed it; it is 合格 in the current ledger.

The full current census is larger because rows beyond BESPOKE-5's small-row scan, rows hidden
behind alias-named traces (e.g. 0x40ab20-adjacent 0x40da90, 0x40e480, 0x410cc0, 0x4130d0,
0x4131a0, 0x416fa0), and the transitive/bulk classes were never enumerated. Exact counts:

| class | meaning | rows |
|---|---|---|
| H | the helper itself, 0x40a320 (ledger row, still 未実装) | 1 |
| A | single-type gated get-or-create, direct alloc+ctor+add in the row body | 71 |
| B | unconditional create-and-add (no absence gate) | 4 |
| T | get-or-create delegated to an already-flipped wrapper row (no direct add call) | 4 |
| C | bulk consumers / dispatchers that call add across many types | 4 |
| **total seam-touching unflipped** | | **84** |

For scale: 52 further family rows are already 合格 (binary direct add callers), incl. the
wrappers 0x411d10 / 0x411e00 / 0x411e70 that class T delegates to, and L312 0x40b160.

### 1.2 Class A — single-type get-or-create (71 rows; all verdict 関数がない未実装)

Type = lookup argument to 0x40a4c0 (binary push; decimal in the trace means decimal).
Alloc = size pushed to allocator 0x86b930 (0x0C header + payload). Ctor = first non-seam call
after the alloc; "inlined" = ctor stores are in the row body itself. RTTI = class name decoded
this lane from the ctor's vtable → RTTI CompleteObjectLocator → TypeDescriptor (see §3).
Post = extra call the row makes on the entry on both paths (not a ctor).

| line | VA | type | alloc | ctor (RTTI class) | notes |
|---|---|---|---|---|---|
| 278 | 0x40aa30 | 0x68 | 0x1C | inlined (sub-init 0x41e8a0 both paths) | ExtraTimedValue; present path also calls 0x41e8a0 |
| 308 | 0x40af40 | 0x0F | 0x24 | 0x41ec50 ExtraStartingPosition | returns entry |
| 309 | 0x40afc0 | 0x2A | 0x10 | 0x41ce40 ExtraLock | present path frees old data ptr first |
| 311 | 0x40b0c0 | 0x15 | 0x10 | 0x41d0a0 ExtraContainerChanges | RA-BESPOKE-5 spot-check row; arg==0 early-out |
| 314 | 0x40b290 | 0x27 | 0x10 | 0x41d480 ExtraTimeLeft | float arg |
| 319 | 0x40b530 | 0x1F | 0x0C | 0x41d670 ExtraGhost | HasType gate (no lookup call); payload-less |
| 320 | 0x40b5e0 | 0x17+0x16 | 0x0C×2 | 0x41d6b0 ExtraWornLeft / 0x41d690 ExtraWorn | dual-type, HasType gates; payload-less |
| 321 | 0x40b6f0 | 0x3E | 0x0C | 0x41d6d0 ExtraCannotWear | payload-less in canon — see §4 flag |
| 322 | 0x40b7a0 | 0x18 | 0x20 | 0x41d870 ExtraPackageStartLocation | ret 0x10 (4 ctor args) |
| 349 | 0x40bb70 | 0x56 | 0x10 | inlined | float value |
| 359 | 0x40bca0 | 0x1C | 0x10 | 0x41d990 ExtraReferencePointer | extra global gates before lookup |
| 370 | 0x40beb0 | 0x1A | 0x10 | 0x41da20 ExtraTresPassPackage | present path DecRefs old package |
| 376 | 0x40c1c0 | 0x2F | 0x14 | 0x41dad0 ExtraLeveledItem | flag byte store after, both paths |
| 381 | 0x40c300 | 0x1B | 0x10 | 0x41f120 ExtraRunOncePacks | post 0x4201f0(a,b) both paths |
| 382 | 0x40c390 | 0x13 | 0x18 | 0x41dcb0 ExtraDistantData | payload = position [f32;3] |
| 392 | 0x40c5f0 | 0x39 | 0x10 | 0x41e2a0 ExtraItemDropper | value-gated; else remove |
| 404 | 0x40ca20 | 0x6C | 0x10 | inlined | |
| 409 | 0x40cb30 | 0x53 | 0x18 | 0x41f1c0 ExtraActivateRef | §4 flag: flag byte at +0x14 |
| 414 | 0x40cc60 | 0x57 | 0x14 | 0x41f380 ExtraDecalRefs | post 0x4209c0(a,b,c) both paths |
| 428 | 0x40cef0 | 0x70 | 0x10 | inlined | |
| 430 | 0x40cf70 | 0x7C | 0x1C | 0x4219b0 ExtraGuardedRefData | §4 flag: NO int6 variant; post 0x4223a0 |
| 435 | 0x40d150 | 0x1E | 0x10 | 0x41dea0 ExtraLevCreaModifier | value==4 → remove instead |
| 441 | 0x40d310 | 0x2E | 0x14 | 0x41cf10 ExtraLeveledCreature | pair payload |
| 445 | 0x40d4c0 | 0x05 | 0x10 | 0x4094b0 ExtraSeenData | ctor has internal sub-allocation — §3 |
| 447 | 0x40d5d0 | 0x43 | 0x10 | 0x409530 ExtraNorthRotation | float; value==0.0 → remove |
| 457 | 0x40da90 | 0x62 | 0x10 | 0x41e240 ExtraMultiBoundData | present path frees old data ptr |
| 462 | 0x40dcc0 | 0x45 | 0x1C | 0x421fb0 ExtraFriendHits | §4 flag: unit variant; post 0x4225a0+0x422080 |
| 481 | 0x40e1b0 | 0x4A | 0x10 | 0x41d6f0 ExtraHotKey | byte payload (stored as u8 of int arg) |
| 484 | 0x40e290 | 0x4D | 0x10 | 0x41d710 ExtraInfoGeneralTopic | |
| 488 | 0x40e370 | 0x5B | 0x14 | inlined | pair (a,b) |
| 492 | 0x40e420 | 0x5A | 0x14 | inlined | §4 note: type-90 standing class — check |
| 493 | 0x40e480 | 0x5E | 0x10 | 0x41f8f0 ExtraFactionChanges | no-arg create |
| 499 | 0x40e5b0 | 0x69 | 0x10 | inlined | |
| 501 | 0x40e630 | 0x6E | 0x14 | inlined | ExtraAmmo (ammo,count) |
| 525 | 0x40fd00 | 0x10 | 0x10 | 0x41cb70 ExtraAnim | present path frees old data; returns entry |
| 526 | 0x40fda0 | 0x2B | 0x10 | 0x41cf30 ExtraTeleport | PREPEND type; returns entry |
| 527 | 0x40fe60 | 0x2C | 0x10 | 0x41cfb0 ExtraMapMarker | returns entry |
| 530 | 0x4100b0 | 0x23 | 0x10 | 0x41d210 ExtraRank | value==-1 → remove-entry instead |
| 531 | 0x410170 | 0x24 | 0x10 | 0x41d280 ExtraCount | count 0/1 → remove-entry instead |
| 532 | 0x410250 | 0x46 | 0x10 | 0x41e310 ExtraHeadingTarget | post: reference->0x4e6a90(true) |
| 533 | 0x410310 | 0x30 | 0x10 | 0x41d5f0 ExtraScale | float; value==1.0 → remove-entry |
| 540 | 0x410980 | 0x31 | 0x10 | 0x41d800 ExtraSeed | lookup arg is decimal 49 in trace = 0x31 ✓ binary push 0x31 |
| 541 | 0x410a50 | 0x49 | 0x10 | 0x41cc80 ExtraStartingWorldOrCell | form store after, both paths |
| 547 | 0x410cc0 | 0x7A | 0x10 | inlined | float; ==1.0 → remove instead |
| 548 | 0x410d30 | 0x02 | 0x10 | 0x409570 ExtraCell3D | §4 flag: NO int6 variant |
| 549 | 0x410e20 | 0x01 | 0x14 | 0x409690 ExtraHavok | §4 flag: NO int6 variant |
| 551 | 0x410f60 | 0x01 | 0x14 | 0x409690 ExtraHavok | §4 flag: NO int6 variant; post-create holder deref (UB if absent+null — owner ruling class) |
| 554 | 0x411250 | 0x50 | 0x10 | inlined | §4 flag: mode byte check — verify offset |
| 555 | 0x4112d0 | 0x50 | 0x10 | inlined | byte at +0xD only — fits DataValue50 |
| 559 | 0x4115e0 | 0x8C | 0x10 | 0x409390 ExtraCellImpactSwap | value==0 → remove-entry |
| 560 | 0x4116c0 | 0x0A | 0x1C | 0x4098a0 ExtraCellCanopyShadowMask | §4 flag: NO int6 variant; out-rect written from entry |
| 572 | 0x411bd0 | 0x89 | 0x10 | 0x41de20 ExtraAshPileRef | |
| 592 | 0x412490 | 0x48 | 0x10 | 0x41e340 ExtraRefractionProperty | enable ? create+store : remove-entry |
| 600 | 0x4131a0 | 0x60 | 0x10 | inlined (+0x5a22f0 SetActorCause both paths) | cause handle at +0xC |
| 602 | 0x413270 | 0x75 | 0x18 | 0x41ea90 ExtraSayToTopicInfo | §4 flag: post 0x41eae0 uses entry list — type-117 storage |
| 603 | 0x413330 | 0x7E | 0x20 | 0x4220d0 ExtraWaterZoneMap | §4 flag: 20-byte payload vs u32 variant; post 0x41faa0 |
| 606 | 0x4134a0 | 0x80 | 0x0C | 0x41eaf0 ExtraIgnoredBySandbox | payload-less; gate is the bool arg itself |
| 607 | 0x413560 | 0x88 | 0x10 | 0x41eb10 ExtraPatrolRefInUseData | |
| 613 | 0x413920 | 0x40 | 0x10 | 0x41cca0 ExtraLight, then type byte OVERWRITTEN to 0x40 | special case — §3 |
| 614 | 0x4139e0 | 0x19 | 0x1C | 0x41d9e0 ExtraPackage (ret 0x18, 6 args) | §4 flag: standing type-25 class — confirm field mapping |
| 615 | 0x413b40 | 0x35 | 0x10 | 0x420030 ExtraPlayerCrimeList | §4 flag: present path appends to entry list |
| 620 | 0x413e70 | 0x53 | 0x18 | 0x41f1c0 ExtraActivateRef | §4 flag: + sub-item alloc 8 + list append |
| 621 | 0x413f80 | 0x53 | 0x18 | 0x41f1c0 ExtraActivateRef | §4 flag: + sub-item alloc 8 + list append |
| 622 | 0x414060 | 0x54 | 0x18 | 0x41f1a0 ExtraActivateRefChildren | §4 flag: f32 variant vs list payload |
| 629 | 0x4145b0 | 0x1D | 0x10 | 0x41ed40 ExtraFollower | post: list append if not contained |
| 633 | 0x415b80 | 0x75 | 0x18 | 0x41eab0 ExtraSayToTopicInfo | stores value at +0xC only — fits DataValue75 shape (cf. L602) |
| 634 | 0x415c40 | 0x73 | 0x10 | 0x421330 ExtraSayTopicInfoOnceADay | present path appends to entry list (variant has Vec ✓) |
| 641 | 0x416df0 | 0x29 | 0x10 | 0x41cca0 ExtraLight | present path refcount-decrements old data |
| 644 | 0x416fa0 | 0x06 | 0x14 | 0x416ec0 ExtraEditorID | §4 flag: payload is a string sub-object (Set via 0x4019c0) |
| 651 | 0x4172c0 | 0x84 | 0x14 | inlined | §4 flag: entry list ops vs i32 variant |
| 652 | 0x417370 | 0x85 | 0x14 | inlined | entry list ops; variant ExtraLitWaterRefs has Vec ✓ |

### 1.3 Class B — unconditional create-and-add (4 rows)

| line | VA | type | alloc | ctor | why not gated |
|---|---|---|---|---|---|
| 282 | 0x40ab20 | 0x20 | 0x10 | 0x41d0c0 ExtraOriginalReference | **Binary-verified this lane**: present entry gets the value store, then alloc+ctor+add runs UNCONDITIONALLY (the lookup-test jump skips only the store). The ledger trace actually says this; it is a store-and-always-create row. Do NOT model as get-or-create. |
| 419 | 0x40cd80 | 0x6B | 0x10 | inlined (verified: type 0x6B, vtable 0xdb5994, payload = arg at +0xC) | no lookup at all; gated only on arg non-null |
| 593 | 0x412540 | 0x41 | 0x10 | 0x41dfc0 ExtraLastFinishedSequence | remove-by-type first, then create if arg non-null (replace semantics) |
| 597 | 0x4130d0 | 0x55 | 0x10 | 0x41e760 ExtraTalkingActor | remove-old first, then unconditional create. **Ctor is itself a DESYNC-class row** (BESPOKE-5 exclusion: 0x41e760 → 0x41e540 DESYNC + vtable) — separate blocker, §4 |

### 1.4 Class T — transitive get-or-create (4 rows; wrapper rows all 合格)

| line | VA | type | via (flipped) | storage note |
|---|---|---|---|---|
| 575 | 0x411d80 | 0x76 | 0x411d10 (L574 合格) | §4 flag: slots array behind +0xC handle — u32 variant cannot be indexed |
| 627 | 0x414490 | 0x7B | 0x411e70 (L577 合格) | ExtraRoomData { RoomData } — plausibly fits; verify in impl |
| 628 | 0x414520 | 0x7B | 0x411e70 (L577 合格) | same |
| 654 | 0x4174f0 | 0x77 (+0x78/0x79 lookups) | 0x411e00 (L576 合格) | §4 flag: array store through +0xC handle — u32 variant cannot be indexed |

### 1.5 Class C — bulk consumers (4 rows; NOT BESPOKE-6 slice material)

| line | VA | role | direct add calls |
|---|---|---|---|
| 659 | 0x417a10 | ExtraDataLoader (load a list from a buffer) | 36 |
| 664 | 0x41a610 | copy-one-entry dispatcher over ~40 types (calls most class-A rows + 7 direct create sites) | 7 |
| 668 | 0x41b480 | copy/move whole list | 1 |
| 669 | 0x41b640 | load list from TESFile (per-tag dispatcher) | 5 |

These consume the family; they belong to the load/copy programme after the family lands.

### 1.6 Class H — the helper row itself

L264 0x40a320 is still 関数がない未実装 in the ledger, yet int6 already implements its exact
semantics as `ExtraDataList::add` (prepend set {0x0C,0x0D,0x0E,0x15,0x2B}, presence bit,
cache invalidation — §2). It is a re-point/batch candidate for the coordinator, not impl work.

### 1.7 Not family (alloc users with no add call, for completeness)

0x402e60 (hash insert), 0x403080+0x403100 (singleton, §1.1), 0x403be0, 0x404c50, 0x405240,
0x407c30 (22 allocs, big ctor-like body), 0x409cc0, 0x414660 (save writer — lookups are for
serialization), 0x41d730 and 0x41dfc0 (ctors that allocate members; 0x41dfc0 is L593's ctor),
0x41e540 (DESYNC). None reaches 0x40a320.

---

## 2. Allocator success-path model (binary-traced this lane)

### 2.1 The canon create path, element by element (verified from the exe)

Representative body 0x40b0c0 disassembled in full this lane; the pattern is uniform across the
family (script-extracted call sequences for all 84 rows agree):

1. **Lookup**: `push <type>; call 0x40a4c0` on the list. 0x40a4c0 = presence bit first
   (byte at list+8+(type>>3), bit (type&7); index ≥ 0x12 → absent), then the TLS lookup cache,
   then a head-to-tail scan on byte +4. Some rows inline just the presence-bit test
   (HasType form: L319, L320, L321).
2. **Alloc** (absent branch only, when gated): `push <size>; mov ecx, 0x1090a78; call 0x86b930`.
   0x86b930 is the game allocator object's allocate method (thiscall, size on stack, ret 4):
   if byte [allocator+0] == 0 it tail-calls the CRT allocate thunk 0xc063f5(size); otherwise it
   serves the pool at [allocator+0x100] with the size rounded up to a multiple of 4, minimum 8.
   Size is per-row: 0x0C (payload-less) … 0x24; always 0x0C header (vtable, type/pad, next)
   + the class payload.
3. **Ctor**: `test eax,eax; je <null path>` — on non-null: `mov ecx, eax; push <args>; call <ctor>`.
   The ctor writes [obj]=vtable, byte [obj+4]=type, dword [obj+8]=0, then its payload stores
   (§3). On null the ctor is skipped.
4. **Add**: the result — **or null on alloc failure** — is pushed and 0x40a320 is called on the
   list. 0x40a320 (re-disassembled in full this lane; matches RA-BESPOKE-5 exactly):
   lock-enter 0x409a80 on the global lock object 0x106c980; `movzx eax, byte [entry+4]`
   (**a null entry dereferences here**); selector table at 0x40a3c8 (decoded from exe bytes
   this lane: selector 0 at indices {0,1,2,9,31}) → prepend for types {0x0C,0x0D,0x0E,0x15,0x2B}
   (entry.next = old head, head = entry), append-walk otherwise (types outside 0x0C..0x2B take
   append directly); then presence bit set (byte list+8+(type>>3), bit (type&7), only when
   (type>>3) < 0x12); lock-leave (decrement counter 0x106c984; on zero, release via import
   [0xd9b06c]); returns the entry in eax. **No dedup**: adding a second entry of a present
   type is possible and L282 does exactly that.
5. Row-specific post operations (payload stores, entry method calls, sub-list appends) then run
   on the created entry exactly as on a found one, in canon order.

**Allocator-failure path**: alloc returns null → null flows into 0x40a320 → dereference of
null+4. No defined canon result exists; per the owner's 2026-12-05 UB ruling this path is
**out of universe** (same judgement RA applied to L312). The contract below is success-path only.

### 2.2 The success-path contract the port must provide

The port does NOT model the game heap at all — and does not need to. What a get-or-create row
needs, and what the int6 model already provides:

1. **A per-type value constructor** reproducing the ctor's stores exactly: the variant fixes the
   type byte; payload fields take the ctor's argument values / defaults in the ctor's order.
   The vtable dword and the zeroed next field are not computation in the model (list linkage is
   the Vec's order). Alloc size is evidence, not a model input: payload extent = size − 0x0C
   must equal the variant's modelled payload extent (cross-check in §3).
2. **`ExtraDataList::add(entry)`** — exists in int6 (extra_data.rs, `pub fn add`): prepend for
   {0x0C,0x0D,0x0E,0x15,0x2B} via insert(0), push otherwise, then `mark_type(type, true)` and
   cache invalidation. Element-identical to 0x40a320's defined behaviour.
3. **`get_by_type` / `get_by_type_mut`** — exist in int6 with 0x40a4c0's exact contract
   (presence bit → never-populated cache → head-to-tail scan).
4. **No allocator object, no failure branch**: construction in Rust is infallible in this
   model, so the modelled path is exactly canon's alloc-success path. There is no
   "allocation failed" state to represent, and none may be invented (no Option-returning
   constructor, no panic path standing in for it).
5. **Post-create operations run on the created entry in canon order** — the wrapper shape is:
   `match list.get_by_type_mut(T) { Some(e) => <present ops>, None => { list.add(ctor(args)); <create-path ops on the new entry> } }`,
   with any both-paths post call (table "post" column) executed after the branch joins, as in canon.

### 2.3 Precedents (both RA-PASS)

- **w27 lineage (closest)**: BESPOKE-5-FIX L312 0x40b160 — present: store only; absent:
  `add_entry_at_tail(BsExtraData::new_for_type_37(value))` where the ctor model is
  `Self::new(37, vec![value.to_bits()])`; type 37 ∉ prepend set → tail add + presence flag.
  RA-BESPOKE-5-FIX: PASS, allocator-failure explicitly judged UB-class and excluded.
- **int6 form of the same row**: `ExtraDataList::set_health_percentage` (extra_data_int6.rs
  line 4449): present → mutate via `get_extra_health_percentage_mut`; absent →
  `self.add(ExtraData::ExtraHealthPercentage(ExtraHealthPercentage { health: value }))`.
  This is the exact seam shape BESPOKE-6 wrappers follow on the int6 lineage.

---

## 3. Per-row ctor verification plan (script-assisted, uniform)

Ctor identity + layout verification is mechanical for this family. The impl lane runs one
script (pattern: step2-scratch-bespoke6-prep/ctors.py, already proven on all 61 out-of-line
ctors this lane) per slice and hand-verifies only the exceptions:

1. **Extract**: from each row body, the first non-seam call after the 0x86b930 call is the ctor
   VA (seam set = {0x40a4c0, 0x40a320, 0x86b930, 0x40a3f0, 0x40ecb0, 0x49fac0, 0x86ba60}).
   No such call → ctor is inlined; the row body itself is the ctor evidence.
2. **Store pattern**: disassemble the ctor; assert the canonical skeleton —
   `[obj] = <vtable imm>`, `byte [obj+4] = <type>`, `[obj+8] = 0` — and enumerate every
   remaining store as (offset, source: arg k / constant / sub-object init call). The type byte
   MUST equal the row's lookup type (mismatch = stop; cf. L613 below).
3. **RTTI identity**: read dword [vtable−4] → CompleteObjectLocator → dword [COL+0x0C] →
   TypeDescriptor → name at [TD+8]. All 61 out-of-line ctors were decoded this lane; the class
   names are in the §1.2 table (e.g. 0x41d0a0 = ExtraContainerChanges, 0x4219b0 =
   ExtraGuardedRefData, 0x41d5f0 = ExtraScale — hand-verified: type byte 0x30, float arg at
   +0xC, vtable 0xdb58c8). The impl lane re-runs the decode and diffs against this table;
   any difference is a stop.
4. **Size cross-check**: alloc size − 0x0C must cover the highest payload store offset+width,
   and the variant's modelled payload must not exceed it (the L321 trap, §4).
5. **Arg-count check**: ctor `ret 4k` (thiscall, k stack args) must match the row's pushed
   args (e.g. 0x41d870 ret 0x10 = 4 args; 0x41d9e0 ret 0x18 = 6 args; 0x41e760 ret 8 = 2 args).

**Exceptions requiring hand verification (named, not script-delegated):**
- **Inlined ctors** (12 rows): L278, L349, L404, L419, L428, L488, L492, L499, L501, L547,
  L554, L555, L600, L651, L652 — verify stores in the row body directly (L419 done this lane:
  type 0x6B / vtable 0xdb5994 / payload arg at +0xC).
- **L613 0x413920**: ctor 0x41cca0 (ExtraLight) sets type 0x29; the row then overwrites the
  type byte with 0x40. The model must construct the ExtraLight-shaped payload and tag it
  0x40 (int6 has both DataValue29 and DataValue40 as u32 — confirm which payload struct the
  0x40 variant uses before writing the wrapper). L641 uses the same ctor untampered (0x29).
- **L282**: gating is absent (§1.3) — the wrapper is store-then-create-always.
- **Ctors with internal allocation / sub-object init**: 0x4094b0 ExtraSeenData (L445),
  0x41dfc0 ExtraLastFinishedSequence (L593; allocates its text buffer — the int6 variant holds
  a String, which is the modelled form), 0x409690 ExtraHavok (L549/L551), 0x41f8f0
  ExtraFactionChanges (L493), 0x420030 ExtraPlayerCrimeList (L615). Each needs its sub-object
  init traced to the variant's default (empty Vec / empty String / zero handle).
- **L600**: SetActorCause (0x5a22f0) is called on both paths and once on the cause argument
  before creation; the entry's own construction is inlined stores only.

---

## 4. Variant-extension check (against int6 @ e4ba0ba)

int6's `ExtraData` enum covers 130+ type bytes (`type_id()` match read in full this lane).
Standing decision class (coordinator/owner-level, from the REHOME programme): types
131/90/25/117/95/56/58/82/101/102/80/83/123/27 (decimal) etc. — variant-storage extensions
that can change flipped-row evidence. Findings for THIS family:

### 4.1 NEW types with NO int6 variant at all (4 types / 5 rows) — new decision items

| type (dec) | rows | canon class (RTTI) | payload (alloc) |
|---|---|---|---|
| 0x7C (124) | L430 0x40cf70 | ExtraGuardedRefData | 0x10 payload bytes (0x1C alloc) |
| 0x01 (1) | L549 0x410e20, L551 0x410f60 | ExtraHavok | 8 bytes (0x14) |
| 0x02 (2) | L548 0x410d30 | ExtraCell3D | 4 bytes (0x10) |
| 0x0A (10) | L560 0x4116c0 | ExtraCellCanopyShadowMask | 0x10 bytes (0x1C) |

None of these four is on the standing list (124, 1, 2, 10 decimal are all absent from it).
Adding a variant is additive for the enum, but each new variant's payload shape is a model
decision of the same class — **flagged for the coordinator; the 5 rows stay out of the
BESPOKE-6/7 slices** until the decision lands.

### 4.2 Collisions with the standing decision class (variant exists, storage in question)

| type (dec) | rows | situation |
|---|---|---|
| 0x53 (83) | L409, L620, L621 | int6 ExtraObject53 is a **unit variant (stores nothing)**; canon entries carry a flag byte / list at +0x14. Hard collision — same class as the standing type-83 item. OUT. |
| 0x75 (117) | L602 | DataValue75 { i32 } covers the +0xC topic handle, but post-create 0x41eae0 works on an entry-internal list with no storage. OUT. (L633, same type, stores only +0xC → fits; it is IN slice 7 — the RA must confirm the created entry's unused list fields are unobservable for that row.) |
| 0x5A (90) | L492 | ExtraNavMeshPortal { portal: u32 } — the row's created entry is exactly the portal handle at +0xC, so it plausibly fits; but type 90 is on the standing list, so RA confirms against the stay rationale before flipping. IN slice 6 with that check named. |
| 0x19 (25) | L614 | ExtraPackage's fields (package_data u32, serialized_len u16, field_10, field_14, 3 flag bools) plausibly map onto the ctor's 6 args (package, value, options, 3 flags; alloc 0x1C), but type 25 is a standing item — field mapping must be proven against ctor 0x41d9e0's stores in the impl lane, not assumed. Held OUT of slice 6/7 pending that proof; listed as first candidate once proven. |
| 0x50 (80) | L554 | DataValue50 { field_0d: u8 } fits L555 fully; L554 also reads a mode byte (==0xFF test) whose offset must be verified — if it is a second payload byte the variant lacks it. L555 IN slice 7; L554 held for the offset check. |

### 4.3 NEW storage-extension candidates (not on the standing list)

Variant exists but holds only a u32/f32 where the row's created entry needs structured storage:

| type (dec) | rows | need |
|---|---|---|
| 0x45 (69) | L462 | ExtraObject45 is a unit variant; ExtraFriendHits carries list members (post calls 0x4225a0/0x422080). OUT. |
| 0x84 (132) | L651 | DataValue84 { i32 } vs entry list (append/contains/remove in-row). OUT. (L652 type 0x85 is fine — ExtraLitWaterRefs has a Vec.) |
| 0x7E (126) | L603 | DataValue7E { u32 } vs 20-byte payload + entry method 0x41faa0. OUT. |
| 0x54 (84) | L622 | ExtraFloatValue54 { f32 } vs ExtraActivateRefChildren list payload (alloc 0x18). OUT. |
| 0x35 (53) | L615 | DataValue35 { u32 } vs list-head payload (present path appends via extra->list). OUT unless RA accepts the ctor-initialised list as modelled by a Vec variant change — that IS the extension decision. |
| 0x06 (6) | L644 | DataValue06 { u32 } vs string sub-object payload (Set via 0x4019c0 on both paths). OUT. |
| 0x3E (62) | L321 | Reverse direction: canon alloc is 0x0C (ExtraCannotWear, payload-less) but DataValue3E { u32 } gives the modelled entry a payload dword canon does not have. Held OUT for RA scrutiny of whether any flipped row reads type-0x3E payload (if one does, the two canon shapes conflict and this becomes a decision item). |
| 0x76 (118) | L575 (T) | slots array behind the +0xC handle; u32 variant cannot be indexed. OUT. |
| 0x77 (119) | L654 (T) | array store through the +0xC handle; same problem. OUT. |

### 4.4 Non-collisions worth recording (name ≠ shape)

Canon RTTI names and int6 variant names diverge in places; the type byte + payload shape
govern, and all of these fit their existing variant's storage: L311 type 0x15 =
ExtraContainerChanges (int6 ExtraIntValue15, dword ✓), L392 type 0x39 = ExtraItemDropper
(int6 variant named ExtraMultiBoundData { data: u32 } ✓ handle), L457 type 0x62 =
ExtraMultiBoundData (int6 ExtraDataValue62 ✓), L533 type 0x30 = ExtraScale (int6 variant
named ExtraHealth { f32 } ✓), L319 type 0x1F = ExtraGhost (int6 ExtraEnableParent, unit ✓
payload-less), L370 type 0x1A = ExtraTresPassPackage (int6 ExtraValue { i32 } ✓ handle),
L382 ExtraDataValue13 { position: [f32;3] } ✓ exact, L381 ExtraRunOncePacks { Vec } ✓,
L634 ExtraSayTopicInfoOnceADay { Vec } ✓, L593 ExtraLastFinishedSequence { String } ✓.

---

## 5. Slice plan

### 5.1 Seam design (one shared seam, thin wrappers)

No new abstraction is needed: the seam already exists in int6 as the triple
`get_by_type` / `get_by_type_mut` + `add` + per-type variant constructors (§2.2/2.3).
BESPOKE-6 adds, per row, one thin wrapper on `ExtraDataList` in extra_data.rs following the
`set_health_percentage` shape exactly:

```rust
pub fn <row verb>(<args>) {
    if let Some(e) = self.get_by_type_mut(T) { <present ops>; return; }
    self.add(ExtraData::<Variant>(<Variant>::new(<ctor args>)));
    <create-path / joined post ops>
}
```

Rules for the impl lane: (i) gating verified per row from the binary, never assumed from the
trace (the L282 counterexample, §1.3); (ii) remove-on-value rows (L435/L447/L530/L531/L533/
L547/L559/L592/L600-class) keep their remove branch in the same wrapper, in canon position;
(iii) prepend types in this family (only L526 type 0x2B among A rows; 0x15 rows L311 are
gated-create — add() already handles position); (iv) one test per row minimum, pinning BOTH
branches with canon-computed expectations (the BESPOKE-5 L312 test failure is the anti-pattern:
a test that pins present-only behaviour for a get-or-create row is a FAIL at RA).

### 5.2 Lineage: build on int6 (new worktree off int6 HEAD)

**int6 basis, not w27.** Reasons: (1) int6's extra_data.rs already contains the full variant
enum, the `add`/`get_by_type` seam, and L312's own int6 form — on w27 every one of these rows
would be written against the older BsExtraData model and immediately become REHOME debt
(the REHOME programme has already re-pointed 199+ S001 rows w27→int6 for exactly this reason);
(2) the variant-extension questions in §4 are int6-enum questions — they can only be answered
on the int6 tree; (3) BESPOKE-1…5's w27 lineage is closed for new S001 extra_data work by the
re-home programme's direction. Worktree: fresh local clone off A:\Project\openfo3-int6
(HEAD e4ba0ba at prep time — impl lane re-verifies HEAD at start; local clone, never a network
clone), scoped tests = `cargo test -p fo3_gamebryo_core` on the PC (heavy work on PC per
standing rule; VM flock rule if any VM-side check is run).

### 5.3 Slice split

- **BESPOKE-6 (seam + core, 25 rows)** — variant exists, storage verified compatible in §4,
  out-of-line ctor RTTI-verified this lane, no post-create list/string ops:
  L308, L309, L311, L314, L319, L320, L322, L349, L359, L370, L376, L381, L392, L404, L428,
  L435, L441, L445*, L447, L457, L481, L484, L488, L492*, L493 (* = named extra check in §3/§4:
  L445 ctor sub-allocation trace; L492 type-90 stay-rationale check).
- **BESPOKE-7 (remainder clean, 33 rows)** — inlined ctors, pairs, post-call rows, class B/T:
  L278, L382, L414, L499, L501, L525, L526, L527, L530, L531, L532, L533, L540, L541, L547,
  L555, L559, L572, L592, L600, L606, L607, L613*, L629, L633, L634, L641, L652 (A, 28 rows;
  *L613 type-override hand case), L282, L419, L593 (B, 3 rows), L627, L628 (T, 2 rows).
- **Held out (named classes, §4)**: missing-variant 5 rows (L430, L548, L549, L551, L560);
  storage/standing 13 A rows (L321, L409, L462, L554, L602, L603, L614, L615, L620, L621,
  L622, L644, L651); L597 (B; blocker is its DESYNC ctor, not storage); L575 + L654 (T;
  handle-indexing storage); class C 4 rows (L659, L664, L668, L669 — load/copy programme);
  class H L264 (coordinator re-point).
  Arithmetic (script-verified this lane): A 71 = 25 (BESPOKE-6) + 28 (BESPOKE-7) + 18 held;
  B 4 = 3 + 1 held; T 4 = 2 + 2 held; slices total 58 rows; 58 + 18 + 1 + 2 + 4 (C) + 1 (H)
  = 84 ✓ (the full §1.1 census).

### 5.4 RA shape + batch tripwire

- **RA**: one independent re-audit lane per slice (VM-side, binary-arbitrated): re-run the
  §3 ctor script and diff vs this record's table; per-row element check of gating, present
  ops, create ops, post ops, and test expectations (both branches pinned, canon-computed).
  Disclosure judged up front: allocator-failure = UB class (owner ruling) — the ONLY standing
  disclosure for the seam; per-row disclosures (post-call callees still 未実装, e.g. 0x4201f0)
  follow the landed seam-disclosure precedent from BESPOKE-1…5.
- **CK**: compile pre-check of the slice commit (git-archive snapshot, VM flock cargo check)
  before the PC test run, per the standing CK protocol.
- **Batch tripwire**: stated BEFORE the run — baseline = `cargo test -p fo3_gamebryo_core`
  count at the slice's parent commit; expected post = baseline + (number of rows in slice)
  minimum (one new test per row; rows with remove-branches may add more — any extra must be
  named in the lane's status before the run, not after). Ledger flip only after RA PASS +
  CK PASS; flip recount from the raw ledger (field-5 recount: S001 合格 488 + slice rows),
  per the ledger-count-integrity rule. NO ledger edits by the impl lane.

### 5.5 Risks / open items for the coordinator

1. L264 (the add body itself) is unflipped while its int6 implementation exists — re-point
   candidate; if the coordinator flips it via batch, the family's seam row closes with no impl work.
2. §4.1's four new types (124/1/2/10) and §4.3's storage candidates are one decision batch —
   they should go to the coordinator together with the standing list, not piecemeal per slice.
3. L664 (copy dispatcher) calls most class-A rows; once BESPOKE-6/7 land, its direct create
   sites (7) still need their own audit — it does not become flippable automatically.
4. Two add call sites in many bodies are the success/null pair of ONE create site (alloc
   count is the create-site count) — the impl lane must not double-count rows or tests.
