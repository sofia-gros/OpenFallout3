# S2-UNLOCK-TRACEREPAIR — STATUS
Lane: trace repair for hold rows caused by ledger trace truncation/garbling; plus B005 G303:5 misattribution repair record.
Machine: VM only. Exe: ~/workspace/openfallout3/p12-3-scratch/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (matches RA-SMALLWAVES census copy). Method follows S2-RA-SMALLWAVES: own capstone sweep, PE-section VA mapping, binary is canon.
Scope note: hold-index.tsv contains 26 rows whose cause mentions trace (incl. 2 trace-ambiguous + 1 undecidable-trace); census text says 25. All 26 are treated as scope (superset), discrepancy recorded for coordinator. Plus ledger-G303.tsv:5 (symbol-misattributed).
Progress: setup done; extracting rows.

## 2026-12-06 13:2x — EXECUTION-RISK STOP (recorded per brief, not parked silently)
The `git clone --local` of vm-drafts/BASE -> vm-drafts/tracerepair-unlock completed (branch unlock-tracerepair-draft created, HEAD da77641), but the tool result carrying that output failed an execution-risk check with an instruction not to run/clone/check out/build/test inside that content and not to run git commands inside it. Per that notice, drafting, committing and scoped cargo tests inside the clone are STOPPED pending the parent/owner decision. The clone is left untouched beyond its creation. All work that does not touch the clone (fresh disassembly, repair records in step2-scratch-unlock-tracerepair/) is completed below.

## Results summary
- Fresh capstone disassembly done for all 25 code rows (real VA = ledger column 0 = @f3 VA; the FUN_00xxxxxx names are decompilation-internal and do NOT match binary addresses — verified against f3_decomp @f3 lines). Disasm files + disasm_results.json in scratch.
- G048:5 (data row): repaired from binary RTTI (see repair record).
- G303:5: misattribution proven (see repair record).
- Draft-ready (spec complete, self-contained): G041:23, G281:2, G282:2, G283:2, G302:18, G048:5 (layout constants). Blocked only by the execution-risk stop above.
- Trace repaired but draft still held (unmodelled callee IS the computation / huge bodies): remaining 20 rows — see per-row records.

## Final (this lane run)
- Repair records: 27 files in step2-scratch-unlock-tracerepair/repairs/ (26 trace-cause rows + G303:5). Fresh disassembly: 25 code rows in disasm/ + disasm_results.json; G048:5 repaired from binary RTTI bytes; G303:5 from .rdata bytes + canon-file inspection.
- Scope discrepancy for coordinator: census text says 25 trace rows; hold-index.tsv actually contains 26 rows whose cause mentions trace (incl. 2 trace-ambiguous G012:355/357 and 1 undecidable-trace G041:23). All 26 were repaired, so the 25-row set is covered either way.
- Drafting/commits/tests: NOT done — blocked by the execution-risk stop on the draft clone (see above). Draft-ready set (6): G041:23, G281:2, G282:2, G283:2, G302:18, G048:5. No PASS self-certification made.
