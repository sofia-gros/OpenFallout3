# S2-GEN-FAMILIES-2 — STATUS

Lane: S2-GEN-FAMILIES-2 (VM-side READ-ONLY census, Improvement #27)
Started: 2026-12-05 14:39 JST
Scope: re-census ALL remaining ledgers (rows not 合格, not 現代化層); per-family counts reproduced by a second method; generatable fraction measured by capstone sweep of the real exe; ranked table + denominator reconciliation. NO code changes, NO ledger edits, NOTHING flipped.

## Verified at start
- Exe MD5: cca1519163124089e768cfe336c416a5 ✓ (matches brief) — ~/workspace/openfallout3/playercam-work/Fallout3.exe

## Progress
- [x] STATUS written (early-status rule)
- [x] Ledger inventory + denominator computed (435 top-level ledgers canonical; legacy/+merged/ excluded as stale copies)
- [x] GEN-FAMILIES-1 remainder families (#4,#6,#7,#8,#9,#10,#11,#12) re-counted + reproduced (awk second method)
- [x] New-family scan (NiObject shapes, accessors, Havok registration, f3blk_00400000 block, S025 neighbourhood)
- [x] Generatable-fraction sweeps (capstone) for all candidate families
- [x] FAMILY-CENSUS-2.md written + final report

## Headline results
- Denominator: remaining 25,960 (work subset 25,187); 合格 4,442 exact match to brief.
- Top targets: f005_0 219/219 binary-verified; S001 ExtraData getters ~76; single-load/const accessors 303 (staging half).
- NOT REPRODUCED: RTTI accessors from exe (twin VA mis-map, trap T1), scalar-deleting headline (~6 strict of 45), S052 non-RTTI (32/33 VAs in .rsrc).
- DONE confirmed: f004_0 (0 remain), NiRTTI (only 39 GAP remain). Load/SaveBinary: 19 bespoke residuals.
