# S2-W2-BSEXTRADATA-2 STATUS

Lane: S2-W2-BSEXTRADATA-2 (BSExtraData remainder, STEP 2 wave 2)
Worktree: A:\Project\openfo3-s2-w15 (branch port/s2-w15), base 525ac36.
Commit: **1f3aced** (local only, no push). NO builds/tests run (stacked
HEAD verifies as one batch, per brief).
Files: crates/fo3_gamebryo_core/src/extra_data.rs (+1,412 lines) and
crates/fo3_gamebryo_core/Cargo.toml (new `fo3_esm = { path = "../fo3_esm" }`
dependency — acyclic: fo3_esm has no path dependencies; needed so the
TESFile chunk load can bind to `fo3_esm::form_runtime::TesFile`. NOTE:
form_runtime.rs itself lands from the w14 TESCORE lane at integration;
the NIOBJECTNET extra_data.rs module collision is untouched, as briefed).

## Method note (type bytes)
The first lane deferred the comparator rows because the classes' type
bytes are installed by ctors outside ledger-S001's trace set. Resolved
here from the binary (arbiter): each comparator VA occurs exactly once
in .rdata (its vtable slot 1); the ctor that installs that vtable writes
the type byte at +4 immediately before the vtable store. objdump
disassembly of every ctor is the evidence (method + spot excerpts in
step2-scratch-bsextradata2/: vtable-hits.json, vtable-refs.json,
type-bytes.json). All values cross-check against independent canon
sites (save/load switch traces, the X*** chunk tags, setter traces).

## Implemented — comparators (20 rows, all of remainder items 2+3)
Type byte / class / compared field (canon trace), port disposition:
- 0x07 CellMusicType (i32 @+0x0C) — NEW class ExtraCellMusicType.
- 0x81 CellAcousticSpace (handle) — already modelled as ExtraDataValue81;
  canon field compare = existing arm.
- 0x08 CellClimate (form handle) — NEW class ExtraCellClimate.
- 0x59 CellImageSpace (form handle) — NEW class ExtraCellImageSpace.
- 0x8C CellImpactSwap (data object) — already modelled as
  ExtraDataValue8C (handle); arm now implements the canon branch shape
  (both null → equal, one null → differ, both non-null → the impact
  data's own deep comparison in canon; handle inequality in this
  model — see gaps).
- 0x03 (auditor's "Extra1173", i32/handle @+0x0C) — NEW class
  ExtraDataValue03.
- 0x0F value-memcmp row 0041cbb0 — this is the starting-position
  class: canon memcmps the 0x18-byte rotation+position payload =
  the port's existing full-payload compare on ExtraStartingPosition.
  No code change needed; row closed by identification.
- 0x0E Action (u8 action byte @+0x0C) — already modelled as
  ExtraIntValue0E; arm changed to compare only the action byte, and
  the struct gained the canon trailing field at +0x10 (consulted by
  the action setter). NOTE: canon ctor also installs default action
  byte 1 at construction; the port struct default remains 0 — ctor
  row, flagged for the verification lane.
- 0x20 OriginalReference (i32) — already modelled as ExtraDataValue20;
  canon field compare = existing arm.
- 0x26 Uses (u8) — already modelled as ExtraByteValue26; existing arm.
- 0x27 TimeLeft (f32) — already modelled as ExtraFloatValue27; existing arm.
- 0x28 Charge (f32) — NEW class ExtraCharge (type 0x28 was unmodelled).
- 0x30 Scale (f32) — already modelled as ExtraHealth (f32 field
  compare = canon Scale body). MISLABEL: binary proves type 0x30 is
  the scale class (ctor + the save-load case 0x30 reads a scale
  value); the port's "ExtraHealth" name/health field should be
  renamed by a naming lane — not renamed here (no-build lane,
  cross-references in generated getters).
- 0x4A HotKey (u8) — already modelled as ExtraByteValue4A; existing arm.
- 0x3F Poison (form handle; canon body performs NO base-comparison
  call) — NEW class ExtraPoison.
- 0x44 XTarget (form handle; no base call) — already modelled as
  ExtraDataValue44; existing arm.
- 0x67 EmittanceSource (form handle; no base call) — already modelled
  as ExtraDataValue67; existing arm.
- 0x74 EncounterZone (form handle) — already modelled as
  ExtraDataValue74; existing arm.
- 0x14 RagDollData (data object) — NEW class ExtraRagDollData, with
  `is_not_equal_with` taking the owning system's deep comparison
  (canon branch shape exact); the enum arm uses the null branches +
  handle inequality (see gaps).
- 0x85 LitWaterRefs (reference list) — NEW class ExtraLitWaterRefs;
  comparator = count compare, then every reference of the other
  entry must be present in this entry's list (canon iteration order
  preserved).

Related discovery (not a remainder row): the second health-percentage
class at type 0x7A (comparator 0041d3b0, f32 compare) was also
unmodelled; added as ExtraHealthPerc because the TESFile load's XHLP
case dispatches to its setter. Also discovered: comparator 0041d350
(type 0x25) is the class the first lane modelled as
ExtraHealthPercentage — consistent; no change.

## Implemented — setter / accessor rows (remainder item 4, the subset
## whose targets are list-owned scalars/handles)
From ledger-S001 traces (+ledger-G011 for 0040b330 / 00411080 /
00412380), each following its trace exactly (write-or-create,
remove-on-sentinel, replace-by-remove-then-add shapes):
0040ff30 ownership, 0040fff0 global, 004100b0 rank, 00410b60 action
(with the +0x10-field removal branch), 00410170 count (0/1 removes),
00410cc0 health-perc 0x7A (1.0 removes), 0040b330 charge,
0040b3d0 poison, 00410980 seed byte 0x31 (255 removes; NEW class
ExtraByteValue31), 00411170 music type (0 removes), 00411340 acoustic
space (its trace's class name is a decompiler mislabel — it operates
on type 0x81), 00411420 cell climate, 00411500 cell image space,
0040c710 type-0x03 value, 0040c390 position 0x13 (NEW class
ExtraDataValue13), 0040c440 + 0040c590 enable-parent ref/flags 0x37
(NEW class ExtraEnableParentRef), 0040c800 value 0x3B, 0040c910 value
0x51, 0040d040 value 0x3C, 0040d150 value 0x1E (4 removes),
0040d6d0 x-target, 0040d7c0 encounter zone, 0040d8b0 emittance source,
0040d9a0 value 0x63, 0040da90 value 0x62 (null removes),
0040e420 nav-mesh portal (create-only), 004134a0 ignored-by-sandbox,
00417370 lit-water add/remove, 0040fda0 teleport-data replace,
0040aae0 + 0040fe60 map-marker get/set (NEW class ExtraMapMarkerData
0x2C), 00411080 region-list set (NEW class ExtraRegionList 0x04,
handle model), 00412380 occlusion-plane set (NEW class
ExtraOcclusionPlane 0x71), 0040cd80 primitive add (NEW class
ExtraPrimitive 0x6B; appends unconditionally), 0040cdf0 patrol-data
getter, 00411ca0 patrol replace-set (NEW class ExtraPatrolRefData
0x6F), 00411d10 value 0x76 replace-set (NEW class), 00411e00 portal
replace-set (NEW class ExtraPortalRefData 0x77), 00411e70 room-data
replace-set (NEW ExtraRoomData 0x7B + RoomData struct), 004121e0
value 0x72 replace-set (NEW class).
Already implemented by lane 1 and reused, not duplicated: 0040b160
(0x25 float set = set_health_percentage), 0040b200 (uses =
set_byte_value_26), 0040b290 (time-left = set_float_value_27),
0040db80/0040dc20 (radius/radiation), 0040aa30 (timed value),
0040aac0 (teleport get), 0040afc0 (lock set), 0040b7a0
(package-start-location set), 0040e630 (ammo set).

## Implemented — TESFile chunk load (remainder item 1, one body)
0041b640 `ExtraDataList::load_from_tes_file(&mut TesFile,
owner_base_is_door: bool)` bound to fo3_esm::form_runtime::TesFile
(chunk_type / chunk_size / endian_swap fields, read_chunk_data for
chunk payloads). 43 of 61 chunk cases implemented: XACT, XOWN, XGLB,
XRNK, XHLT, XHLP, XUSE, XTIM, XCNT, XAMC, XAMT, XCHG, XPSN, XLOC
(lock bytes: only the key word swaps, then the loaded flag bit is
set — LockData word mapping documented in code), XRDO (timed value,
four-word swap via new TimedValueData::swap_words = canon swap body
00409db0), XSED (4-byte vs 1-byte forms), XCMT, XCET (read &
discard), XCMO, XCAS, XCCM, XCIM, XCWT, XPSL (first four words swap;
heading word unswapped, per canon), XLOD, XESP, XRTM, XLKR, XMRC,
XTRG, XEZN, XEMI, XMBR, XLCM, XPCI (consume only), XNDP, XRDS,
XRAD, XLTW (door-base gate preserved: chunk not read), XPTL (read &
discard), XPRD (patrol value word held as the patrol payload),
XTRI, XIBS.
Canon citations: f3_decomp src/f3staging/f3blk_00400000_o2.cpp
(0041b640 body, LockData/RadioData layouts at lines 34328/34350,
FlagOwner flag-set body), ledger-S001.tsv row 0x0041b640,
form_runtime.rs TesFile surface (TESCORE lane, commit 138b8f0).

## Gaps remaining (precise)
1. Save-stream bodies — collaborator is the save-game stream, NOT
   the TESFile layer, so per the brief they are left: 00412920
   (list save through the save stream's write/write-form-id calls),
   00414660 (list load from the save stream, version-gated cases),
   00415080 (save-stream write with the per-type save-flag table),
   00417a10 (load-buffer load), 00419d30 (post-load fixup stream).
   All five need the fo3_save stream surface (position/bookmark,
   write, read, read-form-id, version, flag set) as a port API first.
2. 00415ff0 owner resolution — collaborator is the form-resolution
   layer (form-id file-index remap + lookup-by-id + per-type form
   casts + entry removal on failure). form_runtime provides
   lookup-by-id but not the remap or the typed-cast/removal
   semantics; left rather than invented.
3. TESFile load cases left (payload built by an external system):
   XTEL (teleport data's own TESFile load method lives in the
   0x00422xxx canon unit), XMRK (map-marker data's own load method,
   same unit), XCLR (region-manager lookup + region-list object),
   XRGD (ragdoll data stream load, physics), XAPD/XAPR/XACR
   (package-data entry: the port's type 0x53 class is payload-less
   and cannot hold canon's flags + package-ref list), XDCR
   (teleport-data sub-object method), XMBO (multi-bound data load,
   0x00422xxx unit), XNVP (nav-mesh door data build), XPWR (the
   type 0x66 entry-flag list: port's 0x66 class is a plain value),
   XPRM (primitive factory), XOCP (occlusion-plane construction),
   XRMR (per-item double-read pattern needs a within-chunk cursor;
   form_runtime reads whole chunks), XORD/XPOD (16-byte / 8-byte
   data objects exceed the port's single-handle payload model),
   XPPA (script data load).
4. Deep comparisons: ImpactSwap (0x8C) and RagDollData (0x14)
   comparators delegate in canon to the held data object's own
   comparison (impact data / physics ragdoll). The enum arms
   implement the canon null branches exactly and handle inequality
   otherwise; RagDollData additionally exposes the exact-shape
   `is_not_equal_with` for when those systems land.
5. XESP byte-swap: the enable-parent data's own swap method is not
   trace-proven; the load case swaps both words (assumption flagged
   for the verification lane).
6. XAMC: canon forwards through the ammo setter with the held ammo
   form; the port's set_ammo also writes the form (same value) and
   keeps its both-non-zero guard — behaviour matches for non-zero
   counts; a zero count is a no-op in the port where canon's setter
   body (0040e630) should be re-checked by the verification lane.
7. Remainder item 4 rows not taken: accessors whose payloads are
   external objects with no port model (package/patrol/topic object
   internals beyond the replace-set rows above, animation/Havok blob
   object methods, script object methods, map-marker/teleport data
   object methods, the 0x41faa0 best-item map body, the type 0x5E
   get-or-create 0040e480 + its ctor 0041f8f0 — the EmptyPair payload
   has no port model yet).
8. Naming debt for the naming lane: port "ExtraHealth" @0x30 is
   canon's scale class; port "ExtraIntValue0E" is canon's action
   class; port "ExtraDataValue81" is the acoustic-space class;
   "ExtraDataValue20/26/27/44/67/74" are the original-reference /
   uses / time-left / x-target / emittance-source / encounter-zone
   classes. Not renamed here (generated cross-references, no-build
   lane).

Scratch: ~/workspace/openfallout3/step2-scratch-bsextradata2/
(extra_data.rs as committed, Cargo.toml, target-rows.txt,
setter-rows.txt, vtable/type-byte evidence JSON).
