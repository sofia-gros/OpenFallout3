# S2-BATCH-N5B — Snapshot-test + ledger flip — COMPLETE (7 rows flipped)

Slice N5-B (Menu base + small menus, 7 bodies). Commit b387656f07389d27115dd97eecb380b6b2a2562f, branch port/s2-w106.
Gates already passed: RA-N5B PASS x7, CK-N5B PASS (not re-audited).

## UNPROVEN-MARKER GATE — PASS
Grep of S2-RA-N5B-STATUS.md + S2-F4-N5B-IMPL-STATUS.md for unproven / not-element-proven / spot-check / impossibility / unreachable: only hit is the accepted item — Menu base referenced-object slot's second null state (RA-judged unreachable from any body-producible state; reachable branch pinned). No other marker on any of the 7 rows. No row excluded.

## Snapshot proof chain
- PC HEAD verified: b387656f07389d27115dd97eecb380b6b2a2562f on port/s2-w106, tracked tree clean (git status --porcelain --untracked-files=no empty).
- Archive: git archive --format=tar (uncompressed) on PC -> A:\tmp\s2-n5b-b387656.tar
  - PC SHA-256: CC53C55527CDE17652CED2118BC80A4B1402EEAA9D83F7CD36B23478168A32E2, 16,619,520 bytes
  - VM SHA-256 after scp (inline quoted options, transfer completed): cc53c55527cde17652ced2118bc80a4b1402eeaa9d83f7cd36b23478168a32e2, 16,619,520 bytes
  - Both == expected cc53c55527cde17652ced2118bc80a4b1402eeaa9d83f7cd36b23478168a32e2. MATCH.
- Blob hashes (extracted files are CRLF; LF-normalized git blob SHA-1):
  - menu_dtors.rs LF-normalized 8b6c22036ca368be928060e71615cae0f2166350 MATCH (raw CRLF 850214b88ed3d76223ef7bf3b20f9a7230750255)
  - lib.rs LF-normalized aa41ccb9b10da541f6388134fcf276b1ad9dcc2f MATCH (raw CRLF cd9427fbe277b6fcd92efcd8d4f4d9a5e432413e)
- Stale-binary guard: all extracted files' mtimes reset to NOW (find -exec touch) before building.
- VM test: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-batch-n5b/target, rustup 1.99.1 toolchain PATH, cargo test -p fo3_gamebryo_core
  - MEASURED: **601 passed / 0 failed** exactly (doc-tests 0/0). Matches expected gate.

## FROM decomposition — BATCH-N5A landed DURING this lane (second case applied)
- At lane start (before snapshot test): S024 合格 15, S014 合格 17, G016 合格 10, total over 435 ledgers 5,906 (N5A not yet landed case).
- At flip time (after snapshot test, re-measured): S024 15 (unchanged, no other lane touches it), S014 25 (=17+8 N5A rows), G016 16 (=10+6 N5A rows), total 5,921. This is exactly the brief's "N5A has landed" decomposition (5,921). No unexplained delta: per-ledger deltas match N5A's stated 8 S014 + 6 G016 rows; total delta +15 vs lane start is N5A's full landing as given in the brief (5,906 -> 5,921).
- Applied FROM = 5,921. After flip: FROM+7 = 5,928.

## Flip
Backups (taken at flip time, i.e. post-N5A-landing pre-flip state):
- audit/chunks/ledger-S024.tsv.bak-batch-n5b
- audit/chunks/ledger-S014.tsv.bak-batch-n5b
- audit/chunks/ledger-G016.tsv.bak-batch-n5b

ROW-REFERENCE GATE re-verified at edit time for every row (field1 == VA, field5 == 関数がない未実装):
- ledger-S024.tsv:421 00bfd0f0
- ledger-S014.tsv:276 00636530
- ledger-S014.tsv:350 0063c090
- ledger-S014.tsv:382 0063e350
- ledger-G016.tsv:87 00668bb0
- ledger-G016.tsv:186 006729a0
- ledger-G016.tsv:205 006743d0

Programmatic diff vs backups: exactly 7 lines changed across the three ledgers, differing field index == [4] only for every changed line, all other fields byte-identical, line counts unchanged (S024 448, S014 406, G016 394).

Post-flip counts: S024 合格 16, S014 合格 28 (=25+3), G016 合格 19 (=16+3). Full census over all 435 ledgers: **5,928 合格** = FROM 5,921 + 7 exactly.

STEP2-STATUS.md NOT edited (coordinator records landing). Scratch under step2-scratch-batch-n5b/ only. No execution-risk flags encountered in this lane.
