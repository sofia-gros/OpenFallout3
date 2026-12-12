# S2-REPAIR-ROUND4-APPLY — STATUS: COMPLETE

Lane: S2-REPAIR-ROUND4-APPLY (VM ledger-repair). Date: 2026-12-06.
Applied repair round 4 exactly per S2-REPAIR-ROUND4-PREP-STATUS.md.
Coordinator ruling followed: f3 = `src/bshavok/bhk<class-lowercase>_o2_variant.cpp` per-class (no shared unit file substituted).

## Edits applied: 13 / 13, skipped: 0
- ledger-G051.tsv (12 rows): FNR 81 (008f73e0 bhkShape), 98 (008fd900 bhkTransformShape), 104 (0090c430 bhkConvexShape), 113 (0090e490 bhkSimpleShapePhantom), 116 (0090e9b0 bhkSphereShape), 120 (00910d50 bhkBvTreeShape), 126 (0091c110 bhkLimitedHingeConstraint), 132 (00945800 bhkCachingShapePhantom), 134 (00950100 bhkCylinderShape), 135 (00950910 bhkConvexVerticesShape), 136 (00951610 bhkConvexTransformShape), 137 (0096ab10 bhkShapeCollection). Each: f2 corrected, f3 → per-class bshavok path, f4 `none (modernization layer)` → `-`, f5 現代化層 → 関数がない未実装, f6 whole-trace replacement, f8 `[REPAIR ROUND-4: …]` append. f7 unchanged.
- ledger-G058.tsv (1 row): FNR 15 (009255d0 bhkRigidBodyT). f2/f3 corrected, f4 `-` unchanged by design, f5 reclassified, f6 whole-trace replacement, f8 append. f7 unchanged.
- All new f6/f8-append texts extracted programmatically from the prep record (no hand retyping). Before each edit the (file, FNR, VA) triple, f5==現代化層, current f2/f3/f4 and f8 verbatim were asserted; no mismatches.

## Backup
All 435 top-level ledger TSVs under audit/chunks/ copied BEFORE any edit to step2-scratch-repair-round4-apply/backup/ with SHA-256 manifest backup/backup-sha256.txt (435 entries, count verified against live tree). Apply script + result.json in step2-scratch-repair-round4-apply/.

## Diff audit: PASS
Changed set exactly {ledger-G051.tsv: 12 rows (FNR above), ledger-G058.tsv: 1 row (FNR 15)}. No other file changed. Line counts unchanged in both files; every changed row keeps exactly 8 fields.

## Census proof (own recount from raw per-item records, all 435 ledgers, FNR>1, field 5)
| class | before | after | delta |
|---|---|---|---|
| 現代化層 | 51,121 | 51,108 | −13 |
| 関数がない未実装 | 23,073 | 23,086 | +13 |
| 合格 | 5,795 | 5,795 | 0 |
| 関数あるが中身が違う | 654 | 654 | 0 |
| データ差異 | 286 | 286 | 0 |
| 移植側にのみ存在 | 238 | 238 | 0 |
| SPLIT-FOLDED | 226 | 226 | 0 |
| PASS | 19 | 19 | 0 |
| NOT-YET-READ | 4 | 4 | 0 |
| (no field 5) | 11 | 11 | 0 |
| TOTAL | 81,427 | 81,427 | 0 |

Deltas exactly as mandated. No restore needed.

## Post-checks: PASS
All 13 rows re-read from disk: f5 = 関数がない未実装, f2 = `??1<Class>@@UAE@XZ` per table, f6 and f8 (old text + append) character-for-character equal to the prep's proposed texts, f7 byte-identical to backup, G051 f4 == `-` on all 12, G058:15 f4 byte-identical to backup.
