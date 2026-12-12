# OpenFallout3 — P12-4 Phase 12-D: Save-format semantics tail — STATUS

Lane: `port/p12-save-tail` in `A:\Project\openfo3-p12-save` (local clone of
port/main @ 710d30f). Local commits only, NO push. Started 2026-12-04 (JST).

Standing rules in force:
- Canon = original binary (Ghidra project `fallout3`, save producers/consumers
  FUN_0044f3e0 lineage) + the 10 real saves (READ-ONLY originals at
  C:\Users\metal\OneDrive\<ドキュメント>\My Games\Fallout3\Saves\ — never
  written; work on copies only).
- NO self-interpretation: field meanings come from producer/consumer tracing
  in the binary, never from plausible naming.
- f3_decomp = read-only cross-check reference only; the binary wins.
- Owner pre-authorization: git, cargo builds/tests, and edits in this
  project's own worktrees on the PC proceed without stopping. Runtime flags
  on the project's own output are noted here and work CONTINUES.
- V4(b) (port-written save loading in the ORIGINAL game) is OWNER-GATED and
  is NOT part of this lane.

## Work areas (from PHASE12-PLAN.md §12-D)

1. QUST payload f32 section (changeFlags &0x4) — semantics unmodelled.
2. QUST payload pairs section (changeFlags &0x20000000) — semantics
   unmodelled (keys look like stage indices — a hypothesis to prove or
   discard from the binary, NOT a naming to adopt).
3. Global-data payloads (types 0..11 + 1000) — opaque preserved bytes today.
4. Non-QUST change payloads (REFR/ACHR/CELL/actor/process families,
   ExtraDataList per-type payloads, created/moved-ref initial-data blocks).
5. The ×4 count-field mechanism — empirically exact on 1,848/1,848 QUST
   payloads, used as an integrity check, not yet explained from the binary.

## Analysis findings (evidence-first; implementation blocked on the clone, see Log)

### Global-data payloads — dispatch FULLY pinned (FUN_006d1c50 save / FUN_006d2100 load / FUN_006d1320 FinishLoad)

Entry framing (FUN_006d1dc0/FUN_006d2370): per type, handler writes into a
fresh BGSSaveGameBuffer, flushed as [u32 type][u32 len][section buffer].
Per-type producer/consumer pairs and grammars (Ghidra batch
p12save-decompile-1.txt):

- type 0 — FUN_0048c4b0/FUN_0048c520: [u32 count = 0x1A][26 × u32], each
  value = *(entry+4) of the 26-slot pointer table DAT_0106f2f8 (0 if null);
  load stores back into *(entry+4) for non-null entries (count read only
  when buffer version > 10). Grammar MODELLED; the table's subsystem
  identity is the one open sub-question (xref probe on DAT_0106f2f8 TBD).
- type 1 — FUN_006d13c0/FUN_006d1490: player/world position state:
  [u32 current worldspace-related value *(DataHandler DAT_0106cdcc+0x194)
  written raw][formID via FUN_006e17e0 of FUN_00b35640(0) result]
  [u32 grid X][u32 grid Y] (from DAT_0107a0d8+0x24/+0x28)
  [formID of player parent cell (FUN_004e8880() else *(Player+0x3C))]
  [12 bytes: player position floats *(Player+0x2C/+0x30/+0x34)]
  [tail via FUN_00657ca0/FUN_00657d50 — sub-serializer, TBD decompile].
  Load side confirms: resolves TESWorldSpace + cell, teleports player.
- type 2 — FUN_00436420/FUN_00437650 (f3 symbol: TESGridOwner):
  [u32 count][count × (formID TESActorBase, u16)]
  [u32 N][N × N × formID] (square grid; load applies FUN_006cf040 +
  vtable+0x128 for created forms). Grammar MODELLED from the load side;
  save side skim + grid semantics naming TBD.
- type 3 — FUN_006d1a30/FUN_006d1e80: **TESGlobal values** (this is where
  GLOB values live): patched-count list over DataHandler's TESGlobal list
  (DAT_0106cdcc+0xAC); per global with form-flag bit 6 clear:
  [formID][u32 value bits at TESGlobal+0x24]. Load mirrors (RTTI TESGlobal
  confirmed). MODELLED.
- type 4 — FUN_0078da50/FUN_007916d0: [u32 @+0x154][u32 @+0x158 (load:
  only if buffer version > 0x11)][u32 @+0x10358][u32 @+0x1035C]
  [5 × patched-count lists of entries via FUN_007ea260/FUN_007ea710,
  entry objects 0x3C bytes (ctor FUN_007ea570)]. Grammar MODELLED except
  the per-entry sub-grammar (FUN_007ea260/007ea710 TBD) and the owning
  object's identity (offsets to +0x1035C — large singleton, TBD).
- type 5 — FUN_007a7a50/FUN_007a8900: [u32 @this+0x34]
  [patched-count list of (u32, u32) entries from the array at this+4
  (count = u16 at this+0xA), each entry also passed to FUN_007a0e40]
  [patched-count list of formIDs via iterator FUN_007a7320];
  load allocates 0x15C-byte objects (FUN_007a19a0) keyed by (index u32,
  u32). Grammar MODELLED except FUN_007a0e40 sub-write and owner identity.
- type 6 — FUN_0061a210/FUN_0061a350 (f3 source: fallout/interface/
  interface.cpp — interface state): [u32][u8][u8][u8][f32][f32]
  [u32 len][len bytes string ≤100]. Load mirrors with version gate
  (>0xB → counted string, else FUN_006e07a0 string read). MODELLED.
- type 7 — FUN_006d1ae0/FUN_006d1870: **active TESImageSpaceModifier
  instances**: patched-count list over DAT_0107a0d8+0x6C; per instance:
  [u32 instance key @inst+0xC][f32 = _DAT_01070bfc − *(inst+0x14)
  (time value, sign-transformed)][formID of IMAD @inst+0x1C]. Load:
  count-prefixed; f32 read only if buffer version > 0xD; instance found/
  created by FUN_004c2700(imadForm, key, 0), restores
  *(inst+0x14) = _DAT_0106caf8 − f32. MODELLED.
- type 8 — FUN_0043c230 (singleton getter) + FUN_0057aeb0/FUN_0057e480:
  **Sky state**: [4 × formID, all TESWeather on load: obj+0x10/+0x14/
  +0x18/+0x1C][11 × u32 fields at +0xEC,+0xF0,+0xF4,+0x118 (bit-3 merge
  on load),+0x110,+0xB4,+0xB8,+0xBC,+0xE4,+0xE8,+0xF8; load version gate:
  buffer < 0x12 reads +0xB4/+0xB8 as a single u32 into +0xBC].
  MODELLED (field offsets pinned; per-field sky semantics follow the
  port's Phase 10b Sky field naming where it exists).
- type 9 — FUN_005a1d10/FUN_005a2080: [u32 DAT_01073dec]
  [patched-count list of entries via FUN_005a1c50/FUN_005a1f60,
  entry objects 0x1C bytes (ctor FUN_005a1d70)]. Grammar pending the
  per-entry pair decompile (batch 3).
- type 10 — FUN_006c13c0/FUN_006c2ed0: [u32][u8][string (SaveString)]
  [patched-count list A: formID + 4 × u8 @entry+0x1C..0x1F (0x20-byte
  entries)] [patched-count list B: formID + FUN_006c1230/FUN_006c1800
  sub-entry (0x24-byte entries)] [2 × formID: *(listA head+0x1C),
  *(listB head+0x1C) — TESBoundObject on load] [patched-count list C:
  formIDs only; load gated on buffer version > 9]. Grammar MODELLED
  except the list-B sub-entry (batch 3) and owner identity.
- type 11 — FUN_006bd7b0/FUN_006bd7d0: [formID] — a single TESSound
  (DAT_01079048). MODELLED.
- type 1000 — FUN_0078c030 is a 3-byte no-op: the handler writes nothing,
  so the entry is [u32 1000][u32 len = 0] — an empty payload BY
  CONSTRUCTION in this build. MODELLED (verify len == 0 on all 10 real
  saves in the finisher's differential run).

Count-prefix mechanism in global payloads: FUN_006e16c0 reserves the
count slot, FUN_006e16e0 backpatches it — **CORRECTED by batch 3 (see
Final verdicts): the backpatched value uses the tagged variable-length
encoding of §1 of the findings file (value<<2 | width-tag), NOT a plain
u32. The "×4" byte counts in QUST payloads are the same encoding's
small-count case — one mechanism, both layers.**

### Initial-data blocks (created/moved refs) — writer FUN_006d36e0 + classifier FUN_006d3250

Classifier (form, formType, changeFlags) → kind:
- FUN_004e68c0(formType) == 0 (non-reference type) and formType == 0x39
  and changeFlags bit30: bit29 → kind 1; else kind = (~bit28 & 1) | 2
  (bit28 clear → 3, set → 2).
- Reference types: FUN_0043be40(baseForm) != 0 (created form) → kind 5;
  changeFlags bit3 → kind 6 (moved); changeFlags & 6 → kind 4; else 0.
Layouts (buffer written via FUN_006e1830):
- kind 1 (8 B): [u24-ish remapped cell formID pieces via FUN_006cdf40 of
  *(obj+0xC) — obj from FUN_004d3780][u8 FUN_004d3430][u8 FUN_004d3450]
  [u32 FUN_004d34e0] — field-exact split TBD from f3 source.
- kind 2 (10 B): same family, different arrangement (TBD f3 source).
- kind 3 (4 B): [u32 FUN_004d34e0()].
- kind 4 (27 B): [u24 save-namespace formID of parent cell *(cell+0xC)]
  [u32 ref+0x2C][3 × f32 position @ref+0x20..][3 × f32 rotation] — exact
  field interleave TBD from f3 source (Ghidra packing is lossy here).
- kind 5 (31 B, created ref): kind-4 core with position from the ref's
  vtable+500 getter (3 × f32), plus [u8 flags @27: bit0 = 1, bit1 =
  FUN_004eb8f0(), bit2 = vtable+0xFC() && *(ref+0x79)] and a second cell
  formID (FUN_0040d2d0 override when vtable+0x100() && flags bit 0x12).
  Written immediately inside the case (FUN_006e1830(...,0x1F,0)).
- kind 6 (34 B, moved ref): kind-5 core + editor-location fallback
  (vtable+0x138 GetEditorPosition → cell formID + 2 × u16 packed
  coordinates (ROUND(f) >> 0xC)).
Load side: FUN_006cf4b0 + FUN_006d3ad0 consume kinds 5/6 (validated:
  "CELLS: Worldspace or Cell %08X could not be found while loading a
  %s reference" — created/moved wording matches the classifier).

### ExtraDataList payloads — FUN_00412920 save (load FUN_00414660 TBD)

Framing: [u16 entryCount — backpatched; counts only entries actually
written] per written entry [u8 extraType][payload]. Types with save
code (RTTI-proven class names):
- 0x0C ExtraPersistentCell: [formID] (only if owner vtable+0x100())
- 0x18 ExtraPackageStartLocation: [formID of location ref][12 B raw
  @+0x10][4 B raw @+0x1C]
- 0x19 ExtraPackage: [formID package][4 B @+0x10][formID of form @+0x14
  (0 if null)][u8 @+0x18][u8 @+0x19] (+ version > 0x3F && created
  package: [u8 @package+0x20] + virtual call)
- 0x1B ExtraRunOncePacks: [u16 count][per: formID + u8 @pack+4]
- 0x1D ExtraFollower: [u16 count][per: formID]
- 0x1F: type byte only, no payload
- 0x2A: only if changeFlags &0x1000: [u8 @obj+0][formID][u8 @obj+8]
- 0x2B ExtraTeleport: only if changeFlags &0x20000: FUN_00423be0()
  sub-serialization (TBD)
- 0x39 ExtraItemDropper: [formID]
- 0x41 ExtraLastFinishedSequence: only if &0x10000000: [u8 len][bytes]
- 0x46 ExtraHeadingTarget: [formID]
- 0x4D ExtraInfoGeneralTopic: only if topic non-null: FUN_006c7fc0()
  sub-serialization (TBD)
- 0x4E ExtraHasNoRumors: [u8 @+0xC]
Types not in the switch are silently skipped on save (and the loader
errors on unknown types per FORMAT.md — asymmetry noted).

### QUST &0x4 / &0x20000000 / ×4 — investigation state

(SUPERSEDED by the Final verdicts above — all three are SOLVED; this
section is kept as the mid-lane snapshot.)

- TESQuest::SaveGame FUN_0055cd10 + GetSaveSize FUN_0055cc00 +
  LoadGame FUN_0055cfa0 contain NO &0x4 and NO &0x20000000 branches
  (Ghidra + byte-matching f3_decomp source agree). TESForm::SaveGame
  FUN_004553f0 writes only the &0x1 u32 at form+8 (loader masks bits:
  REFR 0x912860, others 0x40000C20).
- XREFS: FUN_0055cc00/0055cd10/0055cfa0 are referenced ONLY from three
  consecutive DATA slots at 0x00de53b4/0x00de53bc/0x00de53c4 (a vtable;
  8-byte stride — one slot between each pair). The change-record writer
  FUN_006ce8a0 calls the form's vtable+0x54 (SaveGame) and vtable+0x80
  (flags query) — vtable dump in flight to determine whether +0x54 IS
  FUN_0055cd10 for TESQuest and what +0x80 returns.
- QuestData (f3 TESQuest.h/QuestData.h, offsets match the binary):
  TESQuest+0x3C QuestData { u8 flags @+0x3C, u8 priority @+0x3D,
  f32 fQuestDelayTime @+0x40 }; stages list @+0x44; objectives list
  (BGSQuestObjective) @+0x4C. The &0x4 f32's only float candidate in
  the quest object is fQuestDelayTime @+0x40; the pairs' only
  (index, small-value) candidate is the objectives list @+0x4C. Both
  remain HYPOTHESES until the actual writer is found — NOT adopted.

## Final verdicts (2026-12-04, analysis complete)

Full grammars with VA citations: `phase6-notes/p12save-findings.md`
(batches: p12save-decompile-1/2/3.txt in the same directory).

- **Area 5 — ×4 count mechanism: MODELLED (SOLVED).** BGSSaveGameBuffer
  counts are a tagged variable-length encoding, stored = (value<<2) |
  width-tag: <0x40 → 1 byte; <0x4000 → u16 |1; <0x40000000 → u32 |2.
  Writer FUN_006e16c0 (placeholder) + FUN_006e16e0 (backpatch) +
  FUN_006e18e0 (immediate); reader FUN_006e08a0. Ghidra batch 3 exact,
  f3 byte-matching source identical, and it explains the save-verify
  lane's empirical "u8 = 4×N" exactly. (The 0x7C byte after every
  field in file payloads is a genuine separator of the file framing —
  buffer↔file reconciliation in findings §7, resolved 2026-12-04
  during implementation prep: the two grammars are the same field
  stream; semantics attach to the existing spacer-framed parser.)
- **Area 1 — QUST f32 section: MODELLED (SOLVED).** The production
  change-record path does NOT use the Phase 6 virtuals (FUN_0055cd10
  family = vtable +0x58/+0x60/+0x50 of TESQuest vtable 0x00de5364). The
  writer FUN_006ce8a0 dispatches vtable **+0x54** (TESQuest:
  FUN_0055d4a0) / loader vtable **+0x5C** (FUN_0055d690), with +0x80
  (FUN_0055c790) clearing flag 0x40000000 when the quest has no script
  locals. In FUN_0055d4a0: &0x4 writes the 4 bytes @TESQuest+0x40 =
  **QuestData.fQuestDelayTime**; consumer FUN_0055d690 reads it back to
  the same offset. Ghidra batch 2 + f3 agree on every offset. (The
  earlier hypothesis is now PROVEN, not adopted from naming: offsets
  come from the producer/consumer pair.)
- **Area 2 — QUST pairs section: MODELLED (SOLVED).** &0x20000000 in
  FUN_0055d4a0: tagged count; per objective in the list @TESQuest+0x4C
  whose @+0x20 field is non-zero: [u32 @obj+0x04][u32 @obj+0x20].
  FUN_0055d690 matches objectives on the +0x04 field and restores the
  +0x20 field. I.e. persisted BGSQuestObjective state (key field @+0x04,
  state field @+0x20; only non-zero states written). The "stage index"
  hypothesis is DISCARDED. Also solved en route: the &0x80000000 stage
  section (stage bytes @+0/+1; log-item byte @+0x64; optional u32 =
  first field of the item's Condition object @+0x68) and the script
  section (FUN_00518520/00518670; the trailing "reserved" u8 is the
  script on-load pending flag FUN_00518430(0,0x1000)).
- **Area 3 — global-data payloads: MODELLED with bounded sub-residues.**
  All 13 types' grammars pinned (findings §3). Complete: t2
  (TESGridOwner), t3 (TESGlobal values), t6 (interface state), t7
  (IMAD instances), t8 (Sky), t11 (TESSound), t1000 (empty by
  construction — FUN_0078c030 is a 3-byte no-op). Grammar-complete with
  named residues: t0 (owner identity of table DAT_0106f2f8), t1 (tail
  field roles, offsets proven), t4/t5/t9/t10 (owner identities; t5
  entry tail + SaveList wrapper; t10's FUN_006c7910).
- **Area 4 — non-QUST change payloads: framework MODELLED; per-class
  bodies RESIDUE (measured, bounded, named).** Modelled: the writer
  pipeline (FUN_006ce8a0 → header FUN_006e13b0 → +0x80 adjust →
  initial-data FUN_006d36e0 → +0x54 payload → flush FUN_006e1360);
  TESForm base pair (FUN_00454370/00454390); initial-data blocks kinds
  0–6 (classifier FUN_006d3250; exact kind 1/2/4 interleave = residue
  R7, decidable from f3's FUN_006d36e0); ExtraDataList — all 13 written
  types incl. ExtraTeleport (FUN_00423be0, Ghidra batch 2: [12 B]
  [12 B][target formID]) and ExtraInfoGeneralTopic (FUN_006c7fc0,
  MenuTopic). Residue R8: per-class vtable+0x54/+0x5C payload bodies
  for classes other than TESQuest — the surface is bounded to those
  pairs; the 10 real saves carry 6,387–11,917 change records per save;
  the port preserves these payloads opaquely and byte-identically
  today, so this residue does not affect the 10/10 guarantee.
- **Implementation + cargo test: UNBLOCKED 2026-12-04 14:11 JST.**
  The owner's blanket approval in the main chat (2026-12-04 13:39 JST,
  「そのまま進めて」) explicitly covers ALL Phase 12 lane clones under
  A:\Project\openfo3-p12-* (processing/building/testing/git) — relayed by
  the manager 14:11. The findings file §7 is the implementation
  checklist. (PC crashed/rebooted ~13:56–14:05 JST; clone state
  re-verified before resuming — see Log.)

## Log (continued)

- 2026-12-04 — TESQuest vtable dumped (0x00de5364, VtableDump.java):
  +0x54 = FUN_0055d4a0, +0x5C = FUN_0055d690, +0x80 = FUN_0055c790 —
  the production pair identified; Phase 6 had modelled the wrong
  virtuals (harmless: save-verify's empirical grammar matches the
  production pair exactly).
- 2026-12-04 — f3_decomp byte-matching sources read for the production
  pair, the ScriptLocals pair, the buffer trio, and all global-data
  sub-serializers (FUN_007ea260, FUN_007a0e40, FUN_0079e180,
  FUN_0079ed30, FUN_004c0f20, FUN_007b75a0/7650, FUN_005a1c50,
  FUN_0072b0b0, FUN_006c1230, FUN_006c6880, FUN_006c71a0, MenuTopic).
  One trap avoided: FUN_00423be0's f3 units.json entry is an FNV
  symbol — its F3 grammar came from Ghidra instead.
- 2026-12-04 — PC SSH outage (~13:52, exit 255 ×several) killed the
  first batch-4 run; re-run after recovery: batch 4 (12 fns) and
  batch 5 (11 fns) both completed and were fetched to phase6-notes/.
  Ghidra corroborates FUN_0055d4a0/0055d690/0055c790, FUN_006e16c0/
  006e16e0/006e08a0, FUN_00454370/00454390, FUN_00518520/00518670,
  FUN_00423be0, FUN_006c7fc0, FUN_005a1c50 — all identical to the f3
  readings. Analysis phase COMPLETE; lane now waits only on the
  owner's go-ahead for the clone to start implementation.
- 2026-12-04 14:11 — **RESUMED for implementation**: manager relayed
  the owner's blanket approval (main chat 2026-12-04 13:39,
  「そのまま進めて」) covering ALL A:\Project\openfo3-p12-* clones
  (processing/build/test/git). PC crashed/rebooted ~13:56–14:05.
  VM-side prep completed while reconnecting: **R7 RESOLVED** (f3
  FUN_006d36e0 field-exact layouts for initial-data kinds 1–6,
  findings §4 updated — incl. corrections: kind 5's second formID is
  the baseForm/leveled-base "bound" ID after the flags byte; kind 4 is
  pure RefLocData); **R9 cross-checked** (f3 FUN_00414660 mirrors the
  save switch; two version-gated subtleties recorded in findings §5:
  0x2A lock extra u32 for 0x15<=fileVersion<0x1A, 0x30 scale load-only).
  **CONNECTIVITY: the Tailscale tunnel proxy closes every CONNECT to
  100.72.9.100:22 with no response (raw probe 14:36) — the PC is not
  reachable from this VM despite the reboot; retries ongoing. Clone
  state re-verification (git status) is the first step once SSH is
  back, before any edit.**
- 2026-12-04 ~14:28 — Connectivity restored (single echo probe
  PC_ALIVE). **STAND-DOWN ordered by the manager at 14:28 JST before
  any clone-side command ran: the owner's PC is crashing under load
  (too many lanes building at once) — NO new PC-side cargo / build /
  test / Ghidra processes until the manager lifts it.** This lane
  complied immediately: nothing was started on the PC beyond the one
  echo probe.
  **EXACT STOP POINT: implementation has NOT begun. The clone
  A:\Project\openfo3-p12-save has not been touched by this lane at
  all (no git status check, no file reads, no edits, no builds).
  All deliverables so far are VM-side documents (findings + this
  status file).**
  **REMAINING (in order, all PC-side except doc updates):**
  1. git status / log verification of the clone (post-reboot state).
  2. Findings §8 step 2 — QUST field semantics in fo3_save
     (quest_delay_time rename, pairs → objectives, script on_load
     flag value-preserving), with unit tests.
  3. Findings §8 step 3 — global-data payload models under the §7
     spacer arbitration (t3/t6/t7/t8/t11/t1000 first; t1000 len==0
     assertion on all 10 saves).
  4. Findings §8 step 4 — initial-data blocks (§4 layouts) and
     ExtraDataList (§5, version gates arbitrated on real data).
  5. Gates: 10/10 real saves parse + byte-identical rewrite;
     semantic round-trips; full workspace cargo test green.
  6. Local commits on port/p12-save-tail (NO push); final verdicts
     in this file.
  Lane is idle-waiting for the manager's resume signal.

## Log

- 2026-12-04 — Lane started. Read PHASE12-PLAN.md §12-D,
  SAVE-VERIFY-STATUS.md (10/10 real saves parse + byte-identical rewrite;
  spacer grammar proven on 1,848/1,848 QUST payloads), PHASE6-STATUS.md.
- 2026-12-04 — Clone created on the PC: A:\Project\openfo3-p12-save @
  710d30f (port/main tip confirmed in the clone command's own output),
  branch port/p12-save-tail created, origin re-pointed to
  https://github.com/sofia-gros/OpenFallout3.git, git identity set.
  **The exec result carrying that git output then failed a runtime
  execution-risk check, and the system notice prohibits running / building
  / testing / git operations inside the flagged clone and names the owner's
  explicit go-ahead as the remedy.** Per the established pattern, this lane
  does NOT self-except: no code in the clone is built, tested, or operated
  on until the owner approves. Analysis work that does not touch the clone
  (existing phase6-notes decompiles, f3_decomp read-only text, Ghidra
  project `fallout3` on the original binary) proceeds now; implementation +
  cargo test in the clone are BLOCKED pending the owner's go-ahead naming
  A:\Project\openfo3-p12-save.
- 2026-12-04 ~14:40 — **LIGHT-MODE RESUME** (owner gaming; his
  conditions: coding + differential investigation OK, NO heavy tests
  or builds, PC must not be loaded, nothing on screen — all contact
  windowless via ssh-pc.sh; NO cargo, NO Ghidra this session).
  **Clone git state VERIFIED post-reboot (reads only): clean working
  tree, HEAD 710d30f (port/main tip), branch port/p12-save-tail —
  nothing lost in the crash.** CORRECTION to the resume brief: it
  described QUST &0x4 / &0x20000000 as "still undetermined" — that is
  superseded by this lane's own Final verdicts above: BOTH ARE SOLVED
  from the production producer/consumer pair (FUN_0055d4a0 /
  FUN_0055d690; findings §2). No flag question is open; step ③ of the
  brief is therefore discharged by the existing evidence, and
  implementation proceeds on the solved grammars. Working setup:
  fo3_save sources pulled to VM scratch
  ~/workspace/openfallout3/p12-4-work/fo3_save/ (edits made there,
  uploaded per finished piece); the 10 real saves re-staged on the PC
  with the save-verify lane's copy-saves.ps1 (SHA-256 MATCH ×10 —
  the earlier staging dir had been cleaned) and pulled to
  ~/workspace/openfallout3/p12-4-work/saves/ for VM-side differential
  arbitration per findings §7 (spacer-framed trial of the §3/§4
  grammars; exact consumption decides). Rename ripple enumerated:
  float_field / pairs / ScriptBlock uses exist ONLY inside fo3_save
  (payload.rs, state.rs, tests/roundtrip.rs) — no other crate
  references them (git grep over the clone).
- 2026-12-04 ~15:0x — **LIGHT-MODE IMPLEMENTATION DONE (code written +
  uploaded; NOT compiled — no cargo run under light-mode rules).**
  Clone working tree now carries the §8 implementation (git status:
  7 files modified, 3 new; SHA-256 of every uploaded file verified
  identical to the VM-reviewed copies). NO commits (unverified code
  is not committed, per brief).
  - §8.1 DONE: tagged-count codec implemented once in buffer.rs
    (encode_tagged_count / decode_tagged_count + LoadBuffer/
    SaveBuffer wrappers + boundary unit tests); payload.rs count()
    documented as its 1-byte case, restriction kept.
  - §8.2 DONE: payload.rs — float_field → quest_delay_time
    (fQuestDelayTime @+0x40); pairs → objectives
    (Vec<QuestObjectiveState{index @+0x04, state @+0x20}); script
    trailing byte → ScriptBlock.on_load (value preserved, the
    must-be-0 error DELETED; on_load_pending() added); script tail
    retyped Option<f64> (locals+0x10 pointee); log entry fields
    renamed to the proven semantics (log_byte @+0x64,
    has_condition, condition_word = Condition head word);
    stage byte2 documented as the @+0x01 byte; production-pair
    citations corrected (FUN_0055d4a0/0055d690, FUN_00518520/
    00518670). Unit tests extended (delay + objectives exact-byte
    round-trip; on_load=1 round-trip). state.rs + tests/roundtrip.rs
    updated to the new names; state.rs docs corrected (payload layer
    modelled; the +0x20 state word's bit semantics remain UNPROVEN
    and unmapped — recorded, not interpreted).
  - §8.3 DONE: new src/global_data.rs — typed models for t0, t1,
    t2, t3, t4, t6, t7, t8, t9, t11, t1000 (TypedGlobalData::decode
    returns None for t5/t10/unknown). All eleven were PROVEN by the
    VM probe first (see below). GlobalType1000::decode asserts
    len == 0. verify_real_saves.rs now also prints the t1000 byte
    total and a typed-decode census.
  - §8.4 DONE (model level): new src/initial_data.rs (kinds 1–6,
    classify_initial_data mirroring FUN_006d3250's inputs incl.
    caller-supplied base_is_created; decode validates the single
    spacer at the block length) and new src/extra_data.rs (all 13
    written types; standalone, NOT wired — extras' position inside
    per-class payloads is R8; 0x2A gate's version field UNDECIDED,
    recorded in the module doc).
  **PROBE VERDICTS (findings §9 has the full addendum):** global
  grammars consume exactly on 10/10 saves for every modelled type;
  t1000 len == 0 on 10/10; QUST re-parse 1,848/1,848 with the solved
  semantics (on_load = 0 in 1,818/1,818 script sections; pairs
  state == 0 in 0/530, values only {1,2,3}); initial-data framing
  CORRECTED by evidence — a block is ONE spacer field of the block
  size (CELL kind1 3,697/3,697, kind3 103/103; ref types classify
  by spacer position, zero unmatched except 40 created-form records
  where kind 5/6 are byte-ambiguous and the classifier's own
  created-flag input decides); 0x7F7FFFFF rotation-slot population
  measured (t59: 6,283; t60: 150; t58: 0 — preserved, uninterpreted).
  **GATE COMMANDS OWED (run in the clone when builds are allowed;
  none of this has been compiled yet):**
  1. `cargo test -p fo3_save` (unit tests incl. new buffer /
     payload / global_data / initial_data / extra_data suites +
     tests/roundtrip.rs).
  2. `cargo run -p fo3_save --example verify_real_saves -- A:\Project\openfo3-saveverify\staging`
     — expect per save: PARSE OK, ROUNDTRIP PASS (byte-identical),
     "type-1000 payload bytes total 0", "typed global-data:
     ok=11 unmodelled=2 fail=0"; 10/10 saves.
  3. `cargo test --workspace` (full suite green; the renames touch
     only fo3_save — git grep showed no other crate referencing
     them — but the full run is the proof).
  4. Local commits on port/p12-save-tail (themed: codec+QUST /
     global-data / initial+extra-data), NO push; then mark §8
     complete here with the test counts.
  Lane returns to idle-waiting for the build/test resume signal.
- 2026-12-04 ~18:3x — **HEAVY-MODE VERIFICATION FINISHER running**
  (build slot 1 of 2; P12-5 verification is the other lane).
  Clone state re-verified: HEAD 710d30f, branch port/p12-save-tail,
  working tree = exactly the §8 change set (7 modified + 3 new, all
  in crates/fo3_save). **Gate 1 DONE: `cargo test -p fo3_save` —
  27 unit + 5 roundtrip = 32 passed / 0 failed.** One failure on the
  first run, root-caused as a TEST FIXTURE typo, not a code defect:
  quest_block_roundtrip's expected byte literal for the delay field
  encoded 0.1f32 (CD CC CC 3D) while the struct value and the
  comment both say 0.05f32 (CD CC 4C 3D — verified arithmetically);
  the encoder output was correct. Fixture byte fixed 0xCC → 0x4C,
  uploaded, SHA-256 verified (60c50d55…), suite re-run green. No
  grammar semantics were touched. Gates 2–4 in progress.
- 2026-12-04 ~18:4x — **Gate 2 DONE: `verify_real_saves` against the
  staged copies (SHA-256-verified ×10) of the owner's real saves —
  10/10 saves PARSE OK and ROUNDTRIP PASS (byte-identical);
  per save: type-1000 payload bytes total 0; typed global-data
  ok=11 / unmodelled=2 / fail=0; quests decode-fail=0. Exactly the
  expected numbers on every save.** (Originals in the OneDrive
  folder were never touched — the run read only the staging
  copies.) Gate 3 (workspace test) running next.
- 2026-12-04 ~18:5x — **Gate 3 DONE: `cargo test --workspace` exit 0
  — 345 passed / 0 failed / 1 ignored across all suites** (incl.
  fo3_save 27+5, fo3_esm real-data suites, fo3_combat golden,
  fo3_ui golden formulas). **Gate 4 DONE: three themed local
  commits on port/p12-save-tail, NO push; working tree clean:**
  - `bab9d69` — tagged-count codec + QUST payload semantics
    (buffer.rs, payload.rs, state.rs, tests/roundtrip.rs)
  - `222c733` — typed global-data models + verify-example census
    (global_data.rs, lib.rs [global_data decl only at this
    commit], file.rs doc pointer, verify_real_saves.rs)
  - `da36f51` — initial-data kinds 1–6 + ExtraDataList models
    (initial_data.rs, extra_data.rs, lib.rs completed)
  Final tree hash-verified identical to the tested tree
  (lib.rs 424c340a…, payload.rs 60c50d55…). **§8 IMPLEMENTATION +
  ALL FOUR GATES COMPLETE.** Residues stand as recorded: R4/R5/R6
  (t5/t10 opaque), R8 (per-class payload bodies; extras unwired),
  the +0x20 state word's bit semantics unproven/unmapped, the
  0x2A gate version field undecided. V4(b) remains owner-gated
  and untouched.
