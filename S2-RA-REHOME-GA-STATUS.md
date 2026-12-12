# S2-RA-REHOME-GA — Independent re-audit STATUS / VERDICT

Lane: S2-RA-REHOME-GA (VM-side, READ-ONLY — no code changes, no ledger edits, no PC builds)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-ga/ (extra_data_new.rs,
extra_data_parent.rs, commit.diff, sweep.py, sweep-out.json)

## Identity evidence
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (matches brief).
- PC worktree w33 HEAD = 36d8dce4bbf2477850ef6c9d2fa513740e1f10db, parent 12498f1,
  tree clean; diff-tree = exactly one file (extra_data.rs).
- Fetched extra_data.rs via git show; LF-normalized git blob SHA-1 =
  56eb0039a483f922c869649ea708fe98fcb5e2b3 == PC ls-tree blob at the commit. Identity proven.
- Parent blob 3112734f62629c852f56194ebdb44dda745b9a5d (3,748 lines -> 4,536).
- Local diff hunks (9): doc fix x2, 10 new variant structs, enum variant arms,
  type_id arms + payload_dword_at, is_not_equal arms (new types only), typed getters
  (new types only), field_dword_or_zero helper, 50 accessors + ga_accessor_tests.
  NO existing body (get_by_type/add/remove/save_size/comparators) is modified.

## Own exe work (capstone, from the real exe — not inherited)
- Sweep of all 54 accessor bodies: 54/54 exact 8-instruction shape
  (push type; call 0x40a4c0; test; je->xor; mov eax,[eax+disp] dword; ret; xor; ret);
  extracted (type,disp) == impl table on all 54 rows (disp census 0xC x50, 0x10 x3, 0x14 x1).
- Callee 0x40a4c0 re-disassembled: byte arg; gate1 shr3/cmp 0x12/jae->0; gate2 flag byte
  [list+8+(t>>3)] bit 1<<(t&7) -> 0; TLS cache only after gates, list-keyed, t<=0x8c;
  walk head [list+4], cmp byte [e+4], advance [e+8], first match, cache-store on find.
  == int6 get_by_type contract (has_type fuses gate1+gate2 in order; cache probe dead —
  grep: only writes are Default all-None and invalidate_cache all-None; iter().find first match).
- Add 0x40a320 re-disassembled incl. jump table decode: prepend set EXACTLY
  {0x0C,0x0D,0x0E,0x15,0x2B} (case 0x40a351 head-insert), all other types tail-append
  (0x40a3a4), NO duplicate search anywhere, presence bit set guarded index<0x12.
  == int6 add (insert(0) same set / push / mark_type same guard); remove_by_type clears
  the bit unconditionally (canon remove-entry 0x40ecb0 also clears it — RA-GA epoch scan).
  Contract spot-verified for types 0x0C (prepend, row 379), 0x0D (prepend, rows 294/295),
  0x2B (prepend), 0x19 (append, Package), 0x89=137 (gate edge: 137>>3=17<0x12, presence
  byte 17 exists in the 18-byte array), and the duplicate case (no dedup in canon add;
  first-match walk; int6 Vec order == chain order under its add).

## Projection audit (payload_dword_at)
- The projection is an explicit offset->named-field match, NOT a storage-order
  reinterpretation: every arm fires only at its stated offset(s) and returns the
  variant's first field (all dword-width: u32/i32/FormRef=u32 alias) except the three
  multi-dword arms, each canon-verified:
  - Script (0x0D): 0xC->script, 0x10->script_data. Canon: Script* at +0xC (decomp class
    view); ledger row 295 trace returns p->unk10 (+0x10 dword exists). PASS.
  - Pair2E (0x2E): 0xC->first, 0x10->second. Canon ctor trace: two int fields set at
    +0xC/+0x10 (Owner695 data/extra). PASS.
  - Package (0x19) — SETTLED FROM CANON: decomp ctor view (f3blk 19362-19377):
    BSExtraData base (type +0x4, next +0x8), then `void* package` +0xC, `int unk10` +0x10,
    `int unk14` +0x14, bool flags +0x18/+0x19/+0x1A; second view names +0xC m_pkData.
    Ledger traces: row 363 object[3] (+0xC), row 364 p->unk10, row 365 object[5] (+0x14).
    int6 arms map 0xC->package_data, 0x10->field_10, 0x14->field_14 EXPLICITLY;
    package_data_serialized_len (u16) is never returned by any arm — it is an auxiliary
    save-size field (used only in the save_size Package arm), not indexed by the
    projection. The brief's straddle scenario does not occur. Rows 363/364/365 PASS.
- Canon first-field spot-verification from decomp class views (f3blk_00400000_o2.cpp):
  Ownership 0x21 owner TESForm* (ctor trace), Global 0x22 m_global TESGlobal* (ctor trace),
  OriginalReference 0x15 `int unk0c`, Poison 0x3F AlchemyItem* poison, HeadingTarget 0x46
  TESObjectREFR* target // 0C, RagDollData 0x14 RagDollData* data, Primitive 0x6B
  BSPrimitive* primitive (ctor), PatrolRefData 0x6F void*/entry* data // 0C,
  PortalRefData 0x77 void* portalRef0C, Data72 0x72 void* data, Room 0x79
  NiPointer m_room, Value 0x1A `int value` (f3m_0041da20 view: ExtraValue(int v):
  value(v) — the Data18 memcmp view is an unnamed-field stand-in; the int view governs +0xC),
  Pair5B 0x5B unk0C(a)/unk10(b) ints (ctor). All match the projected int6 first field.
  Remaining single-dword DataValue variants (0x03,0x1C,0x20,0x2C,0x37,0x3B,0x3C,0x44,0x51,
  0x62,0x63,0x67,0x69,0x70,0x74,0x76,0x89): struct extraction confirms the projected field
  is the sole/first field, dword-width, and the class doc cites its canon +0x0C field
  (e.g. MapMarker "handle at +0x0C"; EnableParentRef "reference at +0x0C, flags byte at
  +0x10" — row 383 reads only 0xC; the arm correctly returns None at 0x10).

## 10 new variants (0x05,0x0B,0x10,0x29,0x35,0x40,0x49,0x61,0x6C,0x78)
- type_id() arms return the exact type bytes (read in the diff).
- Each accessor body in the exe reads the dword at +0xC for these types (own sweep) —
  that dword IS the meaningful value the ported function returns; the single-dword
  variant holds exactly it. Documented as partial in code.
- is_not_equal arms: `a != b` on the held dword — same shape as every pre-existing
  single-dword variant arm in the same function; arms are additive only (diff proves
  no existing arm changed), so no other row's behaviour is disturbed. No canon
  comparator override for these 10 types exists in the decomp packet. See seam S2.

## 4 exclusions — all JUSTIFIED (canon-side proof)
- 276 Lock (0x2A): decomp class views: entry +0xC is `Data* data` / RLockDataStandIn* —
  a POINTER; comparator dereferences it (a->unk00/04/08/0C/10). int6 inlines
  ExtraLock{data: LockData}; no pointer dword exists. JUSTIFIED.
- 279 Teleport (0x2B): +0xC is `TeleportData* data` (other view ExtraSaveCounter*
  m_pkData // 0x0c); ledger row 279 trace returns `extra->data` as void* — the pointer
  itself. int6 inlines ExtraTeleport{data: TeleportData}. JUSTIFIED.
- 468 LastFinishedSequence (0x41): +0xC is `const char* sequence`; comparator strcmp's
  the pointed text. int6 holds String. A Rust buffer address is not the canon value.
  JUSTIFIED.
- 579 RoomData (0x7B): RoomData is a separate HeapObject (portals list, refs list,
  flags byte), `new RoomData` handed by pointer to the entry setter (FUN_00411e70).
  int6 inlines ExtraRoomData{data: RoomData}. JUSTIFIED.
- payload_dword_at has NO arms for these 4 variants (falls to `_ => None`), pinned by
  the exclusion test; no accessor methods exist for them — the commit claims nothing
  for these rows.
- Flip-side (already-landed int6 paths): add/get_by_type/save_size observables for the
  4 types are unaffected by the inlining — 0x2B is in the canon/int6 prepend set,
  Lock save-size arm and Lock comparator were FIX2-RA-passed elements, LFS save-size
  uses sequence.len()+1 == canon strlen+1 semantics. One pre-existing model gap found,
  NOT introduced by this commit: int6's RoomData omits canon's m_kPortals list
  (flags+refs only); no path in this file reads portals. Recorded as seam S3.

## Tests (read, not re-run — brief is VM read-only; impl lane's scoped run recorded 29/29)
- ACCESSOR_TABLE: 50 (type,disp) pairs == my exe-derived pairs for the 50 rows
  (programmatic cross-check, equal). accessor_table_covers_every_row asserts len 50
  + pairwise-distinct pairs.
- every_accessor_returns_planted_field_value: plants [0xA5A50001/2/3] through the
  typed constructors and asserts accessor == planted[(off-0xC)/4] for all 50 —
  asserts the exe-derived values end-to-end, incl. Package d[1]->field_10, d[2]->field_14
  (planted_entry type 25 passes serialized_len 0 separately).
- every_accessor_returns_zero_when_type_absent: empty list + unrelated-type list -> 0.
- lookup_walks_past_nonmatching_entries: first-match/walk order asserted.
- presence_flag_gates_the_lookup: routes through the PUBLIC API (add x2 of type 16,
  remove_by_type) — the duplicate-remove bit-clear quirk: count stays 1 yet
  get_by_type is None and accessor 0; after re-add, first match is the surviving
  duplicate (0x33334444). Canon-faithful (canon remove clears the bit; canon add
  does not dedup).
- type_beyond_lookup_flag_limit_is_absent: asserts has_type(144)==false and
  get_by_type(144)==None — the GATE OUTCOME, not storage extent. Correct per brief.
- inlined_object_payloads_have_no_dword_projection: pins the 4 exclusions.

## Naming / doc fixes
- Naming grep over all added diff lines: 0 hits for FUN_/DAT_/Cls_/GlobalObjectO2,
  0 canon VAs (no 0x0040…/40a4c0 patterns), 0 hex constants >= 6 digits.
- Doc fix 1 (list struct): now states canon carries 21 presence bytes, every canon
  body bounds the flag-byte index below 18, port stores the 18 touchable bytes —
  matches canon evidence (gate <0x12, add guard <0x12, clear memsets 0x12). TRUE.
- Doc fix 2 (get_by_type): now states cache never populated / always misses —
  verified by grep (no Some write exists). TRUE.
- Both hunks are comment-only; diff proves no storage/behaviour change outside
  projection, variants, accessors, tests, comments.

## Non-blocking seams (named, do not change any row verdict)
- S1 Handle convention: for pointer-payload rows (284, 285, 293, 294, 316, 363, 380,
  383, 420, 421, 424, 427, 471, 475, 584) canon's dword is a raw pointer; int6 returns
  the u32 handle its pre-existing typed model stores for that object. This is the
  int6-wide convention the re-home was ordered to build on (analysis recommendation A),
  not a defect introduced by this commit; the projected FIELD is in every case the
  field canon's +0xC holds.
- S2 New-variant auxiliary arms: is_not_equal for the 10 new types follows the file's
  established single-dword convention and save_size treats them via the `_` arm
  (contributes 0). Neither is on any of the 50 accessor rows' path; the types could
  not exist in int6's model at all before this commit. Their full class payloads /
  comparators / save-sizes remain separate unimplemented rows, as the code documents.
- S3 int6 RoomData omits canon's portals list (pre-existing, not this commit);
  coordinator should record it against the RoomData class rows, not the GA rows.

## VERDICTS — 50 PASS / 0 FAIL; exclusions 4/4 JUSTIFIED
PASS (ledger line: type/disp): 273:16/0xC, 274:41/0xC, 275:64/0xC, 280:44/0xC,
281:21/0xC, 283:32/0xC, 284:33/0xC, 285:34/0xC, 293:63/0xC, 294:13/0xC, 295:13/0x10,
316:70/0xC, 343:73/0xC, 360:28/0xC, 363:25/0xC, 364:25/0x10, 365:25/0x14, 371:26/0xC,
373:53/0xC, 379:12/0xC, 380:20/0xC, 383:55/0xC, 395:3/0xC, 397:59/0xC, 399:137/0xC,
400:81/0xC, 403:108/0xC, 420:107/0xC, 421:111/0xC, 422:118/0xC, 424:119/0xC,
427:114/0xC, 429:112/0xC, 432:60/0xC, 439:46/0xC, 440:46/0x10, 442:11/0xC, 444:5/0xC,
448:68/0xC, 450:116/0xC, 452:103/0xC, 454:99/0xC, 456:98/0xC, 471:66/0xC, 475:61/0xC,
489:91/0xC, 498:105/0xC, 582:120/0xC, 584:121/0xC, 588:97/0xC.
Exclusions: 276 JUSTIFIED, 279 JUSTIFIED, 468 JUSTIFIED, 579 JUSTIFIED.
The 50 rows' flips may be re-pointed to commit 36d8dce.
