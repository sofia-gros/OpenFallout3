# S2-REHOME-GA-IMPL — STATUS

Lane: S2-REHOME-GA-IMPL (OpenFallout3 STEP 2) — RE-HOME of the 54 verified GA
accessors onto the integration tree's own ExtraDataList model (analysis
recommendation A). Implementation only — NO ledger edits.
Base: A:\Project\openfo3-int6 @ 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed
New worktree: A:\Project\openfo3-s2-w33, branch port/s2-w33 (local clone of int6).
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-ga-impl/

## Spec read
- S2-REHOME-GA-ANALYSIS-STATUS.md (all five answers + Q5 change set) — read in full.
- S2-RA-GEN-S001-GA-STATUS.md (canon contract: lookup gate data_type>>3 >= 0x12
  -> None; presence bit; head-chain first-match; entry layout type +0x4 /
  next +0x8 / payload +0xC) — read in full.
- S2-GEN-S001-GA-IMPL-STATUS.md (54-row (line, VA, type, disp) table) — read in full.
- S2-INT-13-STATUS.md (collision record) — read in full.
- Preserved files: extra_theirs.rs (w27 GA, 562 lines, reference for the 54
  signatures + 6 tests), extra_ours.rs (int6, 3,748 lines).

## Change set (from analysis Q5 — as taken)
1. Per-variant `payload_dword_at` projection on int6's ExtraData enum covering
   the variants the 54 rows touch (disp relative to entry start; payload base
   +0xC). THREE FLAGGED HARD CASES get explicit layout proof below BEFORE
   coding: Package (type 25) disps 0x10/0x14; LastFinishedSequence (type 65)
   String payload; Lock (type 42) +0xC word identity.
2. Ten new single-dword variants for types 0x05, 0x0B, 0x10, 0x29, 0x35, 0x40,
   0x49, 0x61, 0x6C, 0x78 (all disp 0xC), named from canon RTTI/decomp subtype
   names (no decompiler identifiers, no canon VAs in code/comments/tests).
3. The 54 accessor methods on int6's ExtraDataList delegating to its existing
   get_by_type, returning the projected dword (0 when absent) — same
   names/semantics as the w27 GA accessors.
4. Port the GA tests (6 tests incl. the 54-pair table test) adapted to int6's
   add/new construction paths, per the analysis's presence-gate / type-144
   notes. Expected values from the exe-derived (type, disp) table only.
5. Fix the two doc defects in int6's extra_data.rs (:158-159 "canon bitset"
   18-byte claim — canon is 21 bytes, the port's 18 is an unobservable-extent
   choice; :249-250 false cache-fill claim — the cache is never populated).
   Comments only; no storage/behaviour change.

## Flags noted (owner pre-authorization: continue, never park)
- 2026-12-05: an exec result carrying this project's own decomp/ledger grep
  output was flagged by an execution-risk check. Per the standing owner
  instruction (2026-11-26) and this lane's brief, noted here and CONTINUED;
  git/builds/tests on this project's own worktrees are pre-authorized.

## Worktree
- A:\Project\openfo3-s2-w33 created as `git clone --local` of
  A:\Project\openfo3-int6, branch port/s2-w33 at
  12498f1f8fa1e0e9f1fefec476bee247ea2b0fed (verified HEAD, clean tree,
  status --porcelain empty), origin re-pointed to
  github.com/sofia-gros/OpenFallout3, git identity sofia-gros
  <sofiagros4@gmail.com> set. (int6 HEAD itself has since moved to b26b6d5
  via INT-13B — not chased, by design.)

## Stages
- [x] Spec read; status file created
- [x] Hard-case layout proofs (Package / LastFinishedSequence / Lock + Teleport / RoomData found in audit)
- [x] Naming for the 10 new variants (file convention, see below)
- [x] Worktree w33 created + HEAD/clean verified
- [x] Implementation (projection + 10 variants + 50 accessors + doc fixes)
- [x] Ported GA tests (7 tests: the 6 ported/adapted + 1 exclusion test)
- [x] Scoped cargo test -p fo3_gamebryo_core (private target dir
  A:\tmp\cargo-w33-rehome-ga, CARGO_BUILD_JOBS=2, windowless):
  **29 passed, 0 failed** (22 pre-existing + 7 new ga_accessor_tests,
  each verified by name). One initial failure was a lane-side table
  error (row 579 type 123 planted instead of row 582 type 120),
  fixed and re-run green.
- [x] Commit (no cargo/rustc running against w33 immediately before;
  the only cargo process on the PC was another lane's fo3_esm test
  in a different worktree) + record below

## Deviations from the analysis change set (with reasons)
- 50 accessors instead of 54: rows 276/279/468/579 excluded after the
  layout proofs below (the brief's sanctioned exclusion path). The
  analysis flagged 276/468 as risks; the per-variant audit found the
  same pointer-flattening in 279 (Teleport) and 579 (RoomData).
- One extra test (inlined_object_payloads_have_no_dword_projection)
  pins the exclusion behaviour of payload_dword_at for the 4 classes.
- Typed getters (get + get_mut) were also added for the 10 new
  variants, following the file's generated per-variant pattern, so the
  new variants are uniform with every existing variant.

## Hard-case layout proofs (derived BEFORE coding, from decomp headers/source
in f3_decomp/src/f3staging/f3blk_00400000_o2.cpp + the extradataobjects packet
header + ledger traces)
- **Package (type 0x19, rows 363/364/365, disps 0xC/0x10/0x14) — PROJECTABLE.**
  Canon ctor view (f3blk lines 19362-19377): members in order
  `package` (pointer) at +0xC, `unk10` (int) at +0x10, `unk14` (int) at
  +0x14, flag bytes at +0x18/+0x19/+0x1A; the other view (line 17137) names
  the +0xC member `m_pkData`. int6's field names carry the canon offsets:
  its doc comment (extra_ours.rs:615) reads "ctor defaults: data 0,
  field_10 -1, field_14 0" and "Accessors read/write field_10, field_14" —
  `field_10` IS the +0x10 int and `field_14` the +0x14 int. The u16
  `package_data_serialized_len` sitting between them in the Rust struct is
  an auxiliary save-size field (the pointed-to data's serialized length,
  used only at extra_ours.rs:487), NOT a canon entry field — the same
  documented pattern as TeleportData.serialized_len (extra_ours.rs:103-105).
  The analysis's "straddle" worry assumed Rust storage order = canon order;
  the typed model is not a byte layout, and the canon-named fields decide.
  Projection: 0xC -> package_data, 0x10 -> field_10 as u32,
  0x14 -> field_14 as u32.
- **Lock (type 0x2A, row 276, disp 0xC) — EXCLUDED.** Canon entry layout
  (f3blk lines 4600-4605 and 32943-32947; packet header ExtraLock): the
  entry's +0xC word is a POINTER to a separately allocated lock-data object
  (that object's own fields are key at its +0x0, then +0x4/+0x8/+0xC/+0x10 —
  comparator at f3blk 32952-32972 dereferences it; the lock setter at
  4650-4660 deallocates and replaces the pointer). int6 FLATTENS the
  pointed-to object inline as `ExtraLock { data: LockData }` and keeps no
  dword for the pointer itself. (The V lane's "m_iKey word at +4" note is
  about the serialized XLOC chunk / the data object, not the entry word.)
  No honest projection exists on this representation -> row 276 excluded.
- **LastFinishedSequence (type 0x41, row 468, disp 0xC) — EXCLUDED.** Canon
  (f3blk lines 1663-1667 and the type-0x41 ctor at 31855-31866): the +0xC
  word is a `const char*` pointing to the entry's own heap-allocated copy
  of the sequence text (ctor allocates strlen+1 and copies). int6 holds
  `sequence: String` — the text itself, no pointer dword counterpart (a
  Rust buffer address is not the canon value and no test could plant an
  expected one) -> row 468 excluded.
- **Same pointer-flattening class found in two further rows during the
  per-variant audit (not flagged by the analysis):**
  - Teleport (type 0x2B, row 279, disp 0xC) — EXCLUDED. Canon
    (f3blk lines 1767-1772, 17159-17163): entry +0xC is a
    `TeleportData*` pointer; ledger row 279 trace reads `RET extra->data`.
    int6 inlines `ExtraTeleport { data: TeleportData }`. No pointer dword.
  - RoomData (type 0x7B, row 579, disp 0xC) — EXCLUDED. Canon
    (f3blk lines 34609-34614, 35201-35216): RoomData is a separate heap
    object (portals list, refs list, flags byte) handed to the entry
    setter as a pointer. int6 inlines `ExtraRoomData { data: RoomData }`.
    No pointer dword.
  Consistency rule applied to all 44 present-type rows: project iff int6's
  variant carries a scalar dword field (u32/i32/FormRef/float-bits) that
  its own docs/traces identify as the +0xC (or +0x10/+0x14) field — pointer
  fields modelled as u32 handles (Package package_data, Script script,
  RagDollData data, SavedAnimation/SavedHavokData data, Primitive, etc.)
  qualify; variants whose payload is an inlined composite object or a
  String with NO dword field for the entry word do not.
- Result: 50 of 54 rows re-homed; 4 excluded (276, 279, 468, 579).

## Naming for the 10 new variants
The ledger traces and decomp give no subtype name for type bytes 0x05, 0x0B,
0x10, 0x29, 0x35, 0x40, 0x49, 0x61, 0x6C, 0x78 (the accessor traces refer to
them by number only). Names therefore follow int6's own established
convention for such classes — `ExtraDataValue<HEX>` (already used for
0x03/0x13/0x1C/0x1E/0x20/0x3B/0x3C/0x44/0x51/0x62/0x63/0x65/0x66/0x67/0x69/
0x70/0x74/0x75/0x76/0x81/0x84/0x88/0x89/0x8C) — each documented as partial
(single payload dword at +0xC only; the full class payload is a separate,
still-unimplemented row elsewhere).

## Commit
**36d8dce4bbf2477850ef6c9d2fa513740e1f10db** on branch port/s2-w33
(parent 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed), local only, tree
clean after commit. One file changed:
crates/fo3_gamebryo_core/src/extra_data.rs (+792 / -4).
Contents: ExtraData::payload_dword_at projection (47 arms over 37
existing variants + the 10 new variants), 10 new single-dword
variants with type_id / is_not_equal arms and typed getters, 50
accessor methods on ExtraDataList delegating to get_by_type, the two
doc-comment fixes (presence extent at the list struct; cache-fill
claim at get_by_type), and the 7-test ga_accessor_tests module.
No ledger edits. No push.

## Re-homed rows (50)
| ledger line | VA | type | disp | projection used |
|---|---|---|---|---|
| 273 | 0x0040a990 | 16 | 0xc | ExtraDataValue10.value |
| 274 | 0x0040a9b0 | 41 | 0xc | ExtraDataValue29.value |
| 275 | 0x0040a9d0 | 64 | 0xc | ExtraDataValue40.value |
| 280 | 0x0040aae0 | 44 | 0xc | ExtraMapMarkerData.value |
| 281 | 0x0040ab00 | 21 | 0xc | ExtraIntValue15.value as u32 |
| 283 | 0x0040aba0 | 32 | 0xc | ExtraDataValue20.value as u32 |
| 284 | 0x0040abc0 | 33 | 0xc | ExtraOwnership.owner |
| 285 | 0x0040abe0 | 34 | 0xc | ExtraGlobal.global |
| 293 | 0x0040acc0 | 63 | 0xc | ExtraPoison.poison |
| 294 | 0x0040ace0 | 13 | 0xc | ExtraScript.script |
| 295 | 0x0040ad00 | 13 | 0x10 | ExtraScript.script_data |
| 316 | 0x0040b460 | 70 | 0xc | ExtraHeadingTarget.target |
| 343 | 0x0040bab0 | 73 | 0xc | ExtraDataValue49.value |
| 360 | 0x0040bd70 | 28 | 0xc | ExtraDataValue1C.value |
| 363 | 0x0040bdd0 | 25 | 0xc | ExtraPackage.package_data |
| 364 | 0x0040bdf0 | 25 | 0x10 | ExtraPackage.field_10 as u32 |
| 365 | 0x0040be10 | 25 | 0x14 | ExtraPackage.field_14 as u32 |
| 371 | 0x0040bf60 | 26 | 0xc | ExtraValue.value as u32 |
| 373 | 0x0040bfa0 | 53 | 0xc | ExtraDataValue35.value |
| 379 | 0x0040c2c0 | 12 | 0xc | ExtraIntValue0C.value as u32 |
| 380 | 0x0040c2e0 | 20 | 0xc | ExtraRagDollData.data |
| 383 | 0x0040c420 | 55 | 0xc | ExtraEnableParentRef.reference |
| 395 | 0x0040c6f0 | 3 | 0xc | ExtraDataValue03.value |
| 397 | 0x0040c7e0 | 59 | 0xc | ExtraDataValue3B.value |
| 399 | 0x0040c8d0 | 137 | 0xc | ExtraDataValue89.value |
| 400 | 0x0040c8f0 | 81 | 0xc | ExtraDataValue51.data |
| 403 | 0x0040ca00 | 108 | 0xc | ExtraDataValue6C.value |
| 420 | 0x0040cdd0 | 107 | 0xc | ExtraPrimitive.primitive |
| 421 | 0x0040cdf0 | 111 | 0xc | ExtraPatrolRefData.data |
| 422 | 0x0040ce10 | 118 | 0xc | ExtraDataValue76.value |
| 424 | 0x0040ce60 | 119 | 0xc | ExtraPortalRefData.portal_ref |
| 427 | 0x0040ced0 | 114 | 0xc | ExtraDataValue72.data |
| 429 | 0x0040cf50 | 112 | 0xc | ExtraDataValue70.data as u32 |
| 432 | 0x0040d020 | 60 | 0xc | ExtraDataValue3C.value as u32 |
| 439 | 0x0040d2d0 | 46 | 0xc | ExtraPair2E.first as u32 |
| 440 | 0x0040d2f0 | 46 | 0x10 | ExtraPair2E.second as u32 |
| 442 | 0x0040d3b0 | 11 | 0xc | ExtraDataValue0B.value |
| 444 | 0x0040d4a0 | 5 | 0xc | ExtraDataValue05.value |
| 448 | 0x0040d6b0 | 68 | 0xc | ExtraDataValue44.value |
| 450 | 0x0040d7a0 | 116 | 0xc | ExtraDataValue74.data |
| 452 | 0x0040d890 | 103 | 0xc | ExtraDataValue67.value |
| 454 | 0x0040d980 | 99 | 0xc | ExtraDataValue63.value as u32 |
| 456 | 0x0040da70 | 98 | 0xc | ExtraDataValue62.data |
| 471 | 0x0040deb0 | 66 | 0xc | ExtraSavedAnimation.data |
| 475 | 0x0040dff0 | 61 | 0xc | ExtraSavedHavokData.data |
| 489 | 0x0040e3e0 | 91 | 0xc | ExtraPair5B.first as u32 |
| 498 | 0x0040e590 | 105 | 0xc | ExtraDataValue69.data |
| 582 | 0x00412000 | 120 | 0xc | ExtraDataValue78.value |
| 584 | 0x004120f0 | 121 | 0xc | ExtraRoom.room |
| 588 | 0x00412270 | 97 | 0xc | ExtraDataValue61.value |

## Excluded rows (4) — coordinator decides their flip disposition
- 276 (VA 0x0040a9f0, type 42 Lock, disp 0xC): canon entry word is a
  pointer to a separately allocated lock-data object; int6 inlines
  that object (ExtraLock { data: LockData }) and holds no dword for
  the pointer. Proof in the hard-case section above.
- 279 (VA 0x0040aac0, type 43 Teleport, disp 0xC): canon entry word
  is a TeleportData pointer; int6 inlines it
  (ExtraTeleport { data: TeleportData }). Same class as Lock.
- 468 (VA 0x0040ddc0, type 65 LastFinishedSequence, disp 0xC): canon
  entry word is a char pointer to the entry's heap copy of the text;
  int6 holds the String itself.
- 579 (VA 0x00411f00, type 123 RoomData, disp 0xC): canon entry word
  is a pointer to a separate heap RoomData object; int6 inlines it
  (ExtraRoomData { data: RoomData }).
For all four, payload_dword_at returns None at 0xC on int6's model
(pinned by the inlined_object_payloads_have_no_dword_projection
test); no accessor method was created for them, so nothing in the
commit claims their computation.
