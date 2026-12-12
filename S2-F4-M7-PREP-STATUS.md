# S2-F4-M7-PREP — STATUS: DONE (VM-only binary identification prep)

Lane: VM-only prep for F4 slice M7 (5 runtime dtors). No impl, no ledger edits.
Exe verified: p12-3-scratch/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 ✓.
Deliverable: step2-scratch-f4-m7-prep/SPEC.md (disasm/ + units_lookup.txt in scratch).

## Headline results
- Census: slice-table (file,line,VA) triples CORRECT for all 5; all verdict 関数がない未実装.
  G072:222 00ac54f0 BSStripPSysData (79B) / G345:160 00837e80 NiTimeController (49B) /
  G059:2 0084c290 NiSkinInstance (112B) / G349:318 00952240 bhkConvexListShape (98B) /
  G027:189 0094d410 bhkMoppBvTreeShape (98B). All identities RTTI-proven from own reset tables.
- G345 ruling: repair-round-2 NO-ACTION covered LEDGER TEXT ONLY (the f6 _ReadWriteBarrier
  element left byte-identical under RP-12 name-only). No barrier instruction exists in the
  row-VA body (compiler intrinsic, no observable effect) → impl has no barrier step; slice unblocked.
- G059: NO port code exists. M5-IDENT's "implemented" meant "in the family-#4 slice set"
  (the set now renumbered M7 — IDENT itself flagged the collision). Ledger 未実装, parse struct
  only (skin.rs:148 at tip). Element comparison owes the ENTIRE body.
- bhk pair vs R4: the claimed counter-hook difference DOES NOT EXIST in form — both bodies are
  instruction-identical in shape to the R4 set (reset → 0x8f7ef0 → plain sub [counter],1 → base
  call, SEH-framed). Real differences: (1) their bases ARE flipped R4 rows (0x90c430=R4-03,
  0x910d50=R4-06) already implemented in fo3_nif bhk_runtime_dtors.rs; (2) they missed
  repair-round-4's trace cleanup (G349 f6 counter DAT_01268f74 is the sibling's — true VA
  0x1169268; f6's unk08() doesn't exist, body calls 0x8f7ef0 directly); (3) counter cluster
  0x1169xxx (G027 true 0x1169204). Extents 0x14 both.
- Placement at tip w89@c4ebfdd: Ni rows → fo3_gamebryo_core ni_runtime_dtors.rs (M5 precedent;
  none of the 3 exists yet); bhk pair → fo3_nif bhk_runtime_dtors.rs as two thin destroys on the
  existing shared shape (bases + 0x8f7ef0 model + counter helper already there). Parse structs untouched.
- Placement traps pinned: G072 count loaded BEFORE reset, per-entry NiFree UNGATED (null still
  called), zero-store after each NiFree, array NiFree unconditional, no zero to +0x7c. G059 +0x14
  loaded before reset; purge (global 0x108f048, vtable+0x104) AFTER NiFree, BEFORE decrefs;
  decref order +0x0c → +0x08; no zero stores anywhere in the Ni dtors. Extents: 0x90/0x34/0x34/0x14/0x14.
- UB carve-out: none. Misclassification: none. Ruling requests: none blocking; proposed
  ledger-trace repairs E-M7-1/E-M7-2 for the repair queue (SPEC §1).
- Test estimate: ≈ +21 (G072 +5, G345 +4, G059 +6, bhk +3 each).
