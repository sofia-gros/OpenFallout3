# S2-MG-07 STATUS — merge of nipsysfieldmodifier.cpp (ledger-G072) into main

Lane: MG-07 (only merge lane on this job). Date: 2026-12-07.
File: src/gamebryo2.2/corelibs/niparticle/nipsysfieldmodifier.cpp (ledger-G072)
Game role: パーティクルに場の力を与える修飾子の読み書きと比較
State: **(a) 部品として検証済み** (main accumulation only) — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-07 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip e4a0830 (hkawavelet
  merged, not yet pushed; push pending was 2 commits: 7877c76, e4a0830 over
  origin/main 57148fd), integrate tip c781284, branch integrate, clean.
- Ledger global PASS = 7,224 (confirmed by MG-07's own recount in the flip step).
- Source of truth: VV-28 commit 60ad09bce29836e4d5608df7adf015c9e76ac916 in
  ~/workspace/openfallout3/vm-drafts/vv-28/repo; RA-25 independent re-audit
  4/4 PASS + scoped test 5/5. RA-25's two caveats (IsEqual delegation seam;
  base viewer-string labels belong to the base file's row) were judged
  non-blocking by RA-25 and were not re-litigated.

## Payload (diff 60ad09b vs its parent 4cafbd4)
| file | change | SHA-256 (blob content) | git blob id |
|---|---|---|---|
| crates/fo3_gamebryo_core/src/psys_field_modifier.rs | new, 586 lines | 1a514cf253a4d94a66536ae9764d24a24217a617b85cefbf45368f626966c1c6 | 9d5f578999022ca9c9211deda9c5a2d84fc58c27 |
| crates/fo3_gamebryo_core/src/lib.rs | +1 line appended at end: `pub mod psys_field_modifier;` | n/a (per-tree append) | — |

Hash rule (INV-02): hashes taken from blobs (`git show 60ad09b:<path>` /
`git rev-parse <commit>:<path>`), never from PC working-tree files.
The committed blob id of psys_field_modifier.rs is IDENTICAL in all three
places: VM 60ad09b = PC integrate 7f9da06 = PC main 3589e2c
(9d5f578999022ca9c9211deda9c5a2d84fc58c27). No CR-conversion discrepancy
arose; the blob match proves it directly. Transfer was a single explicit-path
scp of the extracted payload file only.

## PC scoped tests (judged by "test result: ok" lines)
Command: cargo test --offline -p fo3_gamebryo_core psys_field_modifier
- integrate tree (before commit): **test result: ok. 5 passed; 0 failed**
  (1027 filtered out, plus the b058 integration suite 0/9 filtered).
- main tree (before commit): **test result: ok. 5 passed; 0 failed**
  (857 filtered out, plus 0/9 filtered).

## Commits (PC tree A:\Project\openfo3-integrate, NOT pushed)
- integrate: **7f9da06** "integrate nipsysfieldmodifier.cpp (ledger-G072,
  4 rows verified)", on top of c781284. Diff = payload file + lib.rs +1 line.
- local main: **3589e2c** "merge to main: src/gamebryo2.2/corelibs/niparticle/
  nipsysfieldmodifier.cpp (ledger-G072, 4 rows verified)", on top of e4a0830.
  Same payload replay (non-lib file from the integrate tip; lib.rs line
  appended at end).
- Push pending is now 3 commits (7877c76 + e4a0830 + 3589e2c) over
  origin/main 57148fd. NOT pushed in this job, per instructions.
- PC tree left on branch `integrate` @ 7f9da06, working tree clean.

## Ledger flip + recount proof
- Flipped exactly the 4 G072 rows for this file in
  audit/chunks/ledger-G072.tsv, field 5 関数がない未実装 → 合格 only:
  00ad18c0 (IsEqual), 00ad1980 (LoadBinary), 00ad1a50 (SaveBinary),
  00ad1b10 (GetViewerStrings). The file's other rows untouched
  (00896ab0 stays 現代化層, 008d0ef0 stays 合格).
- Recount proof (full-chunk recount over audit/chunks/ledger-*.tsv,
  field 5 == 合格): **global PASS 7,224 → 7,228** (+4, exactly the flipped
  rows); post-flip diff vs backup = exactly 4 lines, field-5-only.
- Artifacts: ~/workspace/openfallout3/step2-verify-coord/ledger-reflect-51/
  (reflect_mg07_g072.py, reflect_mg07_g072.log, change_log_mg07_g072.tsv,
  backup-before/ledger-G072.tsv.mg07-pre).
