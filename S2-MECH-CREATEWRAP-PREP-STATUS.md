# S2-MECH-CREATEWRAP-PREP — STATUS (FINISHER-READY)
Lane S2-MECH-CREATEWRAP-PREP (VM only, analysis/spec only, no ledger edits, no PC touched).
DELIVERABLE: ~/workspace/openfallout3/step2-scratch-mech-createwrap-prep/SPEC.md (+ traces.tsv, disasm_rows.json/txt, seam_targets.json/seam.txt, scripts).

## Reconciliation — exact
- CREATEWRAP21 36 + CREATEWRAP9 22 = **58/58 rows** in SPEC §4 tables + traces.tsv (59 lines incl. header).
- Ledger re-verified VA-anchored: 58/58 still 関数がない未実装, zero drift. Exe MD5 cca1519163124089e768cfe336c416a5 ✓.
- Bodies re-disassembled: 58/58 match census skeletons (36×21 insns, 22×9 insns), 0 per-row deviations within each subfamily.

## Key findings
- SEAM CORRECTION: the universal seam is NOT a ctor — it is allocator **0x89eb90**, first call in 58/58 rows, itself ONE work row (ledger-G345:329). Foundation slice CW-FOUND = **+1 row** (APPEND precedent was +2). One foundation slice covers all 58.
- Per-class ctors are distinct (22 for CREATEWRAP9; 13 base ctors for CREATEWRAP21) and NOT uniformly work rows: counterexamples named in SPEC §1 (0x8459f0 合格; 0x8d1190 現代化層).
- CREATEWRAP21 is clone/copy semantics (base ctor + derived vtable store + CopyMembers finish), not plain create — SPEC §3.2.
- Tier A identity recount: 27/58 (47%), consistent with census 39–45% band; all other rows grounded by canon file + size + vtable/ctor target. Ungrounded rows: NONE.

## Slice plan (SPEC §6–7)
CW-FOUND (+1 outside family, ~6 tests) → CW-9 (22 rows, ~66 tests), CW-21A (20 rows), CW-21B (16 rows) (~144 tests for the 36). Total ≈216 tests, all independent-literal pins.
## Cannot-implement
None intrinsically. Under strict pairing: 1 ready / 12 held-on-現代化層-callee / 45 held-on-work-callee = 58 ✓ (SPEC §8, blockers named per row). Under the recommended seam design: 58/58 implementable after CW-FOUND.
