# S2-RA-GEN-S001-GC — Independent re-audit (READ-ONLY) — COMPLETE

Lane: S2-RA-GEN-S001-GC. 2026-12-05. VM-side, read-only: no code changes, no ledger edits, no PC builds.
Subject: commit 7319068 on branch port/s2-w27 (parent 291d55f, confirmed via PC SSH git log/rev-parse),
file crates/fo3_gamebryo_core/src/extra_data.rs (+319, pure addition — diff vs parent blob shows 319 added / 0 removed lines).

## Identity proofs
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 = cca1519163124089e768cfe336c416a5 — MATCHES brief.
- extra_data.rs at 7319068: git blob SHA-1 = **e34b7b7428539c51fb6bd89b3796acd6aae3afa7**
  (from PC `git rev-parse 7319068:crates/fo3_gamebryo_core/src/extra_data.rs`; the audited local copy
  hashes to the identical blob SHA-1 — identity proven, CRLF/LF moot since raw==LF-normalized hash).
- Ledger: all 42 (line, VA) pairs verified against audit/chunks/ledger-S001.tsv — every row's line carries
  its VA and verdict 関数がない未実装.

## Method
Own capstone disassembly of all 42 bodies from the real exe (scratch audit.py/audit.json/check.py),
own RTTI COL resolution (vtable−4 → COL → type descriptor at COL+12 → name at TD+8) for ALL 42 rows
(requirement was a sample of ≥10 — exceeded), port-code read of the +319 diff, slice-1/2 table overlap
cross-check, test read, naming grep over the committed file's new sections.

## D1 confirmation (stated once for the set)
CONFIRMED on all 42: **no body contains any call instruction** (each body is exactly 7 instructions:
mov eax,ecx / xor-or-arg-load / type-byte store / next store / vtable store / payload store / ret).
The ledger traces' "base ctor" (e.g. L215 trace's `Base_004091b0()`) is the inline store sequence itself.
No canon body touches any list head — no registration side effect in canon, and none in the port
(constructors delegate to `BsExtraData::new(data_type, payload_dwords)`, which sets exactly
data_type / next: None / payload_dwords — the struct has no vtable field, no other writes).

## Element verification (all 42)
Every body element-by-element: `mov eax,ecx` (returns this); type byte imm at [eax+4] == impl-status byte;
next=0 at [eax+8] (via zeroed ecx in G-C1, imm 0 in G-C2); vtable imm at [eax+0]; payload at [eax+0xC]
(G-C1: ecx=0 after xor; G-C2: ecx=[esp+4]); ret form: G-C1 plain `ret` (C3), G-C2 `ret 4` (C2 04 00) —
cluster assignment correct on every row, no swap. 42 type bytes unique; 42 vtables unique; 42 RTTI
kind names unique. My per-row vtable/RTTI/cluster all match the impl lane's derive.json exactly.

## RTTI sample (all 42 done; spanning both clusters, excerpt)
G-C1: L224 ExtraCellImpactSwap(140), L226 ExtraCellWaterType(3), L675 ExtraStartingWorldOrCell(73),
L749 ExtraAshPileRef(137), L785 ExtraTalkingActor(85).
G-C2: L215 ExtraRegionList(4), L218 ExtraCellAcousticSpace(129), L698 ExtraRank(35),
L728 ExtraReferencePointer(28), L773 ExtraHeadingTarget(70).
No row's vtable was marked unusual by the lane; none found unusual by me (all COLs well-formed).
Consistency: for types overlapping slice-1 ACCESSOR_TABLE (29 of the 42 types, e.g. 16,41,43,21,33,63,70,73,3,137)
and slice-2 ENTRY/REMOVE_TABLEs (85,77,16,41,43,21,33,63,66,61), every table in the module is keyed by
the same type byte with type-numbered accessor names — same byte = same kind everywhere; no ctor byte
collides with a different kind's accessor (canon lookup itself is by the +4 type byte, and the 42
(type, vtable, RTTI-kind) triples are pairwise distinct).

## Port constructors
42 `new_for_type_<T>` fns (grep count 42 in committed file, 0 in parent): 22 no-arg → `Self::new(T, vec![0])`,
20 one-arg → `Self::new(T, vec![payload])`. Each stores exactly the audited elements, nothing else.

## Tests (4 new, in the +319)
ctor_tables_cover_every_row (22/20 lengths + cross-table type uniqueness);
every_noarg_ctor_builds_zeroed_entry (all 22: type, payload_dword(0xc)==0, next none);
every_arg_ctor_stores_its_argument (all 20: 0xDEADBEEF stored verbatim, 0→0, next none);
constructed_entries_are_found_by_lookup (all 42 lookup round-trip with payload assert).
Sensitivity: swapped payload source fails test 3; nonzero no-arg payload fails test 2; wrong type byte
fails all. Ret-form / base-call are exe-side elements proven by disassembly above; in the port they are
represented by fn arity (fn() vs fn(u32)) bound into the two typed tables, so a cluster swap is a
compile/table-type error, not a runtime assertion — NON-BLOCKING seam, named: the Rust model has no
stack to corrupt, and the canon-side ret forms were verified byte-exactly (C3 vs C2 04 00) on all 42.

## Naming grep (new sections)
No FUN_ / DAT_ / Cls_ / GlobalObjectO2 anywhere in the committed file; no canon VAs (no 6+ hex-digit
0x literals; vtable addresses absent) in code/comments/tests of the new sections. Only hex literals are
test sentinels 0xDEAD_BEEF / 0x1234_5678.

## Per-row verdicts — 42/42 PASS
G-C1 (22) PASS: L224 0x00409390 t140 ExtraCellImpactSwap; L226 0x00409420 t3 ExtraCellWaterType;
L228 0x00409490 t9 ExtraProcessMiddleLow; L229 0x004094b0 t5 ExtraSeenData; L232 0x00409550 t11 ExtraDetachTime;
L675 0x0041cc80 t73 ExtraStartingWorldOrCell; L735 0x0041db20 t20 ExtraRagDollData; L737 0x0041dbb0 t116 ExtraEncounterZone;
L739 0x0041dc20 t18 ExtraUsedMarkers; L740 0x0041dc40 t130 ExtraReservedMarkers; L745 0x0041dd60 t59 ExtraRandomTeleportMarker;
L747 0x0041ddc0 t81 ExtraLinkedRef; L749 0x0041de20 t137 ExtraAshPileRef; L750 0x0041de40 t60 ExtraMerchantContainer;
L761 0x0041e120 t68 ExtraXTarget; L763 0x0041e180 t103 ExtraEmittanceSource; L765 0x0041e1e0 t99 ExtraMultiBoundRef;
L767 0x0041e240 t98 ExtraMultiBoundData; L769 0x0041e2a0 t57 ExtraItemDropper; L770 0x0041e2c0 t66 ExtraSavedAnimation;
L771 0x0041e2e0 t61 ExtraSavedHavokData; L785 0x0041e740 t85 ExtraTalkingActor.
G-C2 (20) PASS: L215 0x004091b0 t4 ExtraRegionList; L216 0x004091d0 t7 ExtraCellMusicType;
L218 0x00409240 t129 ExtraCellAcousticSpace; L220 0x004092b0 t8 ExtraCellClimate; L222 0x00409320 t89 ExtraCellImageSpace;
L672 0x0041cb70 t16 ExtraAnim; L676 0x0041cca0 t41 ExtraLight; L685 0x0041cf30 t43 ExtraTeleport;
L687 0x0041cfb0 t44 ExtraMapMarker; L691 0x0041d0a0 t21 ExtraContainerChanges; L692 0x0041d0c0 t32 ExtraOriginalReference;
L694 0x0041d130 t33 ExtraOwnership; L696 0x0041d1a0 t34 ExtraGlobal; L698 0x0041d210 t35 ExtraRank;
L721 0x0041d710 t77 ExtraInfoGeneralTopic; L728 0x0041d990 t28 ExtraReferencePointer; L731 0x0041da20 t26 ExtraTresPassPackage;
L734 0x0041db00 t12 ExtraPersistentCell; L756 0x0041df60 t63 ExtraPoison; L773 0x0041e310 t70 ExtraHeadingTarget.

## Verdict: PASS 42 / FAIL 0. D1 confirmed for the set. One NON-BLOCKING seam (ret-form test
representation, above). Gate cleared for the flip batch on these 42 rows.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-s001-gc/ (audit.py, audit.json, audit.log, check.py, added.txt, full.diff, extra_data_committed.rs, extra_data_parent.rs).
