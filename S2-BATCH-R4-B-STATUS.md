# S2-BATCH-R4-B — PC snapshot-test + ledger-flip lane

- Lane: S2-BATCH-R4-B
- Commit under test: 81fcfab15eccf186d25486ab3f2466747ef2d754 on branch port/s2-w84 (PC A:\Project\openfo3-s2-w84), base e52a6b9
- Scope: snapshot fo3_nif test (expect 149/0), then flip 6 rows in ledger-G051.tsv if and only if snapshot passes exactly.
- Started: 2026-12-06 03:09 JST
- Status: COMPLETE — snapshot 149/0, 6 flips done, total 5,806.

## Proven base (not re-audited)
- fo3_nif bhk_runtime_dtors.rs +616/-0 append-only; six bhk derived-shape destroys + 19 tests
- Implementer PC run: fo3_nif 149/0 (baseline 130/0)
- RA (S2-RA-R4-B-STATUS.md): PASS x6 — G051:98,116,134,135,136,137. CK (S2-CK-R4-B-STATUS.md): PASS; blob 1355f83ecf120f9fa43091ea5c3aaeb3e7845fb3

## Pre-edit measurements (MATCH brief exactly)
- Cumulative 合格 (top-level audit/chunks/ledger-*.tsv, FNR>1, field5==合格): 5,800 ✓ (expected 5,800)
- ledger-G051 合格: 38 ✓ (expected 38)
- All 6 lines: field5=関数がない未実装 (FROM ✓), field1=canon VA as listed below, 8 fields each

## Snapshot result
- PC HEAD verified: 81fcfab15eccf186d25486ab3f2466747ef2d754 on port/s2-w84 ✓ (git -C rev-parse HEAD)
- git archive (zip) -> A:\Project\snap-r4b.zip (7,823,408 B); SHA-256 PC == VM: febd79ab5771633b23b6ee4d60c2f9fd6977b32a4952eeee41d7fbf6c9cb7886; scp down (options inline and quoted); extracted on VM under step2-scratch-batch-r4-b/tree (526 members); ALL mtimes reset to NOW
- bhk_runtime_dtors.rs blob: archive arrived CRLF (target file 1,221 CRLF; 462 files normalized whole-tree); LF-normalized git-blob SHA-1 == 1355f83ecf120f9fa43091ea5c3aaeb3e7845fb3 ✓ (expected)
- VM scoped test (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR inside scratch, toolchain 1.99.1 on PATH): **149 passed / 0 failed** — EXACT expected match; exit 0; genuine-compile evidence in test.log: `Compiling fo3_nif v0.1.0 (.../step2-scratch-batch-r4-b/tree/crates/fo3_nif)`; doc-tests 0/0
- Snapshot target dir deleted after run; PC archive A:\Project\snap-r4b.zip deleted (verified TAR_GONE)

## Flip result (byte-level, field 5 ONLY, python split/rejoin on \n and \t)
FROM re-verified immediately before edit on all 6 lines (field5 == 関数がない未実装, field1 == canon VA, 8 fields).
- ledger-G051.tsv line 98 (008fd900, bhkTransformShape): 関数がない未実装 → 合格
- ledger-G051.tsv line 116 (0090e9b0, bhkSphereShape): 関数がない未実装 → 合格
- ledger-G051.tsv line 134 (00950100, bhkCylinderShape): 関数がない未実装 → 合格
- ledger-G051.tsv line 135 (00950910, bhkConvexVerticesShape): 関数がない未実装 → 合格
- ledger-G051.tsv line 136 (00951610, bhkConvexTransformShape): 関数がない未実装 → 合格
- ledger-G051.tsv line 137 (0096ab10, bhkShapeCollection): 関数がない未実装 → 合格
- Line count (166 split segments) and field counts (8 each) unchanged; file bytes 170,894 → 170,786 (−108 = 6 × 18, exactly the FROM→TO byte-length delta).

## Post-flip recount
- ledger-G051 合格: **38 → 44** ✓
- Cumulative total: **5,800 → 5,806** (+6 exactly) ✓
