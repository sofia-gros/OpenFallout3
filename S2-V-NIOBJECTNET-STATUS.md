# S2-V-NIOBJECTNET status — verification of S2-W2-NIOBJECTNET (w17) @ b109fdc

- Lane: S2-V-NIOBJECTNET (verification only; no code fixes, no commits).
- Target: commit b109fdc on A:\Project\openfo3-s2-w17 (branch port/s2-w17),
  base 2413b32, tree clean at verification. Diff = 5 files
  (fo3_gamebryo_core/src/extra_data.rs NEW 1146 lines, lib.rs,
  fo3_nif/src/blocks/{extra,mod,node}.rs).
- Scope (lane counts): niobjectnet 17 miss + 1 div, niextradata 10 miss,
  nistringextradata 6 miss + 1 div, nibinaryextradata 6 miss,
  niswitchstringextradata 9 miss, nistringsextradata 8 miss
  = 56 miss + 2 div. NOTE: the raw ledgers carry more rows for these
  files (e.g. nibinary 8 miss, niswitch 10 miss, nistrings 9 miss,
  niextradata 11 miss incl. NiAccumulator ClearCamera 00748e30 — which
  the port DOES implement as NiAccumulator::clear_camera); the lane's
  FUNCTION-INVENTORY counts are the flipped-scope basis, as in prior
  lanes. w17's extra_data.rs verified as it stands; the w15
  BSExtraData extra_data.rs collision is integration's concern.

## VERDICT: NOT flipped — re-audit found 2 rows with named element
## mismatches (build/tests PASS, see below)

### Mismatch 1 — niobjectnet 00824d10 NiObjectNET::LoadBinary (the divergent row)
Canon (ledger-G068 trace; confirmed in f3_decomp niobjectnet.cpp,
NiObjectNET::LoadBinary @fnv 0x00a5c080): name gate <0x14010001
ReadFixedString vs ReadStringTableEntry; then IF version < 0x0500000B:
ResetStreamState TWICE, no count read; ELSE: ReadUnsignedInteger THEN
ResetStreamState (once).
- (a) Port runtime NiObjectNet::load_binary
  (fo3_gamebryo_core/src/extra_data.rs): old path has the 2 resets,
  but the modern path reads the count and NEVER calls
  reset_stream_state — canon's trailing ResetStreamState on the
  >=0x0500000b path is missing. The port's own NiStream model tracks
  stream_state_resets and implements the old-path resets, so this is
  an element omission in the modelled body, not a seam.
- (b) Port fo3_nif NiObjectNET::read_with_version retains the
  pre-existing `num_extra > 4096` error return that the ledger's
  divergent-row difference explicitly lists as a port addition canon
  does not have; the lane's gate fix did not remove it.
The name gate itself and the count-not-read <0x0500000b gate are
correct in BOTH the runtime and the fo3_nif read path.

### Mismatch 2 — niswitchstringextradata 0085f7b0 SaveBinary (missing)
Canon (ledger-G069 trace; f3_decomp niswitchstringextradata.cpp
NiExtraDataView::LoadFromStream @fnv 0x00a939d0, the SaveBinary body
for this class): base save (FUN_00a7b2c0) + the entry-count field +
one stream SaveLinkID call (FUN_00a64160) per entry + the trailing
link-count field. The port has NO switch save body at all:
extra_data.rs provides switch_load_binary, switch_is_equal,
copy_string_list_to, clear_switch_strings and switch_viewer_strings,
but no switch_save_binary / link-id save counterpart. Row stays
関数がない未実装.

## Re-audit PASS items (element-exact vs ledger-G067/G068/G069 traces + decomp)
- niobjectnet: AddExtraData auto-naming (00824920) — RTTI name
  truncated at first "ExtraData" (no occurrence -> prefix length 0,
  matching canon's null-substr -> uiStrLength 0), suffix
  format "ED%03d" with index = current extra count (u16 at +0x14);
  generated only when the name handle is empty; null-extra guard is
  value-type n/a. DeleteExtraDataByKey (00824b10) — empty-count ->
  false, empty key -> false, binary search with
  compare = key interned-ID difference vs entry name ID (canon:
  pointer difference of interned handles; the port's interned-ID
  model is the disclosed equivalent), equal -> DeleteExtraData(mid),
  >0 -> low=mid+1 else high=mid-1. ClearExtraData (00824c30) —
  back-to-front delete loop, then capacity/count zeroed.
  CopyMemberData (00824f20) — mode 1 shares the name handle, mode 2
  appends the exact-type suffix char and re-interns (canon buffer
  strlen+2, suffix at the old NUL position); cloneable extras
  MakeClone'd into dest (port replicates AddExtraData's grow-by-1
  capacity step), controller cloned. AddController (00825090)
  prepend / RemoveController (00825110) unlink head+mid-list with
  removed node's next cleared (Vec model). ProcessClone (00824580)
  base -> each extra -> head controller only. ResizeExtraData
  (00824820) capacity 0 -> false, first alloc zeroes count, regrow
  preserves entries. LinkObject (00824d70) legacy direct chain vs
  GetLinkID + Resize + AddExtraData loop, controller resolved after.
  Post-link pass (00825330) legacy chain -> array conversion +
  exact-type placeholder removal with scan restart (i = 0 after each
  removal; exact-type modelled as is_legacy_placeholder, disclosed
  unproven in the lane report). SaveBinary (00825240) name link,
  geometry-controller extra count + link IDs, first streamable
  controller's link ID (skips non-streamable). IsEqual (008254b0)
  name, geometry-controller pairwise Equal, controller count +
  pairwise. RegisterStreamables (00824e10), RefreshExtraData
  (008d0ea0, lookup + conditional cache swap), MorphTarget setter
  (00824c90), NiAccumulator::ClearCamera (00748e30), class-name
  accessor (00625c20, returns the RTTI name).
- Version gates in fo3_nif read paths: NiObjectNET::read_with_version
  name <0x14010001 fixed-string vs table entry, extra count not read
  <0x0500000b — both match canon (subject to Mismatch 1b's retained
  guard). NiStringExtraData::read_with_version (0083e590 divergent):
  base gates + string gate <0x14010001 fixed vs table; the
  <0x0500000b path reads the legacy count then the fixed string,
  matching the composed base old-path + string read.
- Extra-data family layouts (task item 3): NiExtraData name at +8
  (base field, load/save/link all operate on it); NiBinaryExtraData
  payload at +0xc / size at +0x10 (load reads size then payload only
  when size > 0; save writes size then payload only when non-empty;
  clone deep-copies only when size > 0, else empty; IsEqual =
  null/size/memcmp order); NiStringExtraData string at +0xc (Equals =
  handle equality after null check; RegisterStreamables = base +
  string handle; CreateCopy = base copy + string transfer);
  NiStringsExtraData count at +0xc / strings at +0x10 (load count>0
  alloc+read each stream string else null; save count + each
  WriteStreamString with null -> length 0; CopyMemberData deep copy
  with null/empty -> dest null+0; IsEqual size/presence/strcmp order;
  FreeStrings cleanup); NiSwitchStringExtraData count at +0xc /
  strings at +0x10 / index at +0x14 (load count + strings + index in
  that order; Equals size -> index (canon m_iType slot) -> presence
  -> strcmp; CopyStringList null/empty -> dest strings+count zeroed
  with index untouched, else index clamped to -1 out of range + deep
  copy; Create defaults strings null, count 0, index -1).
- NiExtraData rows: ctor from name handle, Create (empty name),
  CopyMemberData (name transfer at +8), RegisterStreamables (base +
  name handle), SaveBinary (name serialization), LinkObject
  (<0x0500000b name from loaded object), IsEqual (same-kind gate +
  name), LoadBinary (00845bc0: old path ResetStreamState once, count,
  exact-kind-only buffer read creating + registering a
  NiBinaryExtraData — exact-kind modelled as plain-Base payload, the
  lane's disclosed unproven identity; modern gates
  <0x14010001 fixed vs table), GetViewerStrings (class-name + name
  entries; the "key = value" rendering is the lane's disclosed
  unproven format, keys/order/counts match the traces).
- Naming: git show of b109fdc greps clean for FUN_/DAT_/Cls_ and
  other decompiler identifiers across all 5 files (code + comments).

## Judgements spot-check (task item 4) — both HOLD as substrate
- nibinaryextradata 007289e0 (RTTI Check thunk): decomp
  nibinaryextradata.cpp @fnv 0x00a89ae0 body is a single
  `return ((FUN_00cb9c70_cls*)this)->Check(a);` — a pure forwarding
  thunk into the RTTI Check machinery, no game-visible computation.
  Genuinely substrate; the lane's modernization judgement is sound.
- niswitchstringextradata 00557f30 (neighbour-class deleting
  destructor): decomp @fnv 0x00a918e0 body = vtable reset to
  DAT_0109f9b4 + ReleaseObjectArray(f4) + IF(flags & 1) deallocate —
  a compiler deleting-destructor shell. Genuinely substrate.
  (The in-family deleting destructors 004ca600 / 004e5d50 were NOT
  judged modernization by the lane; their cleanup halves are
  implemented as free_strings / clear_switch_strings — correct
  treatment.)
  Per the flip rule these 2 rows are NOT flipped to
  modernization-confirmed in this run because the overall verdict is
  not a full PASS; the spot-check result is recorded here for the
  re-run lane to carry.

## Scoped build+test (PC, windowless, disk A: 114.33 / C: 32.65 GB)
- CARGO_TARGET_DIR=A:\tmp\s2t-w17 (private), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- cargo check -p fo3_gamebryo_core -p fo3_nif: PASS (exit 0;
  warnings only, incl. a pre-existing unused-dependency warning).
- cargo test -p fo3_gamebryo_core -p fo3_nif: PASS — 7 passed /
  0 failed / 0 ignored (fo3_gamebryo_core 4, fo3_nif 3, plus two
  0-test targets).

## Outcome
Rows stay 関数がない未実装 / 関数あるが中身が違う pending a fix lane:
(1) add the trailing ResetStreamState to NiObjectNet::load_binary's
modern path and remove the num_extra > 4096 guard from
NiObjectNET::read_with_version (row 00824d10); (2) implement the
NiSwitchStringExtraData save body (row 0085f7b0). Then an
S2-V-NIOBJECTNET re-run (re-audit scoped to those two rows; the
modernization spot-check above stands). S2-V-NIOBJECTNET done;
slot released.
