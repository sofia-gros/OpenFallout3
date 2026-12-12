# S2-BATCH-R4-D — flip 2 rows (bhkLimitedHingeConstraint G051:126 + bhkRigidBodyT G058:15)

- Lane: S2-BATCH-R4-D
- Commit under test: 658110e751062c8df2484a96429f2fe8eca7f412 (S2-R4-D-IMPL, w86, PC A:\Project\openfo3-s2-w86)
- Verified chain: S2-R4-D-IMPL 658110e → S2-CK-R4-D PASS → S2-RA-R4-D PASS (both rows)
- Status: COMPLETE — snapshot 166/0, 2 flips done, total 5,810. Closes the 13-row bhk set.

## Pre-edit measurements
- Global 合格 (top-level audit/chunks/ledger-*.tsv, FNR>1, $5=="合格"): 5,808
- ledger-G051 合格: 46; ledger-G058 合格: 0
- Both ledgers LF-only (no CRLF); both target lines 8 fields, field1 = canon VA, field5 = 関数がない未実装

## Snapshot result
- PC HEAD verified: 658110e751062c8df2484a96429f2fe8eca7f412
- git archive (zip) -> A:\Project\snap-r4d.zip (7,826,786 B); SHA-256 PC == VM: ab7177f25facbcfd8b71f4cb682fe3bc387b042b0be31128f9209d3c872b59e2
- scp down (options inline and quoted); extracted on VM under step2-scratch-batch-r4d/tree (526 members); ALL mtimes reset to NOW
- bhk_runtime_dtors.rs blob: archive arrived CRLF (2,120 CRLF); LF-normalized git-blob SHA-1 == 156e88838e018997b7bfc8b18d379bf5c2addcc8 ✓ (expected)
- VM scoped test (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR inside scratch, toolchain 1.99.1): **166 passed / 0 failed** — EXACT expected; exit 0; genuine-compile evidence: `Compiling fo3_nif v0.1.0 (.../step2-scratch-batch-r4d/tree/crates/fo3_nif)`; doc-tests 0/0
- Snapshot target dir deleted after flips verified; archive + test.log kept.

## Flip result (byte-safe python, utf-8, split on \t, LF preserved)
Backups: ledger-G051.tsv.bak-batch-r4d / ledger-G058.tsv.bak-batch-r4d in audit/chunks/
FROM re-verified immediately before edit on both lines.
- ledger-G051.tsv line 126 (0091c110, ??1bhkLimitedHingeConstraint@@UAE@XZ): 関数がない未実装 → 合格 (bytes 170,750 → 170,732, −18)
- ledger-G058.tsv line 15 (009255d0, ??1bhkRigidBodyT@@UAE@XZ): 関数がない未実装 → 合格 (bytes 31,447 → 31,429, −18)

## Post-flip verification (all hold)
- G051 合格: 46 → 47 ✓; G058 合格: 0 → 1 ✓
- Diff vs backup per ledger: exactly ONE line changed (G051:126, G058:15), on that line only field 5 differs; other fields byte-identical; line/field counts unchanged.
- Global recount: 5,810 ✓
