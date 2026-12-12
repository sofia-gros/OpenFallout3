# S2-BATCH-N6BC STATUS — COMPLETE: 20/20 FLIPPED, total 5,956
Lane: bundled snapshot-test + ledger flip for N6-B (9 rows, 4ea0db8) + N6-C (11 rows, 414673f) = 20 rows.
Started 2026-12-06 ~07:21 JST, finished ~07:27 JST. Gates already passed: RA-N6BC PASS 20/20, CK-N6BC PASS/PASS (not re-audited).
Scratch: ~/workspace/openfallout3/step2-scratch-batch-n6bc/ (n6b/n6c .tar, extracted src, private target dirs, logs).

## UNPROVEN-MARKER GATE — SATISFIED
grep over S2-RA-N6BC-STATUS.md, S2-F4-N6B-IMPL-STATUS.md, S2-F4-N6C-IMPL-STATUS.md: one hit only —
N6B impl line 32 "modelled as caller-supplied globals" (B-2) = modelling-pattern description, not an
unproven marker; RA verified B-2 from its own disassembly (PASS). No row excluded.

## SNAPSHOT TEST N6-B (commit 4ea0db81237f8fb7d592e41b12661e3a60a50a28, port/s2-w109)
- PC HEAD == commit; tracked tree clean (only untracked ?? target-w109/)
- Archive tar 17,551,360 bytes; PC SHA-256 DC93B5A6…DE455B4 == VM dc93b5a679a307954deec84ec82df35073a25101eb1cc9091bc1441cdde455b4 == CK record — MATCH
- Extracted files: 476. Blobs (LF-normalized): tes_small_form_dtors.rs 40f2a322cf3fedd671af2313af447bcb9f315627 MATCH; lib.rs daf270f502ed6d53185a7df787765fdbd4b762f8 MATCH
- All extracted mtimes reset to NOW before build (stale-binary guard)
- VM cargo test -p fo3_gamebryo_core (flock ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, rustup 1.99.1): **878 passed / 0 failed** — exact MATCH (doc-tests 0/0)

## SNAPSHOT TEST N6-C (commit 414673fb936541107e9db7deb8d9843f02879920, port/s2-w110)
- PC HEAD == commit; tracked tree clean (only untracked ?? target-w110/)
- Archive tar 17,551,360 bytes; PC SHA-256 7B24BE9D…1B5498 == VM 7b24be9dd07a3192d7d3991929176f79920aab74b17696c8cf7293c1871b5498 == CK record — MATCH
- Extracted files: 476. Blobs: misc_single_dtors.rs c48282858ce5994662a8ddc25ae1bfd6fd884699 MATCH; lib.rs f868fc72ca6b20321169295fe825727ed018e439 MATCH
- Mtimes reset to NOW; same test setup: **881 passed / 0 failed** — exact MATCH (doc-tests 0/0)

## FROM CENSUS (verified before editing) — exact match with brief
Global total 5,936. S004=30, G012=3, S009=17, S010=2, G011=4, S021=14, S023=15, G021=4, G022=13, S005=1, S012=15.
ROW-REFERENCE GATE: all 20 (ledger, VA) rows unique, field 1 == VA, field 5 == 関数がない未実装 at edit time.

## FLIP
Backups: audit/chunks/ledger-<L>.tsv.bak-batch-n6bc for all 11 ledgers (G011, G012, G021, G022, S004, S005, S009, S010, S012, S021, S023).
20 rows flipped (field 5 → 合格 only): G012: 0049e3a0, 0046da70 · S004: 004a2090, 004bb0d0, 004a3410, 004a39f0 · S005: 004c2cd0, 004c8c50, 004d0330 · S009: 0055e330, 00549a90 · S010: 00573a40, 005697f0 · S012: 005a84f0 · G011: 00464240 · S021: 00aa5c70 · S023: 00bc91b0, 00bdc3f0 · G021: 007dfab0 · G022: 007ee840.

## POST-FLIP VERIFICATION
- Programmatic diff vs backups: exactly 20 lines changed across the 11 ledgers, differing field index == [4] only, all other fields byte-identical, line counts unchanged.
- Full census after: global total exactly **5,956**; per-ledger TO all exact: S004=34, G012=5, S009=19, S010=4, G011=5, S021=15, S023=17, G021=5, G022=14, S005=4, S012=16.

STEP2-STATUS.md not edited (coordinator records the landing).
