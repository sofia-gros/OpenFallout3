# S2-BATCH-F4-M5 STATUS

Lane: S2-BATCH-F4-M5 (PC snapshot-test + ledger-flip)
Started: 2026-12-06 02:45 JST
Status: COMPLETE — snapshot 479/0, 2 flips done, total 5,795.

## Proven base (not re-audited)
- Commit b6192dc on branch port/s2-w81 (A:\Project\openfo3-s2-w81), base e9bd36b
- fo3_gamebryo_core NEW module ni_runtime_dtors.rs (+615) + 1 lib.rs line
- Implementer PC run: 479/0 (baseline 471/0)
- RA: PASS x2 (G022:358 0x00846060, G022:370 0x008553d0)
- CK: PASS

## Pre-edit measurements (match brief exactly)
- Cumulative 合格 (top-level audit/chunks/ledger-*.tsv, FNR>1, field5==合格): 5,793
- ledger-G022 合格: 10
- Line 358: field1=00846060, field5=関数がない未実装 (FROM ✓), 8 fields
- Line 370: field1=008553d0, field5=関数がない未実装 (FROM ✓), 8 fields

## Snapshot result
- PC HEAD verified: b6192dc520523d0f97bf49aeb7d6d9d3e0ddb3ea on port/s2-w81
- git archive -> A:\Project\snap-f4m5.tar (15,994,880 B); scp down (inline quoted options; sha256 dc9d59f83215755d0dc5d6c9b20be8fe508d8aa6e066353ec234122dced367af); extracted on VM under step2-scratch-batch-f4-m5/tree; ALL mtimes reset to NOW
- ni_runtime_dtors.rs blob: archive file is CRLF; LF-normalized git-blob SHA-1 == 60fef1a61a7e7ed0fdf72445912d3a1898265b8d ✓ (expected)
- VM scoped test (flock cargo lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1): **479 passed / 0 failed** — EXACT expected match; exit 0; genuine-compile evidence in test.log: `Compiling fo3_gamebryo_core v0.1.0 (.../step2-scratch-batch-f4-m5/tree/crates/fo3_gamebryo_core)`; doc-tests 0/0
- Snapshot target dir deleted after run; PC archive A:\Project\snap-f4m5.tar deleted (verified TAR_GONE)

## Flip result (byte-level, field 5 ONLY, python split/rejoin on \n and \t)
FROM re-verified immediately before edit on both lines (field5 == 関数がない未実装, field1 == canon VA, 8 fields).
- ledger-G022.tsv line 358 (00846060): 関数がない未実装 → 合格; G022 count 10 → 12 (with line 370)
- ledger-G022.tsv line 370 (008553d0): 関数がない未実装 → 合格
- Line count (385) and field counts (8 each) unchanged.

## Post-flip recount
- ledger-G022 合格: **10 → 12** ✓
- Cumulative total: **5,793 → 5,795** (+2 exactly) ✓
