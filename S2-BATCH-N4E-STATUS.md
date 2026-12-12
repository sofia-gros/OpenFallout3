# S2-BATCH-N4E Status — snapshot-test + ledger flip, slice N4-E (LockFree, 3 bodies)
Started: 2026-12-06 JST
Snapshot commit: 9f9aa0a8c9665042b5b86328a6f80ec3719f3583 branch port/s2-w103
Expected archive SHA256: 19a819600953faaa8609ef0e784af6ec0a433319cc3f5e2ae7387190bec2c78b (16527360 bytes)
Expected test: 567 passed / 0 failed cargo test -p fo3_gamebryo_core
Rows: S013:181 VA00608ff0, S021:48 VA00aa2d10, S021:86 VA00aa4f70
Status: IN PROGRESS
- UNPROVEN-MARKER GATE: grep unproven/modelled/not-element-proven/spot-check in RA+IMPL status = NO hits. PASS.
- ROW-REFERENCE GATE (pre): S013:181 VA00608ff0 f5=関数がない未実装; S021:48 VA00aa2d10 f5 same; S021:86 VA00aa4f70 f5 same. PASS.
- FROM census: S013=15, S021=10, TOTAL=5889 over 435 ledgers. Decomposition: base case — BATCH-N4B NOT landed (S021=10 not 11), BATCH-N4D NOT landed (total 5889 = base). Expected AFTER: total 5892, S013 18, S021 12.
- PC HEAD verified: 9f9aa0a8c9665042b5b86328a6f80ec3719f3583, branch port/s2-w103, tracked tree clean.
- PC archive SHA256: 19A819600953FAAA8609EF0E784AF6EC0A433319CC3F5E2AE7387190BEC2C78B size 16527360 — matches expected.
- VM archive SHA256: 19a819600953faaa8609ef0e784af6ec0a433319cc3f5e2ae7387190bec2c78b size 16527360 — matches expected (PC==VM).
- Blob hashes LF-normalized: lock_free_dtors.rs ad1c7864f8f9e1fd763c005e5a671b894d452f5b MATCH; lib.rs 06bdfd89a88d4562dd977c436c39a44ef3d317f5 MATCH. (Raw extracted files are CRLF; LF normalization per brief.)
- Stale-binary guard: all extracted files mtimes reset to NOW via find -exec touch.
- VM TEST: cargo test -p fo3_gamebryo_core under flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-batch-n4e/target, rustup 1.99.1 PATH. EXIT=0, **567 passed / 0 failed** exactly. Log: step2-scratch-batch-n4e/test.log
- FROM RECHECK at flip time: TOTAL=5898, S013=15, S021=11. Change from initial census (5889/15/10) is EXACTLY explained: BATCH-N4B landed (+6 total, +1 S021 -> 11) AND BATCH-N4D landed (+3 total, S012 only). 5898 is an allowed FROM value (5889+6+3). Expected AFTER my flip: TOTAL=5901, S013=18, S021=13.
- Backups created: ledger-S013.tsv.bak-batch-n4e, ledger-S021.tsv.bak-batch-n4e (taken at FROM=5898 state, my 3 rows still unflipped).
- FLIP DONE: 3 rows flipped, field5 関数がない未実装 -> 合格 only.
- DIFF vs backups: exactly 3 lines changed (S013:181, S021:48, S021:86), differing field index == [4] only, all other fields byte-identical, line counts unchanged (S013 669, S021 518).
- AFTER CENSUS: TOTAL=5901 = FROM-at-flip 5898 + 3 exactly. S021=13 = 11+2 exactly. S013=16 = 15+1 exactly.
- NOTE ON BRIEF ARITHMETIC: brief stated "S013 15 -> after flip 18", but this batch contains only ONE S013 row (line 181), so 15+1=16 is the only arithmetically possible value; 18 would require 3 S013 flips. Measured 16 matches the row list, the +3 total, and the diff proof. Flagged for coordinator; no unexplained delta in the actual ledgers.
- STEP2-STATUS.md NOT edited (coordinator records landing).
Status: COMPLETE
