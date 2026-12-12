# S2-F4-N3-PREP STATUS
Lane: S2-F4-N3-PREP — READ-ONLY design pass, VM only. No code/ledger edits, no builds.
Exe: Fallout3.exe v1.7.0.3 (p12-3-scratch copy, MD5 per NEXT-PREP cca1519163124089e768cfe336c416a5 — re-verify)
Started: 2026-12-06
Stages:
- [x] 1. Remaining-row census verified (36 R36 all 未実装, 20 N1/N2 all 合格, lines match SPEC) (ROW-REFERENCE GATE, anchored grep -n in same pass)
- [x] 2. Per-row disassembly + element-level design (36 rows, own objdump in scratch/disasm)
- [x] 3. F-4 vtable-slot search done (partial ID, extent conflict — see SPEC §7)
- [x] 4. Slice plan + readiness verdicts (6 slices READY, 1 row HELD)
- [x] 5. SPEC delivered: step2-scratch-f4-n3-prep/SPEC.md
Notes: binary governs over SPEC/ledger traces. Shared-helper offsets verified PER BODY.

## RESULT
- Census: 36/36 remaining rows verified 関数がない未実装; N1 7/7 + N2 13/13 verified 合格; physical lines == NEXT-PREP SPEC lines for 56/56.
- SPEC: ~/workspace/openfallout3/step2-scratch-f4-n3-prep/SPEC.md — element-level designs for all 36 rows, per-body shared-helper values, 6 slices READY (35 rows, ≈+157 tests), 1 row HELD.
- F-4 (00ad3ea0): vtable-slot search done — body in no vtable; sole caller = deleting wrapper 0xad4ff0 (extent 0x34) at slot 55 of vtable 0xe8fe10, whose own class (0x8c, "DistantLODShaderProperty" RTTI name) is layout-incompatible → class NOT proven; row HELD for a dedicated identification pass.
- New trace flags: F-N3-1..F-N3-9 (NiPathInterpolator/NiPathController traces wholly wrong; hkpSimpleConstraintContactMgr trace is a sibling body; BSPortalGraph trace a one-liner; others minor). Nothing reclassified.
Finished: 2026-12-06 JST
