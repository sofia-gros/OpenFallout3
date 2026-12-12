# S2-BATCH-N5C — snapshot-test + ledger flip (slice N5-C, 8 bodies)

Started: 2026-12-06 06:32 JST
Result: **DONE — 8 rows flipped, full proof chain verified.**

## Snapshot
- PC worktree A:\Project\openfo3-s2-w107: HEAD = 86f2baa19601a5550f6251a74bbda7c3a8efbfb4, branch port/s2-w107, tracked tree clean (only untracked `target-w107/` in git status --porcelain).
- PC archive: `git archive --format=tar` to A:\tmp\n5c.tar — PC SHA-256 (certutil) = 32640020722907d1e11ac9dbd6eb75488b2700e23713ff0495b6d9537f949157, size 16,599,040 — matches expected exactly.
- Transfer: scp with inline quoted options (no shell variable), waited for completion (43 s). VM SHA-256 = 32640020722907d1e11ac9dbd6eb75488b2700e23713ff0495b6d9537f949157, 16,599,040 bytes — PC == VM == expected.
- Extraction: streaming `cat tar | tar -xf -` into step2-scratch-batch-n5c/tree, 464 files. ALL extracted files' mtimes reset to NOW (stale-binary guard).
- Blob hashes (LF-normalized git hash-object): 
  - crates/fo3_gamebryo_core/src/small_single_dtors.rs = 264b508e57b8dff8f437ab86dbefe064ac107f8b — OK
  - crates/fo3_gamebryo_core/src/lib.rs = 3dbfe5d7f00107ba7ccbc42f3d0357d716f1d10b — OK

## VM test
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo test -p fo3_gamebryo_core`, rustup 1.99.1 toolchain PATH (cargo 1.99.1 / rustc 1.99.1), exit 0.
- Result: **604 passed / 0 failed** exactly (plus doc-tests 0/0). Log: step2-scratch-batch-n5c/test.log

## Gates before flip
- UNPROVEN-MARKER GATE: grep -i for unproven / modelled / not-element-proven / spot-check in S2-RA-N5C-STATUS.md and S2-F4-N5C-IMPL-STATUS.md — NO markers found. RA-N5C recorded PASS ×8, no unpinnable items. All 8 rows eligible.
- ROW-REFERENCE GATE: every target row re-verified by VA at edit time — field 1 == VA (unique hit in its ledger) and field 5 == 関数がない未実装 for all 8 rows.
- FROM per-ledger (measured at lane start, re-measured immediately before flip — unchanged): S004=29, S022=0, G348=6, S021=13, G012=1, S010=1, S005=0 — all EXACT as dispatched.
- FROM total decomposition: at lane start the full census (435 ledgers) read 5,906; immediately before the flip it read **5,928** — i.e. the FROM case that applied is 5,928, meaning both BATCH-N5A (+15) and BATCH-N5B (+7) had landed on their disjoint ledgers in the interim (5,906+15+7=5,928). No delta on any N5C ledger.

## Flip
Backups created first as `<name>.bak-batch-n5c` for all 7 ledgers in ~/workspace/openfallout3/audit/chunks/.
Flipped field 5 (index 4) 関数がない未実装 → 合格, nothing else:
- ledger-S004.tsv:412 VA 004b2db0
- ledger-S022.tsv:92 VA 00ba3b70
- ledger-G348.tsv:6 VA 004c0950
- ledger-S021.tsv:80 VA 00aa4920
- ledger-G012.tsv:267 VA 0049ead0
- ledger-G012.tsv:275 VA 0049f0f0
- ledger-S010.tsv:171 VA 0056abd0
- ledger-S005.tsv:196 VA 004d2d20

## Post-flip verification (programmatic diff vs backups)
- Exactly **8 lines changed** across the 7 ledgers; every changed line differs at field index **[4] only**, all other fields byte-identical; line counts unchanged in all 7 ledgers.
- Per-ledger pass counts after: S004=30, S022=1, G348=7, S021=14, G012=3, S010=2, S005=1 — all EXACT as expected.
- Full census over all 435 ledgers after flip: **5,936 = 5,928 + 8** — EXACT.

Scratch: ~/workspace/openfallout3/step2-scratch-batch-n5c/ (n5c.tar, tree/, target/, test.log). STEP2-STATUS.md not edited (coordinator records landing).
