# S2-MG-21 STATUS — merge lane: nipath.cpp (ledger-G074, 4 rows)

Date: 2026-12-07 17:54– JST
File: src/gamebryo/core/files/nipath.cpp (brief target name; ledger canon_file =
src/gamebryo2.2/corelibs/nisystem/nipath.cpp, ledger-G074, 4 rows)
Game role: ファイルパスの区切り統一と相対パスの解決など、素材読み込みの土台処理
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

Owner pre-authorization applied: running builds, tests and git on this project's
worktrees is pre-authorized by the owner (2026-12-07 14:57 JST). No
execution-risk stop occurred in this job. PC access was session 0 / windowless
via ssh-pc.sh only; the owner was not gaming, PC builds allowed.

## Pre-state (verified by MG-21 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 7b8510f, integrate tip
  1f11cb2, branch integrate, working tree clean, push pending 3 commits
  (`git rev-list --count origin/main..main` = 3; GitHub main = 1f3723b per brief).
- Flip-readiness: VV-29F (a) 2 rows (008a0290, 008a0300) + (b) 2 rows fixed
  (008a0360, 008a0440) at clone vv-29f commit bfa7f03 + INV-04 binary proof of
  the SkipPathPrefix constants ("\\" / "\") + RA-43 independent re-audit
  2/2 PASS on the (b) rows (own test 11/11). Read S2-VV-29F-STATUS.md and
  S2-RA-43-STATUS.md in full before acting.
- Ledger global PASS before: 7,522 (raw recount of 合格 in
  audit/chunks/ledger-*.tsv, field 5 exact match).

## Payload (from vv-29f @ bfa7f03)
- crates/fo3_gamebryo_core/src/b016r_path.rs — NEW file to the PC tree (whole
  file from bfa7f03, 340 lines). It did not exist on PC main/integrate and no
  b016r module was registered there.
- Tests: the brief named a separate tests file (b016r_tests.rs); no such file
  exists in vv-29f — the 11 tests are inline in b016r_path.rs
  (#[cfg(test)] module, lines 245+), which is what VV-29F/RA-43 ran
  (`cargo test -p fo3_gamebryo_core b016r_path` → 11/11). Payload is therefore
  the single source file; nothing was omitted.
- lib.rs: `pub mod b016r_path;` appended at the END (+1 line, count==1,
  deduplicated; no b016 modules existed before).
- No decompiler identifiers (FUN_/DAT_) in the payload file (grep-verified, 0 hits).
- Transfer: 1 explicit-path scp copy only (options inline and quoted).

## Hash proof (blob-based, per standing HASH RULE)
| file | SHA-256 |
|---|---|
| b016r_path.rs | fe52020f9d8a8f34651d4f9c41dcb5861a354d3510861bbb3fa2fec41ac5edc0 (= bfa7f03 blob, from `git show`) |
PC worktree Get-FileHash after scp matched the blob hash exactly.
Git blob id identical in source (bfa7f03), integrate (b2fa1be) and main
(c8c8018): b016r_path.rs = 4793784620ab9b24b3b6a3cb71b894c0a8f4c611.

## PC scoped test (SSH session 0, windowless; judged by "test result: ok")
Run on BOTH trees (integrate before its commit, main before its commit):
- `cargo test --offline -p fo3_gamebryo_core b016r_path` → **test result: ok.
  11 passed; 0 failed** on each tree (matches the VV-29F/RA-43 baseline 11/11).

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **b2fa1be** "integrate nipath.cpp (ledger-G074, 4 rows verified)"
  on top of 1f11cb2. 2 files, +341.
- main: **c8c8018** "merge to main: src/gamebryo/core/files/nipath.cpp
  (ledger-G074, 4 rows verified)", on top of 7b8510f. Same payload replay
  (source file taken from the integrate tip; lib.rs line appended at end,
  deduplicated).
- Push pending after: **4 commits** over origin/main (verified by
  `git rev-list --count origin/main..main` = 4). NOTE: the brief expected the
  count to "stay 3", but the verified pre-state was already 3 and this merge
  adds exactly one main commit — the same arithmetic as MG-20 (2 → 3). The
  actual verified numbers are recorded here; nothing was adjusted by hand.
  NOT pushed in this job (push is a separate build-lane step).
- PC tree left on branch `integrate` @ b2fa1be, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-65/reflect_mg21_g074.py
  (log: reflect_mg21_g074.log; change log: change_log_mg21_g074.tsv;
  backup: backup-before/ledger-G074.tsv.mg21-pre; payload copy under
  ledger-reflect-65/payload/b016r_path.rs).
- ledger-G074.tsv: exactly the 4 rows for
  src/gamebryo2.2/corelibs/nisystem/nipath.cpp (VAs 008a0290, 008a0300,
  008a0360, 008a0440) flipped field 5 → 合格 (008a0290 from 関数あるが中身が違う;
  the other three from 関数がない未実装); field-5-only change; no other rows touched.
- Full-chunk recount in the same step: **global PASS 7,522 → 7,526**
  (+4 exactly). Target-file census after: 合格 4 / 4. Agrees.

## Bottom line
nipath.cpp is fully merged: payload blob-identical in integrate (b2fa1be) and
local main (c8c8018), scoped PC tests green on both trees (b016r_path 11/11),
4 G074 rows flipped, global PASS 7,522 → 7,526 proven by recount. No GitHub
push in this job. State (a) only.
