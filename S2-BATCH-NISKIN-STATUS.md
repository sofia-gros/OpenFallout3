# S2-BATCH-NISKIN — PC snapshot verification + ledger flip

Subject: NiGeometry::GetViewerStrings, canon VA 0x0084ba30, ledger-G067
Impl commit: ee9355acdd1849dedcb0ccca750f4264b92667a8 on port/s2-w73
Expected snapshot tests: fo3_gamebryo_core 433 passed / 0 failed
FROM gate: total 合格 = 5,779 → TO: 5,780 (G067 +1)

## Stages
- [x] Pre-flip ledger count (total + G067) + row VA 0x0084ba30 field-5 check — **STOP CONDITION HIT**
- [ ] PC snapshot — NOT RUN (lane stopped at the field-5 gate before any PC work)
- [ ] Snapshot cargo test — NOT RUN
- [ ] Ledger flip — NOT DONE (gate failed)
- [ ] Snapshot cleanup — nothing to clean (snapshot never created)

## RESULT: STOPPED — brief gate mismatch on the target row's field 5

### What verified OK
- Total 合格 across audit/chunks/ledger-*.tsv (FNR>1, field 5 == 合格): **5,779** — matches the brief's FROM gate exactly.
- ledger-G067 合格 count (FROM): **164**.
- Row for canon VA 0x0084ba30 is unique: exactly 1 row in ledger-G067.tsv (line 389), and no other chunk ledger contains that VA.

### What failed the gate
- The brief requires the row's field 5 to currently read **関数があるが中身が違う** (differs-row) and says: if it reads anything else, STOP and report.
- Actual field 5 of the 0x0084ba30 row: **関数がない未実装** (function missing / unimplemented).
- Row as found (line 389): `0084ba30 | ?FUN_00a80e70@ViewerGeometry@@QAEXPAUViewerStrings@@@Z | src/gamebryo2.2/corelibs/nimain/nigeometry.cpp | - | 関数がない未実装 | SIG void ViewerGeometry::FUN_00a80e70(ViewerStrings* strings) (GetViewerStrings); … | no NiGeometry runtime class exists in the port … | whole function missing: no NiGeometry GetViewerStrings in the port`
- Note: the RA record (S2-RA-NISKIN-STATUS.md) also cites this row at ledger-G067.tsv:389 and gives PASS for commit ee9355a — the RA verdict itself is not in question here; only the brief's premise about the row's current classification differs from the ledger's actual state. The row was classified as a missing-function row, not a differs-row.

### Actions taken / not taken
- NO ledger edit made. NO snapshot created on the PC. NO cargo test run. Ledger totals unchanged (5,779 total / 164 G067).
- Coordinator decision needed: either (a) the brief's expected current value was wrong and the flip 関数がない未実装 → 合格 for this row is authorized as-is, or (b) a different row was intended. On re-dispatch with (a) confirmed, the snapshot proof (433 passed / 0 failed expected) still has to run before the flip.

## Log
- 2026-12-06 00:59 JST lane start. Status file created.
- 2026-12-06 ~01:00 JST pre-flip count: total 5,779 ✓, G067 164. Row VA check: field 5 = 関数がない未実装 ≠ brief's expected 関数があるが中身が違う → STOP per brief, no flip, no snapshot.
