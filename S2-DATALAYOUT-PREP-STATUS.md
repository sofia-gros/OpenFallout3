# S2-DATALAYOUT-PREP — STATUS (finisher-ready)

Lane: S2-DATALAYOUT-PREP (VM only, PC untouched). Analysis/spec only — no implementation, no ledger edits.
Exe MD5 asserted: `cca1519163124089e768cfe336c416a5` ✓ (~/workspace/openfallout3/p12-3-scratch/Fallout3.exe).

## Deliverable
- SPEC: `~/workspace/openfallout3/step2-scratch-datalayout-prep/SPEC.md`
- Row dump (all 286, verbatim ledger fields): `step2-scratch-datalayout-prep/rows286.tsv`
- Group membership (machine-readable): `step2-scratch-datalayout-prep/final_groups.json` (generator: `final_groups.py`, re-runnable; first-pass classifier `classify.py`)

## Reconciliation — 286 / 286 ✓
Field-5 == データ差異 across all 435 `audit/chunks/ledger-*.tsv` = **286 rows** (281 with VA `-`, 5 with a data VA). All 286 assigned to exactly one group:

| Group | Rows | Kind |
|---|---:|---|
| DL-LAYOUT-NAMED | 44 | named class/struct layouts + 2 field-set rows (hkStepInfo, hkpSimulation) |
| DL-FILESCOPE-GENERIC | 88 | generic "(file-scope data: struct layouts / extern data)" rows, mostly Havok G166–G199 / G302–G312 + staging singleton globals G349:409 |
| DL-HAVOK-FILEDATA | 45 | `FILE-DATA <havok .cpp>` per-file layout/data rows (G259–G290) |
| DL-TABLE-NUM | 17 | numeric arrays addressed as `DAT_xxxxxxxx[N]` in the trace |
| DL-TABLE | 20 | other named tables (incl. collision-layer pair masks, TOI tables, pair-dispatch tables) |
| DL-CONST | 50 | scalar/shared constants + default-value data (incl. NiTransformInterpolator pose defaults, AFEventTriple zero datum) |
| DL-INI | 19 | 17 single INI-default rows (S028) + 2 registration-set rows (S025:820 140 registrations, G036:407 186 extern pairs) |
| DL-ENUM | 2 | AFFormType; Kind5ad750/Kind5adc80 |
| DL-STRING | 1 | FixedString bone-name globals (Bip01 family) |
| **Total** | **286** | |

Unlocatable rows: **0 outright**. 1 conditional class (see SPEC §4): generic file-scope rows whose trace lists only struct names/field counts — offsets must be recovered from the canon decomp file, falling back to .text ctor/accessor disassembly; no row may be dropped if that fails, it is escalated as named-held.

## Slice plan (SPEC §5)
DL-S1 INI (19) · DL-S2 CONST (50) · DL-S3 TABLE-NUM+TABLE+STRING+ENUM (40) · DL-S4 LAYOUT-NAMED (44) · DL-S5 HAVOK-FILEDATA (45) · DL-S6 FILESCOPE-GENERIC (88, split 3×~30 by ledger block). Expected yield ~200 flips (census-3 estimate), remainder held-named per group (modernisation-layer ABI layouts, Havok layouts superseded by the owner's modern-physics decision where behaviour is parameter-carried).

State: SPEC complete. No PC use. No ledger edits.
