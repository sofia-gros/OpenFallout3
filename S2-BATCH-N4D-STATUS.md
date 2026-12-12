# S2-BATCH-N4D STATUS — COMPLETE (FLIPPED)
Lane: snapshot-test + ledger flip, slice N4-D (BSTempEffect, 3 bodies)

## Snapshot proof
- PC HEAD verified: d04cf844ddd56ebeb064b4db17d10b5e7f98070f on branch port/s2-w102, tracked tree clean (only untracked target-w102/ on PC).
- Archive: git archive --format=tar on PC to A:\tmp\s2-n4d.tar
  - PC SHA-256: CE1C30BE7EED3ED8A85B3AFF9D66DDE32834E8B672230E89E25C26EF12D6A2BA, size 16,547,840
  - VM SHA-256 after scp (inline quoted options, waited for completion): ce1c30be7eed3ed8a85b3aff9d66dde32834e8b672230e89e25c26ef12d6a2ba, size 16,547,840
  - Both == expected ce1c30be7eed3ed8a85b3aff9d66dde32834e8b672230e89e25c26ef12d6a2ba
- Extracted to ~/workspace/openfallout3/step2-scratch-batch-n4d/snap/, ALL mtimes reset to NOW (stale-binary guard).
- Blob hashes (LF-normalized, files in tar are CRLF; LF hash computed):
  - bs_temp_effect_dtors.rs: 630f763845e211aae317b7305f956a8ac98a9e75 == expected
  - lib.rs: faf9c88f03a8b4fe46a873ed1f03b460b82250a9 == expected
  (raw CRLF hashes were 36c8fa5a... / 5eaf0096..., LF-normalization is the specified comparison)

## VM test
- Command: cargo test -p fo3_gamebryo_core under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-batch-n4d/target, rustup 1.99.1 PATH
- Result: **572 passed / 0 failed** exactly (plus 0 doc-tests). EXIT=0. Log: step2-scratch-batch-n4d/test.log

## Unproven-marker gate
- grep for unproven / not-element-proven / spot-check in S2-RA-N4D-STATUS.md and S2-F4-N4D-IMPL-STATUS.md: NO matches (exit 1).
- Only accepted item: dead repeated decrefs pinned as observable no-ops (RA-judged). No other unproven marker — all 3 rows eligible.

## Flip
- Backup: ~/workspace/openfallout3/audit/chunks/ledger-S012.tsv.bak-batch-n4d
- ROW-REFERENCE GATE re-verified by VA at edit time:
  - line 330: field1=005afc90, field5=関数がない未実装 → 合格
  - line 341: field1=005b0750, field5=関数がない未実装 → 合格
  - line 351: field1=005b3a10, field5=関数がない未実装 → 合格
- FROM counts: at lane start TOTAL=5,889 / S012=12. Immediately before flip TOTAL=5,895 / S012=12 — i.e. BATCH-N4B landed first case (+6). Expected after = 5,898 / 15.
- AFTER census (recounted mechanically from all ledger-*.tsv, excluding .bak): TOTAL=5,898, S012=15 — exactly FROM(pre-flip)+3.
- Programmatic diff vs backup: exactly 3 lines changed (330, 341, 351), differing field index == [4] only for each, all other fields byte-identical, line counts unchanged (540 → 540).
- STEP2-STATUS.md NOT edited (coordinator records landing).
