# S2-BATCH-N5A STATUS — snapshot-test + ledger flip, slice N5-A (ListBox, 15 bodies)

Started: 2026-12-06 06:31 JST (dispatch). Completed: 2026-12-06 ~06:36 JST.
Authorization: owner standing rule 2026-11-26 + order 2026-12-04 23:33 — git/build/test pre-authorized; no execution-risk flag encountered.
Gates already passed: RA-N5A PASS x15, CK-N5A PASS (not re-audited).
Scratch: ~/workspace/openfallout3/step2-scratch-batch-n5a/ (tar, tree/, target/, cargo-test.log)
STEP2-STATUS.md NOT edited (coordinator records landing).

## Snapshot proof
- PC HEAD verified: a20779c59021c701dbff83d681d04a1cafe4443d on branch port/s2-w105, tracked tree clean (git status --porcelain --untracked-files=no empty).
- Archive created on PC: git archive --format=tar (uncompressed) to A:\tmp\n5a-a20779c.tar.
  - PC: 16,578,560 bytes, SHA-256 50050DF9BF6E1CA848504473BF409362A248D79CD65F6ABE38C1D2A703D34269
  - VM (after scp with inline quoted options, transfer completed exit 0): 16,578,560 bytes, SHA-256 50050df9bf6e1ca848504473bf409362a248d79cd65f6abe38c1d2a703d34269
  - Both == expected 50050df9bf6e1ca848504473bf409362a248d79cd65f6abe38c1d2a703d34269. PASS.
- Blob hashes (LF-normalized; extracted files are CRLF, LF-normalisation applied as specified):
  - listbox_dtors.rs ff080072f4b45a4540ac0eb1af7aeb39f310332d == expected PASS (raw CRLF hash 906b3915dc87b4a9fce454517e5b6b87ec83e70b)
  - lib.rs 95b13c6cb90e1d495f46364286bcfdbd6b525229 == expected PASS (raw CRLF hash a220908e51efc5d576888a17bebdb6bb07a5090d)
- Stale-binary guard: all extracted files' mtimes reset to NOW (find -exec touch) before building.

## VM test
- Command: cargo test -p fo3_gamebryo_core under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-batch-n5a/target, rustup 1.99.1 (rustc 1.99.1 58cf8f9c3, cargo 1.99.1).
- Result: exit 0, **624 passed / 0 failed** exactly (plus doc-tests 0/0). Log: step2-scratch-batch-n5a/cargo-test.log. PASS.

## Ledger gates
- FROM census (mechanical, all 435 ledgers in audit/chunks): total 合格 = 5,906; S014=17, G015=8, G016=10. == dispatch values PASS.
- UNPROVEN-MARKER GATE: grep -i "unproven|not-element-proven|spot-check|spot check" over S2-RA-N5A-STATUS.md and S2-F4-N5A-IMPL-STATUS.md = NO MATCHES. RA's minor note (per-row ELEMENT_TEARDOWN_ADDRESS constants not wired into wrappers / not asserted by tests; audit-verified against binary) is a record note, not an unproven marker, per brief. No rows excluded.
- ROW-REFERENCE GATE: for all 15 rows, at edit time, VA found at exactly the stated line, field1 == VA, field5 == 関数がない未実装. PASS x15.

## Flip
Backups: ledger-S014.tsv.bak-batch-n5a, ledger-G015.tsv.bak-batch-n5a, ledger-G016.tsv.bak-batch-n5a (in audit/chunks/).
Flipped (field5 -> 合格, nothing else):
- S014 (8): 184:00630df0, 186:00630e90, 188:00630f30, 190:00630fd0, 192:00631070, 232:00633cb0, 303:00638070, 376:0063dfc0
- G015 (1): 151:00656760
- G016 (6): 35:00662d40, 39:00663170, 43:006635a0, 55:00664750, 357:0067e7d0, 369:0067f130

## TO proof
- Full census over all 435 ledgers: total 合格 = **5,921** exactly. S014=25, G015=9, G016=16 (FROM +8/+1/+6). PASS.
- Programmatic diff vs backups: exactly 15 lines changed (S014 8, G015 1, G016 6), every changed line differs at field index [4] only (関数がない未実装 -> 合格), all other fields byte-identical, line counts unchanged (S014 407, G015 271, G016 395). PASS.

## Verdict
DONE — 15 rows flipped with full proof chain.
