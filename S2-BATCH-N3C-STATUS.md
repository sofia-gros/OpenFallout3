# S2-BATCH-N3C — snapshot-test + ledger flip (COMPLETE)
Chain: IMPL b16892b (w93) → RA-N3C PASS x5 → CK-N3C PASS → this batch PASS

## Snapshot
- PC worktree A:\Project\openfo3-s2-w93 @ b16892b11a7a82663e398776e1f408f6e8d2e88e; git archive created on PC at A:\tmp\s2-batch-n3c.tar, transferred via scp (inline quoted options), waited for full completion before extracting.
- PC SHA-256: 0d0b68578d20cd570c0dac3c698c0a2584db683e7c447f058cda252add174f78
- VM SHA-256: 0d0b68578d20cd570c0dac3c698c0a2584db683e7c447f058cda252add174f78 — MATCH expected exactly.
- Extracted on VM, all extracted files' mtimes reset to now.
- Blob check: LF-normalized git blob hash of crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs = a10e8dc8e612bf3ccb36844f9f8291916a1b36fe — MATCH.

## Tests (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, rustup 1.99.1)
- cargo test -p fo3_gamebryo_core: EXIT 0, 555 passed / 0 failed (doc-tests 0/0). Log: step2-scratch-batch-n3c/test.log

## Unproven-marker gate
- Grepped RA-N3C record (S2-RA-N3C-STATUS.md) and STEP2-STATUS.md N3C entries for unproven/modelled/not-element-proven/spot-check markers: none on the 5 rows except the adjudicated C-5 modelling note (map-step hook omits loop-index arg; deterministic loop counter, no body element diverges; coordinator accepted) — non-blocking per brief.

## Flips (backup <name>.bak-batch-n3c per ledger; field1==VA and field5==関数がない未実装 verified at edit time for every row; only field 5 set to 合格)
FROM counts (self-measured before edit): total 5842; G344=0, G345=7, G061=95, G072=105
- ledger-G344.tsv:352 VA 008b7e30 → 合格 (G344: 0→1)
- ledger-G345.tsv:91 VA 008c3cb0 → 合格
- ledger-G345.tsv:88 VA 008c1890 → 合格 (G345: 7→9 for both rows)
- ledger-G061.tsv:341 VA 008c5d60 → 合格 (G061: 95→96)
- ledger-G072.tsv:411 VA 00ad0e90 → 合格 (G072: 105→106)
All rows found at the stated line numbers; no line/VA discrepancies.

## Post-flip proof
- Full census recount over all 435 ledgers: 合格 total = 5,847 exactly.
- Diff vs backups: G344 exactly 1 line changed (352), G345 exactly 2 lines (88, 91), G061 exactly 1 line (341), G072 exactly 1 line (411); in each changed line only field 5 differs (関数がない未実装→合格), all other fields byte-identical, line counts unchanged.
- Snapshot target dir (CARGO_TARGET_DIR) cleaned up; archive + test.log kept in step2-scratch-batch-n3c/.
- STEP2-STATUS.md not edited (coordinator records landing).
