# S2-MECH-THUNKJMP-PREP — STATUS (design only, NO implementation) — COMPLETE

Lane: THUNK-JMP family (253 forwarding tail-jump thunks), PREP/design pass.
2026-12-06. Scratch: step2-scratch-mech-thunkjmp-prep/ (SPEC.md, extract.py,
targets.py, rows_disasm.json, targets.json, thunkjmp_rows.tsv,
adjacent_movimm.tsv). No ledger edits, no flips, STEP2-STATUS.md untouched.

## Headline dispositions (253/253 classified)
- IMPLEMENTABLE: 253 — slices TJ-1 plain-Gamebryo 79, TJ-2 plain-rest 73,
  TJ-3 adjustor 58, TJ-4 member 43; ~45 new tests (table-driven census per slice).
- 現代化層 CANDIDATES: 0 — no population row has the mov ecx,obj; jmp shape;
  NiSDM-accessor detector (sanity 3/3 on known G-C accessors) found 0/243
  targets calling helper 0x0089f820. Adjacent 4 movimm rows examined per-row
  in SPEC §3 / adjacent_movimm.tsv — all fail both criteria. Nothing to route
  to the repair pass from this family.
- HELD: 0 — every thunk's own trace (ecx transform + tail-jump target VA) is
  observable via SEAM-TJ-FORWARD regardless of target state (G-D lesson).
  Target classes: 合格 51 rows / work 138 / 現代化層 64 — none blocking.
  13 chain rows (target = another population row) compose at the seam.

## Verification performed
- Canon exe MD5 cca1519163124089e768cfe336c416a5 ✓ (p12-3-scratch/Fallout3.exe).
- Population reconstructed exactly: 152 plain + 58 adjustor + 43 member = 253.
  NUANCE: clean-set adjustors = 57; the 58th is S001-flagged ledger-S001
  line 577 VA 0x00408b40, counted in census §2's subtotal — included here,
  carve-out-ready in TJ-3.
- Binary re-disassembly at VA column (trap T1): shape match 253/253,
  0 mismatches; all targets/immediates from binary bytes only.
- Ledger field-5 re-verification (VA-anchored, both VA formats): 253/253
  found, ZERO drift — 251 関数がない未実装 + 2 関数あるが中身が違う
  (ledger-G072 lines 24/27, VAs 0x00865c00 / 0x00865d90, both plain).
- Targets: 243 distinct, all .text; 2 targets (0x0067f130, 0x00825830) have
  inconsistent verdicts across duplicate ledger rows — noted in SPEC, immaterial.

## Base recommendation
Post-INT-39 tip: int6 HEAD 6a0fa42 (port/int-20261205); implementation lane
confirms HEAD + precedent-crate test baseline at dispatch. Slices independent.

## Full row table
step2-scratch-mech-thunkjmp-prep/thunkjmp_rows.tsv (253 rows: ledger, line,
VA, shape, imm, target, target home verdict, file, symbol, class, slice);
per-row disassembly in rows_disasm.json.
