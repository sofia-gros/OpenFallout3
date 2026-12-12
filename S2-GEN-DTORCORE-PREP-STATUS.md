# S2-GEN-DTORCORE-PREP — Status

Lane: S2-GEN-DTORCORE-PREP (read-only prep, VM-side, NO code changes)
Target: GEN-FAMILIES-3 family #3 — smart-pointer-release destructor core
Started: 2026-12-05 21:54 JST

## Steps
- [x] Status file created (EARLY-STATUS RULE)
- [x] 1. Read FAMILY-CENSUS-3.md family-#3 section
- [x] 2. Row census from current chunk ledgers (~/workspace/openfallout3/audit/chunks/ledger-*.tsv)
- [x] 3. Skeleton proof: disassemble ≥6 representative rows from Fallout3.exe
- [x] 4. Owner identification (Improvement #28)
- [x] 5. Port placement survey (existing smart-pointer / GEN-THUNK / RTTI patterns)
- [x] 6. Generation + verification plan
- [x] 7. Final prep record written to scratch dir + report to parent

## Result (2026-12-05, DONE)
- Family is the BSSimpleArray<T,1024> dtor core (RTTI-proven), NOT a refcount family: no decrement/interlocked anywhere; release = null-test on buffer @+4 + call through VTBL+8 (= MemoryManager FreeBlockImp thunk 0x005bb6e0, same for all rows).
- Exact count: 103 ledger rows / 99 distinct functions (63 A + 33 B strict, all 未実装; +7 VA-offset rows of which 4 duplicate strict rows). Census 112 reconciled: 96 + 7 offset + 9 SEH-wrapped deviation rows (excluded, listed).
- Owners: 98/99 functions RTTI-identified (71 distinct element types strict); 1 UNIDENTIFIED (G041:245, true VA 0x00b09cb0, VTBL 0x00e967a8 has no COL).
- Uniformity: 96/96 strict rows identical on every element except VTBL/owner parameter.
- Deliverables: step2-scratch-gen-dtorcore-prep/PREP-REPORT.md + family_table.tsv (103 rows) + family_rows.json + proof_out.txt + scripts.
- Placement: fo3_gamebryo_core, new bs_simple_array_dtors registry pattern; 2 slices (50 + 49, 1 held unidentified); RA = independent full-element re-extraction; tripwire = fo3_gamebryo_core suite, baseline + exact delta.

## Notes
- Read-only lane: binary analysis + ledger work only. No code changes, no pushes.
- Scratch: ~/workspace/openfallout3/step2-scratch-gen-dtorcore-prep/
- Fallout3.exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe (expected MD5 cca1519163124089e768cfe336c416a5) — verify before use.
