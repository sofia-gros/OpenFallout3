# S2-INT-36 — GEN-ACC-6 integration into int6 (PC lane) — IN PROGRESS
Started: 2026-12-06 02:36 JST.
Source: 2060ec0 on port/s2-w51 (A:\Project\openfo3-s2-w51), base 2b5a302, 4 files +237/-0.
Target: A:\Project\openfo3-int6 @ ac24495 (port/int-20261205).
Rows: S006:340, G014:115, S020:401, G031:211, G349:398, G349:328 (already 合格; no ledger edits).
Recipe read: S2-M7-PREP-STATUS.md. Expect exactly one EOF add/add conflict in havok_accessors.rs, resolved by concatenation int6-first then w51 → 291 lines, byte-compare vs prep havok_resolved.rs (line endings normalized).
Status: COMPLETE — merge committed, full smoke green, all expectations met.

## Verification (private CARGO_TARGET_DIR=A:\tmp\int36-target)
Full workspace `cargo test --workspace` on merged tree: SMOKE_OK (exit 0). Per-crate totals (passed/failed) vs expectations:
| crate | result | expected |
|---|---|---|
| fo3_physics | 43/0 | 43 ✓ |
| fo3_combat | 115/0 | 115 ✓ |
| fo3_navigation | 4/0 | 4 ✓ |
| fo3_bsa | 8/0 | 8 ✓ |
| fo3_esm | 385/0 | 385 ✓ |
| fo3_gamebryo_core | 450/0 | 450 ✓ |
| fo3_nif | 118/0 | 118 ✓ |
| fo3_render | 73/0 | 73 ✓ |
| fo3_save | 23/0 | 23 ✓ |
| fo3_script | 42/0 | 42 ✓ |
| fo3_ui | 223/0 | 223 ✓ |
| fo3_vfs | 8/0 | 8 ✓ |
| fo3_viewer | 54/0 (53 unit, 1 ignored + 1 integration, from workspace log) | 54 ✓ |
(Per-crate re-run script hit a PowerShell NativeCommandError capture artifact on fo3_viewer only; the workspace log is authoritative for it. fo3_testbed: 0 tests, not in expectation set.)
Name check (physics/combat/navigation): baseline 157 names → post 162; MISSING=0; ADDED exactly the 5 acc6 tests; all 5 acc6 names present (acc6_hk_class_field, acc6_packfile_reader_fields, acc6_bhk_rigid_body_constant, acc6_explosion_field, acc6_water_filter_always_accepts).
- int6 HEAD verified ac24495b532fdc39639610b6811e0188226bea59, tracked tree clean (pre-existing untracked INT-31..35 scratch only).
- Baseline name list captured pre-merge (private target A:\tmp\int36-target): physics+combat+navigation = 157 names (=40+114+3).
- Merge of 2060ec0: exactly one conflicting file (havok_accessors.rs); other 3 files clean (fo3_combat/explosion.rs M, fo3_navigation/lib.rs M, path_accessors.rs A). NOTE: git rendered the single EOF add/add region as 3 adjacent conflict hunks (interleaved Default-impl boilerplate, as prep §2 described); no conflict anywhere else.
- Resolution: concatenation from git stages — ours (int6, 147 lines) + theirs lines 112-255 (w51 append, 144) = 291 lines. Byte-compare vs prep havok_resolved.rs (line endings normalized): EQUAL=True, SHA-256 both 4e2ac105a76f5f1fe69509a3a3cde515f9d3587837c629296dace23d5ae7919f (also equals the prep file's raw VM-side hash, i.e. both LF).
- Merge commit: e2193490c354894ecfacd7e328da870cbe3e8b8f (parents ac24495 + 2060ec0), diff vs int6 = 4 files +237/-0. No ledger touched. No push.
