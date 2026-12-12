# S2-F4-NEXT-PREP STATUS — IN PROGRESS (VM read-only identification)

Lane: S2-F4-NEXT-PREP, 2026-12-06. Read-only: no code edits, no ledger edits, no builds.
Scratch: ~/workspace/openfallout3/step2-scratch-f4-next-prep/
Exe: p12-3-scratch/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (matches M5–M7 preps).

## Stage 1 — remaining-row reconstruction (DONE)
Method: full 303-row F4 set from step2-scratch-f4-census/all_rows.json (22 F4-1a + 21 F4-1b + 260 census);
current verdict for every row re-measured in ONE pass by `grep -n '^<VA>\t'` on the current
ledgers (ROW-REFERENCE GATE; first pass with unanchored grep produced false PASS hits from
trace text and was discarded). Script + result: scratch/reconstruct.py, reconstructed.json.

Result: 303 = 23 flipped 合格 (19 MODEL-PARTIAL + 4 F4-1B) + 1 KEYING-DEFECT row reclassified
データ差異 (ledger-G302.tsv:9, VA "-") + 279 still 関数がない未実装.
Remaining MODEL-PARTIAL 5 = exactly the M7 five (impl landed, batch flip pending) → consumed, excluded.
Group census of the 279 still-open rows is in the SPEC (scratch/SPEC.md, to be written stage 3).

## Stage 2 — Ni*/BS* remainder identification (IN PROGRESS)
Ni*/BS* remainder (owner Ni/BS/bhk/hk*, excluding NiTMap group and M7 five): 56 rows.
Per-row: units.json size/symbol + own objdump disassembly + RTTI reset-table walk.

## Stage 3 — SPEC (pending)

## Stage 2/3 — DONE
SPEC: ~/workspace/openfallout3/step2-scratch-f4-next-prep/SPEC.md
- Ni*/BS* remainder = 56 rows exactly (all disassembled by this lane; RTTI-walked).
- Slice N1 (READY, dispatch first): 7 bhk shared-shape rows — 6×98B (reset → 0x8f7ef0 → counter dec → base)
  + bhkExtendedMeshShape; true counters measured (incl. bhkGenericConstraint 0x11697b4, ledger trace has
  sibling's DAT_01268f80 = flag F-2). Placement fo3_nif/bhk_runtime_dtors.rs; tests ≈ +23.
- Slice N2 (READY): 13 small Ni/BS/hk dtors incl. NiRefObject keystone 00825830; tests ≈ +43.
- Remaining 36 catalogued with grades (35 B, 1 C). Flags F-1..F-5 for coordinator (BSPortal units ??0
  label + RefPtr trace mismatch; two sibling-trace defects; hkpRagdollConstraintData garbled trace;
  00ad3ea0 is NOT NiRefObject dtor — unidentified derived class, 5 checked-decref members).
- Group census (§1 of SPEC) reproduces brief's numbers: ListBox 15, NiTMap 6, Tile 5, LockFree 4,
  SettingT 3, BSTempEffect 3, BST 3, BSScrapArray 3, gated 68, keying 13+1 reclassified.
