# S2-IDENT-SHORT-REJ — STATUS (COMPLETE)
VM-side binary analysis only; no implementation, no PC, no ledger edits.
Exe: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 verified in-script (assert).
Scratch: ~/workspace/openfallout3/step2-scratch-ident-short-rej/ (ident.py, ident_table.tsv/.json, callees.tsv/.json)

## Reconciliation — exact, no discrepancy
312 ledger rows assembled = SHORT-1 8 (classified.json kind=reject) + SHORT-2 99 (slice 250 − status Implemented-151; status reject list parses to 64 no-vtable + 27 ambiguous-ICF + 8 special, matching the brief exactly) + SHORT-3 205 (rejects.md, all 205 lines parsed: EXCL-NAME 121 + EXCL-CLASS 62 + OUT-CALL 12 + OUT-BOUNDARY 8 + OUT-DUP 2).
311 distinct VAs: the only duplicate is VA 00c7e3b0, the documented OUT-DUP twin pair (ledger-G043.tsv:59, SHORT-3 #721/#722) — so 312 rows / 311 VAs reconciles exactly.

## Identification results (own vtable→COL→TD RTTI scan + CHD base resolution + E8 call-xref map + returned-address inspection, all 312 rows)
- IDENTIFIED 73 — unique defining owner proven by vtable/CHD (owner + vtable VA + slot recorded per row)
- PROBABLE 35 — vtable present in ≥2 RTTI classes, CHD defining-owner resolution empty/ambiguous; all candidate classes + slots recorded (SHORT-2's 27 ambiguous-ICF all land here, plus 8 SHORT-3)
- STILL-UNIDENTIFIED 204 — no .rdata vtable occurrence; evidence column records what exists (E8 xref counts/callers where present, returned .data table address inspection) and what is missing (no RTTI anchor; owner only a decomp stand-in in canon file)
Per slice: SHORT-1: 3 ID / 0 PROB / 5 STILL. SHORT-2: 8 ID / 27 PROB / 64 STILL (the 64 no-vtable stay unidentified — no new anchor found; the 8 special-shape rows: 8 identified by vtable where present is included in the 8 ID). SHORT-3: 62 ID / 8 PROB / 135 STILL.
Note: 62 SHORT-3 EXCL rows are now binary-grounded despite the canon-file exclusion — the binary vtable evidence the slices lacked/did not use. OUT-BOUNDARY/OUT-DUP rows keep their boundary problem regardless of owner ID (identification ≠ implementability).

## Largest newly-grounded groups (draft-slice candidates, from IDENTIFIED 73)
- Havok hk*/bhk* owners: 57 of 73 — mostly singletons per class; largest single owner .?AVhkpPairwiseCollisionFilter@@ ×4, then hkStdioStreamWriter ×2, hkpDefaultToiResourceMgr ×2. As one Havok-const/field-getter slice this is the big block (VA range ~0095b0e0–0097xxxx plus scattered).
- Gamebryo Ni*: 6 (NiGeometryData, NiTriBasedGeomData, NiDX9Renderer, NiCullingProcess + others)
- AI Process family: 2 (MiddleHighProcess ×2) + game classes: Script, MagicCaster, PlayerCharacter, SpectatorPackage (1 each)
- PROBABLE pool for a follow-up CHD/callsite pass: Process-family ICF folds dominate (MiddleHigh/High/MiddleLow/LowProcess, PlayerCharacter, BSMultiBoundCapsule, Magic*Projectile classes recur).

## Callees (SHORT-1 8 + SHORT-3 OUT-CALL 12 rows; 20 rows, 13 distinct targets) — full table in callees.tsv
None of the callees is itself one of the 312 reject VAs (is_ledger_row_va=false for all; ledger-row check was against the 312-VA set + FUNCTION-INVENTORY).
- Already-classified modernization-layer (inventory state 現代化層): 0x00b275f0 (particleshader.cpp; row 00b28170), 0x00401010 (rows 00c28bc0/00c28d10/00c6b540), 0x0089ec10 NiMemObject variant (row 00c5e830)
- Inventory work rows, state 関数がない未実装 (separate ledger work, not modelled yet): 0x008b64c0 NiFloatInterpolator (004c3910), 0x005187a0 (00518a70), 0x00619750 (0051e270), 0x00491eb0 (0052e4e0), 0x006194f0 (0052e620), 0x006aff40 (006b0130), 0x00bd6800 (7 SHORT-3 rows 00bcf720–00bcf840, all calling the same SEH-prologue function)
- Not in inventory at all: 0x00619ed0 (005224d0; body reads global 0x1075b24 then tail-jmps 0x61eb70 — internal helper/thunk-like, no inventory entry) and the SHORT-1 indirect row 006e4030: call dword ptr [0x00d9b10c], slot's static content 0x00b447da does not decode as a clean function entry — runtime pointer target NOT grounded (row itself is IDENTIFIED as NiCullingProcess, vtable slot 19).

## Method note / honesty
First pass had a classification bug (substring match on "NiRTTI" in a negative evidence string created 23 false IDENTIFIED); caught on sample verification, fixed, rerun — final counts above are from the corrected run. Sample IDENTIFIED rows were spot-verified against raw vtable/COL bytes (e.g. 0097a2b0 → bhkPositionConstraintMotor vtable 0xe7cebc slot 4; its returned 0x11692c4 is a .data float table, not a NiRTTI object).
