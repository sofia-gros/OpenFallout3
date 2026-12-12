# S2-BATCH-R4-C — PC snapshot-test + ledger-flip lane

- Lane: S2-BATCH-R4-C
- Commit under test: d4a00257cdcef6ea4721014f7a76e64260677e58 on branch port/s2-w85 (PC A:\Project\openfo3-s2-w85), base 81fcfab
- Scope: snapshot fo3_nif test (expect 156/0), then flip 2 rows in ledger-G051.tsv if and only if snapshot passes exactly.
- Status: COMPLETE — snapshot 156/0, 2 flips done, total 5,808.

## Proven base (not re-audited)
- fo3_nif bhk_runtime_dtors.rs +332/-0 append-only; two phantom destroys + 7 tests
- Implementer PC run: fo3_nif 156/0 (baseline 149/0)
- RA (S2-RA-R4-C-STATUS.md): PASS x2 — bhkSimpleShapePhantom (reset 0xdce334, counter 0x10f32a0, base 0x90da10, extent 0x18), bhkCachingShapePhantom (reset 0xe3314c, counter 0x1169150, base 0x90da10, extent 0x18). CK (S2-CK-R4-C-STATUS.md): PASS; blob 85cf032e6982fa913bf2a3397517f298b0e9a7c0

## Pre-edit measurements (MATCH brief exactly)
- Cumulative 合格 (top-level audit/chunks/ledger-*.tsv, FNR>1, field5==合格): 5,806 ✓ (expected 5,806)
- ledger-G051 合格: 44 ✓ (expected 44)
- Both lines: field5=関数がない未実装 (FROM ✓), field1=canon VA as listed below, 8 fields each

## Snapshot result
- PC HEAD verified: d4a00257cdcef6ea4721014f7a76e64260677e58 ✓ (git -C rev-parse HEAD)
- git archive (zip) -> A:\Project\snap-r4c.zip (7,823,963 B); SHA-256 PC == VM: 6ccd5ed3cf46131cd8dc443042e2eca5cdcfe30fce9ddfe07dd4d61299439c0d; scp down (options inline and quoted); extracted on VM under step2-scratch-batch-r4-c/tree (526 members); ALL mtimes reset to NOW
- bhk_runtime_dtors.rs blob: archive arrived CRLF (target file 1,553 CRLF; 457 files normalized whole-tree); LF-normalized git-blob SHA-1 == 85cf032e6982fa913bf2a3397517f298b0e9a7c0 ✓ (expected)
- VM scoped test (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR inside scratch, toolchain 1.99.1 on PATH): **156 passed / 0 failed** — EXACT expected match; exit 0; genuine-compile evidence in test.log: `Compiling fo3_nif v0.1.0 (.../step2-scratch-batch-r4-c/tree/crates/fo3_nif)`; doc-tests 0/0
- Snapshot target dir deleted after run; PC archive A:\Project\snap-r4c.zip deleted (verified TAR_GONE)

## Flip result (byte-level, field 5 ONLY, python split/rejoin on \n and \t)
FROM re-verified immediately before edit on both lines (field5 == 関数がない未実装, field1 == canon VA, 8 fields).
- ledger-G051.tsv line 113 (0090e490, bhkSimpleShapePhantom): 関数がない未実装 → 合格
- ledger-G051.tsv line 132 (00945800, bhkCachingShapePhantom): 関数がない未実装 → 合格
- Line count (166 split segments) and field counts (8 each) unchanged; file bytes 170,786 → 170,750 (−36 = 2 × 18, exactly the FROM→TO byte-length delta).

## Post-flip recount
- ledger-G051 合格: **44 → 46** ✓
- Cumulative total: **5,806 → 5,808** (+2 exactly) ✓
