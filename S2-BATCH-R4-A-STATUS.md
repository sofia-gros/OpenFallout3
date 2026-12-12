# S2-BATCH-R4-A — PC snapshot-test + ledger-flip lane

- Lane: S2-BATCH-R4-A
- Commit under test: e52a6b9e29e01511079397c87d6ba204b71a3a2d on branch port/s2-w83 (A:\Project\openfo3-s2-w83), base b6192dc
- Scope: snapshot fo3_nif test (expect 130/0), then flip 3 rows in ledger-G051.tsv if and only if snapshot passes exactly.
- Started: 2026-12-06 03:03 JST (dispatch time)
- Status: COMPLETE — snapshot 130/0, 3 flips done, total 5,800.

## Proven base (not re-audited)
- fo3_nif NEW module bhk_runtime_dtors.rs (605 lines) + 1 lib.rs registration line; three bhk destructor rows + 12 tests
- Implementer PC run: fo3_nif 130/0 (baseline 118/0)
- RA (S2-RA-R4-A-STATUS.md): PASS x3. CK (S2-CK-R4-A-STATUS.md): PASS; blobs bhk_runtime_dtors.rs b2cd17e8be9039fef83571e65c65574b4a89eecd, lib.rs 04cbbefe651786a34cd6dfbd6bd19c76cca351ca

## Pre-edit measurements (MATCH brief exactly)
- Cumulative 合格 (top-level audit/chunks/ledger-*.tsv, FNR>1, field5==合格): 5,797 ✓ (expected 5,797)
- ledger-G051 合格: 35 ✓ (expected 35)
- Line 81: field1=008f73e0, field5=関数がない未実装 (FROM ✓), 8 fields
- Line 104: field1=0090c430, field5=関数がない未実装 (FROM ✓), 8 fields
- Line 120: field1=00910d50, field5=関数がない未実装 (FROM ✓), 8 fields

## Snapshot result
- PC HEAD verified: e52a6b9e29e01511079397c87d6ba204b71a3a2d on port/s2-w83 ✓
- git archive -> A:\Project\snap-r4a.tar (16,015,360 B); scp down (inline quoted options; sha256 c8aff3f2fb4c7d1f47475bfd4503fa0d75f82ae44a6bc1de7124f48ca90210da); extracted on VM under step2-scratch-batch-r4-a/tree; ALL mtimes reset to NOW
- bhk_runtime_dtors.rs blob: archive file is CRLF (605 CRLF); LF-normalized git-blob SHA-1 == b2cd17e8be9039fef83571e65c65574b4a89eecd ✓ (expected)
- VM scoped test (flock -w 1800 cargo lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR inside scratch, toolchain 1.99.1 on PATH): **130 passed / 0 failed** — EXACT expected match; exit 0; genuine-compile evidence in test.log: `Compiling fo3_nif v0.1.0 (.../step2-scratch-batch-r4-a/tree/crates/fo3_nif)`; doc-tests 0/0
- Snapshot target dir deleted after run; PC archive A:\Project\snap-r4a.tar deleted (verified TAR_GONE)

## Flip result (byte-level, field 5 ONLY, python split/rejoin on \n and \t)
FROM re-verified immediately before edit on all 3 lines (field5 == 関数がない未実装, field1 == canon VA, 8 fields).
- ledger-G051.tsv line 81 (008f73e0, bhkShape): 関数がない未実装 → 合格
- ledger-G051.tsv line 104 (0090c430, bhkConvexShape): 関数がない未実装 → 合格
- ledger-G051.tsv line 120 (00910d50, bhkBvTreeShape): 関数がない未実装 → 合格
- Line count (166 split segments) and field counts (8 each) unchanged.

## Post-flip recount
- ledger-G051 合格: **35 → 38** ✓
- Cumulative total: **5,797 → 5,800** (+3 exactly) ✓
