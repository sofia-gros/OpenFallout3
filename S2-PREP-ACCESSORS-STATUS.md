# S2-PREP-ACCESSORS STATUS
Scope: READ-ONLY prep, VM-side. Design generation plan for single-load/const-return accessor family, 303 STAGING rows only (binary-verified). 306 TWIN rows excluded/blocked (trap T1).
Stage: init - status created, reading inputs
Inputs: FAMILY-CENSUS-2.md, sweep_sigret.json, ledgers audit/chunks/ledger-*.tsv, VM exe playercam-work/Fallout3.exe, GEN-THUNK PREP-REPORT.md model
Deliverable: step2-scratch-prep-accessors/PREP-REPORT.md
No code, no ledger edits, no PC access.
Stage: inputs read - census 609 definition not directly separable in sweep_sigret.json (n==2 gives 661); reconstructing staging separation from ledgers+exe, documenting method
Stage: reconstruction decided - census 609/303 not separable from saved sweep under any natural definition tried (S-ledger n2=215, staging-file n2=426, plain-ret load/const set=596/S199); defining universe myself: live-ledger work rows, SIG;RET trace class, fresh detailed capstone sweep, 2-insn load/const skeleton, staging = canon file under src/f3staging/ or src/staging/
Stage: running fresh sweep + trace cross-check
Stage: universe reconstructed - primary = 272 VA-consistent staging rows (embedded FUN_ addr == VA column; all 137 embedded!=VA staging rows lie in twin-mapped ledgers G344-G351). Census 303 not reproducible under any saved-data definition; discrepancy will be decomposed in report.
Stage: fixing cross-check imm bug, final sweep + grouping/slices
Stage: analysis complete - primary 272 rows, MATCH 77 / PARTIAL 195 / MISMATCH 0 in primary; 5 MISMATCH defects all in twin-mapped rows outside primary
Stage: writing PREP-REPORT.md
Stage: DONE - PREP-REPORT.md written (272-row universe, appendix table 272 rows, 0 primary MISMATCH, 6 ledger defects enumerated)
