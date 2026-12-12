# S2-BATCH-N4A — Snapshot test + ledger flip (NiTMap 6 bodies + seam)

Lane started: 2026-12-06 06:01 JST
Snapshot commit: 2a90c7c6ee3e4c28fde8d235f1133e4fbbb6734b (branch port/s2-w99)
Expected tar SHA-256: e2c02c3a361214c8aaa416e27eb2e21ccab03de346bd106352785fce5821abf3 (16,537,600 bytes)
Expected test: 580 passed / 0 failed (cargo test -p fo3_gamebryo_core)

## Log
- Lane started, status file created.
- FROM census verified: total 合格=5,883; G345=11; G348=5; S024=7 — MATCH coordinator values.
- ROW-REFERENCE GATE: all 6 rows re-verified by VA (field1==VA, field5==関数がない未実装): G345:38 0082a780, G345:351 00402420, G348:190 00447be0, S024:240 00beb5a0, S024:415 00bfcd20, S024:416 00bfce40 — line numbers also match.
- UNPROVEN-MARKER GATE: grep of S2-RA-N4A-STATUS.md + S2-F4-N4A-IMPL-STATUS.md for unproven/modelled/not-element-proven/spot-check = NO hits.
- PC HEAD verified: 2a90c7c6ee3e4c28fde8d235f1133e4fbbb6734b, branch port/s2-w99, tree clean (porcelain empty).
- PC archive: git archive --format=tar, PC SHA-256 E2C02C3A...ABF3, 16,537,600 bytes — matches expected.
- scp transfer in progress.
- VM tar SHA-256: e2c02c3a361214c8aaa416e27eb2e21ccab03de346bd106352785fce5821abf3 == PC == expected, 16,537,600 bytes.
- NOTE: first extraction attempt hit a transient truncated read (tar Unexpected EOF) while the scp transfer was still settling; after transfer completion was delivered, size/SHA re-verified stable (5 consecutive stats = 16,537,600) and a clean re-extraction succeeded (tar exit 0, 463 files). No flip/test was done on the partial extraction.
- All extracted files' mtimes reset to NOW (stale-binary guard).
- Blob hashes (LF-normalized git hash-object): ni_map_dtors.rs a2d8a2f39c369c16ef4be9bf2132bdb913f9d112 MATCH; lib.rs 1076165f206cd7df0284365ab988bb50964cf088 MATCH; ni_runtime_dtors.rs cb6ce5ab20d820aef552622d88282ce7f3a8f926 MATCH.
- Running cargo test -p fo3_gamebryo_core under flock next.
- VM TEST RESULT: cargo test -p fo3_gamebryo_core (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-batch-n4a/target, rustup 1.99.1 PATH) EXIT 0 — **580 passed / 0 failed** exactly (plus 0 doc-tests). Log: step2-scratch-batch-n4a/cargo-test.log.
- FLIP DONE: backups ledger-G345.tsv.bak-batch-n4a, ledger-G348.tsv.bak-batch-n4a, ledger-S024.tsv.bak-batch-n4a created first; each row re-gated at edit time (field1==VA, field5==関数がない未実装 asserted in the flip script); only field 5 set to 合格.
  - G345:38 0082a780, G345:351 00402420, G348:190 00447be0, S024:240 00beb5a0, S024:415 00bfcd20, S024:416 00bfce40.
- POST-FLIP CENSUS (all 435 ledgers in audit/chunks): total 合格 = **5,889**; G345 = 13; G348 = 6; S024 = 10 — all exactly as expected.
- DIFF vs backups (byte-level): exactly 6 lines changed, differing field index == [4] only for every changed line, all other fields byte-identical, line counts unchanged.

## VERDICT: COMPLETE — 6 rows flipped with full proof chain (PC HEAD/SHA PC==VM==expected, blobs ×3 MATCH, 580/0 test, FROM 5,883 → TO 5,889).
