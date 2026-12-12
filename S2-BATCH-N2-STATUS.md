# S2-BATCH-N2 STATUS

Lane: S2-BATCH-N2 — snapshot-test N2 final tip 83c95e9, flip 13 ledger rows to 合格.
Started: 2026-12-06 ~04:36 JST.

## Stages
- [x] Status file created
- [x] Snapshot: PC HEAD=83c95e9ee2dae5d97f978eba6fa0032d4151d62b clean; archive SHA-256 PC==VM==a0c269b51605ab5046cc2be990be8169d5965bb29bb867a47198b109e9d7abea, size 16414720 both sides
- [x] Extract (462 files) + mtimes reset to now; blobs MATCH: ni_runtime_dtors.rs 16fa02b81d6cc7f16cbaa027243881961ba3ad9f, bhk_runtime_dtors.rs 61c44c7fac83b0ebcb2f7a2cb5125ee26c111686
- [x] Tests under flock (CARGO_BUILD_JOBS=2, private target in scratch): fo3_gamebryo_core 529 passed / 0 failed, fo3_nif 180 passed / 0 failed, exit 0 (test.log kept in scratch)
- [x] Unproven-marker gate: PASS for all 13 rows. Only notes present are the three adjudicated non-blocking classes (hkpGenericConstraintData null element untestable-in-principle; NiOBBNode/NiFile load-before-store orderings; hkpGenericConstraintData store-vs-count-read order non-observable). No other markers in S2-RA-N2 / S2-RA-N2-2 / STEP2-STATUS 04:47-05:06 entries.
- [x] FROM counts (own measurement): G345=4, G061=92, G075=0, G012=0, G352=0, G022=12, G351=0, G266=0, G265=0; census pre-count=5829. All 13 rows pre-verified at briefed line numbers: field1==VA, field5==関数がない未実装.
- [x] Flips: 13/13 rows flipped, each re-verified at edit time (field1==VA, field5==関数がない未実装 → 合格 only). Backups: 9 ledgers as *.bak-batch-n2. Deltas: G345 4→7 (+3), G061 92→95 (+3), G075 0→1, G012 0→1, G352 0→1, G022 12→13, G351 0→1, G266 0→1, G265 0→1.
- [x] Census recount over all 435 ledgers = 5,842 exactly (pre-count 5,829 + 13). Diff audit PASS: exactly 13 changed lines total, 1 per flipped row, only field 5 differs, all other 7 fields byte-identical, line counts unchanged.
- [x] Cleanup: snapshot tree/ and target/ removed; archive + test.log + flip/diff-audit scripts kept in scratch.

## RESULT: PASS — BATCH-N2 landed, +13 → 5,842.
Finished: 2026-12-06 JST.
