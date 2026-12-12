# S2-MG-23 STATUS — merge lane: hkp3axissweep.cpp (ledger-G200, 20 rows)

Date: 2026-12-07 17:59– JST
File (ledger canon_file set, see note): src/havok/physics/collide/broadphase/
3axissweep/hkp3axissweep.cpp + its variant canon_files
(hkp3axissweep_gs_ehsc_nogs_noehsc_variant.cpp,
hkp3axissweep_gs_nogs_variant.cpp, hkp3axissweep_rtm_variant.cpp)
Game role: 物理の広域当たり判定（3軸スイープ）
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

Owner pre-authorization applied: running builds, tests and git on this project's
worktrees is pre-authorized by the owner (2026-12-07 14:57 JST). No
execution-risk stop occurred in this job. PC access was session 0 / windowless
via ssh-pc.sh only; the owner was not gaming, PC builds allowed.

## Canon-file note (brief vs ledger)
The brief named src/havok/physics/dynamics/world/simulation/multithreaded/
broadphase/hkp3axissweep.cpp as the target; that exact string occurs in NO
ledger chunk (verified by full-chunk search, 0 rows). The VV-26 queue of
20 rows is keyed to the four canon_file strings above (16 rows on the base
file + 00991290/00991ee0 on the ehsc variant + 009949b0 on the nogs variant
+ 00993a20 on the rtm variant). The merge and flip were executed against
exactly those 20 row IDs, per the VV-26 / RA-28 / RA-42 records.

## Pre-state (verified by MG-23 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 308fe74, integrate tip
  0426b8a, branch integrate, working tree clean, push pending 5 commits
  (`git rev-list --count origin/main..main` = 5; GitHub main = 1f3723b).
- Flip-readiness (all four records read in full before acting): VV-26
  (a) 18 rows matched as drafted + (b) 1 row (00991ee0) fixed at clone
  vv-26 commit 52e8abf + RA-28 independent PASS; VV-26F implemented the
  hold row 009949b0 (sweep_raycast) at vv-26 commit 17fba73 + RA-42
  independent PASS (own scoped test 23/23, constants 65532.0 / 65536.0
  re-read from the original exe). Final payload form = vv-26 @ 17fba73
  (plus b053 @ 21cb66d for row 009982c0, see below).
- Ledger global PASS before: 7,547 (raw recount of 合格 in
  audit/chunks/ledger-*.tsv, field 5 exact match).

## InsertPair (00991c00) — nb5_e form CONFIRMED
The payload's InsertPair is nb5_e::insert_pair at vv-26 @ 17fba73
(blob 962a6a6a29412a93d0791df81338733a5d43795e, unchanged since it entered
the clone at 97c2002; the clone's history contains no b053 commit).
Verified directly in the payload before transfer: grow-check `cap < n`
with doubled capacity (newCap = cap*2, raised to n), resize, first shift
loop `while key1 <= entries[p].key` writing entries[p+2], then the second
loop starts at **q = p** (`let mut q = p;`) with `while key2 < entries[q].key`
writing entries[q+1], returning (index2, index1). The regressed b053
re-draft (q starting at the insertion slot) is NOT in the payload: no
b053 function code was integrated at all (see b053 note below).

## Payload (final verified form)
None of these modules existed on PC main/integrate — no shared-module
3-way delta was needed except the b053 type extraction noted below.
- crates/fo3_physics/src/nb5_e.rs — NEW (from vv-26 @ 17fba73)
- crates/fo3_physics/src/physics_agents5.rs — NEW (vv-26 @ 17fba73)
- crates/fo3_physics/src/physics_small.rs — NEW (vv-26 @ 17fba73)
- crates/fo3_physics/src/wb1_e.rs — NEW (vv-26 @ 17fba73)
- crates/fo3_physics/src/wb2_d.rs — NEW (vv-26 @ 17fba73)
- crates/fo3_physics/src/wb2_e.rs — NEW (vv-26 @ 17fba73)
- crates/fo3_physics/src/wb3_e.rs — NEW (vv-26 @ 17fba73)
- crates/fo3_physics/src/wb4_d.rs — NEW (vv-26 @ 17fba73)
- crates/fo3_physics/src/wb4_f.rs — NEW (vv-26 @ 17fba73)
- crates/fo3_physics/src/wb4_n.rs — NEW (vv-26 @ 17fba73; includes the
  52e8abf packed-yzDisjoint fix for 00991ee0)
- crates/fo3_physics/src/wb4_p.rs — NEW (vv-26 @ 17fba73; the VV-26F
  sweep_raycast implementation for 009949b0)
- crates/fo3_physics/src/b053_axis_sweep2.rs — NEW (from b053 @ 21cb66d;
  carries build_aabb_cache for 009982c0, the only real implementation
  of that row per VV-26)
- crates/fo3_physics/src/b053_axis_sweep.rs — NEW, TYPE-ONLY extraction:
  b053_axis_sweep2's sole dependency on its sibling module is the two
  data types SweepEntry and SweepNode; only those two definitions were
  taken verbatim from b053 @ 21cb66d. NO b053 function bodies were
  integrated (in particular not the regressed b053 insert_pair).
- lib.rs: blank line + 13 `pub mod` lines appended at the END on both
  trees; verified by tail read-back before each test/commit (the cmd
  echo append left a trailing space on each appended line — cosmetic,
  read-back confirmed all 13 registrations present, count 1 each).
- Tests are inline in the payload files (46 inline tests across the
  vv-26 modules; the b053 files carry none). No separate tests file.
- No decompiler identifiers (FUN_/DAT_) in any payload file
  (grep-verified, 0 hits).
- Transfer: 13 explicit-path scp copies per tree (options inline and
  quoted), staged from git blobs under
  step2-verify-coord/ledger-reflect-67/payload/.

## Hash proof (blob-based, per standing HASH RULE)
| file | SHA-256 (git blob) | git blob id |
|---|---|---|
| nb5_e.rs | 852c6f84e51c4c9f5c686c5027781d5de8cb971b7845e9c5fa7b115e3554b9c9 | 962a6a6a29412a93d0791df81338733a5d43795e |
| physics_agents5.rs | 7299976a97ae3109536ed59a9b2c5b4f2fc1de6fde0f7bbdec5e145527a24b69 | 3c5a89eed9ea82e1108ff37b8eafb6c1da6099d6 |
| physics_small.rs | 14659010ef21cafc0ae39035a91b0cceaf0c73cd4067588b6b99e0c348f6b25c | 39e82867a1be32099968cd91d977c982160f1b61 |
| wb1_e.rs | 9d8f212a23971ae393346ba8081c131882584e83981cc1e45c657bef9d660c58 | 403d6d112832fd5b2ad9e3fba11b9a9496af940c |
| wb2_d.rs | ef5edc6810ba1a9d4d5e80ae0f7efd786f3a70e9da9a6cf552c9b321794f57bb | 603514255d7eca1c77f96e3030d870ae02049f3f |
| wb2_e.rs | e01f5aa501c611d6123e851b05f67b6d5028b6110eaa972192af03a9cc543a35 | 38448974c5557f76e65885e59b036d809d81357d |
| wb3_e.rs | 767a8d7c0f10e4aa6901e385019ad9b356456cf1bd65286634790c573b1e7a8f | 2b13599f5096a07400bfcd5120247eeb228932fd |
| wb4_d.rs | edfe5b81875509598d06800a85e772bb719600680ea7e198337e3c51bd7e708c | 7c483352feae19c69afd4004db70143f238f3071 |
| wb4_f.rs | c445a7ff79d4464ba9e1e8b2e70629894dc5a19473b7667bbf4c69d1fc75b801 | 9c1128f5c0a456bf0483715de6eae6ca5c272d4c |
| wb4_n.rs | e9fa3929179f255f3f15d253c49872dd4ed219dc3e31e577cf591a89814fcf93 | b6f5887a569f53f6285e7ab001c0a223fe59ecdf |
| wb4_p.rs | 1b811ee39c781a607704f97285290259a5c1f33607ad4154e7254c79fff0d99d | 020b084c66a6f3cbd28d5836eb72b52311b33d28 |
| b053_axis_sweep2.rs | d20377b1abe3caadfdc684d7fc11bff83e025eb95c71dc3dcef78be0e8d10ede | 5309ddf9f76691e15446283a0bf952815f5612f6 |
| b053_axis_sweep.rs (types-only) | 4c9305f84a71e88f3fc6c7e080f46626be58486685b7c869a51196f9a38712c5 | (new file; types verbatim from b053 @ 21cb66d) |
PC worktree Get-FileHash after scp matched all 13 hashes exactly.
Git blob ids identical in source (17fba73 / 21cb66d), integrate (369c3a0)
and main (b727ba7) for all 12 full payload files.

## PC scoped test (SSH session 0, windowless; judged by "test result: ok")
Run on BOTH trees (integrate before its commit, main before its commit):
- `cargo test --offline -p fo3_physics` → all suites **test result: ok,
  0 failed** on each tree (lib 254 passed — MG-22's 208 + this payload's
  46 inline tests — plus 14 / 7 / 1 / 2 / 0 across the integration and
  doc suites).

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **369c3a0** "integrate hkp3axissweep.cpp (ledger-G200,
  20 rows verified)" on top of 0426b8a. 14 files, +12,293.
- main: **b727ba7** "merge to main: src/havok/physics/collide/broadphase/
  3axissweep/hkp3axissweep.cpp (ledger-G200, 20 rows verified)", on top
  of 308fe74. Same payload replay (14 files, +12,293).
- Push pending after: **6 commits** over origin/main (verified by
  `git rev-list --count origin/main..main` = 6, exactly as expected).
  NOT pushed in this job (push is a separate build-lane step).
- PC tree left on branch `integrate` @ 369c3a0, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-67/reflect_mg23_g200.py
  (log: reflect_mg23_g200.log; change log: change_log_mg23_g200.tsv;
  backup: backup-before/ledger-G200.tsv.mg23-pre; payload copies under
  ledger-reflect-67/payload/).
- ledger-G200.tsv: exactly the 20 VV-26 queue row IDs flipped field 5
  → 合格 (all from 関数がない未実装; the script aborts on any other
  starting state or any changed-set mismatch). The base file's already-
  合格 row (009917f0) and 現代化層 row (009a7dd0) and all other files'
  G200 rows untouched.
- Full-chunk recount in the same step: **global PASS 7,547 → 7,567**
  (+20 exactly). Census after: base file 合格 17 / 現代化層 1; ehsc
  variant 合格 2; nogs variant 合格 1; rtm variant 合格 1 — the file's
  20 queue rows are all 合格. Agrees.

## Bottom line
hkp3axissweep.cpp is fully merged: payload blob-identical in integrate
(369c3a0) and local main (b727ba7), scoped PC tests green on both trees
(fo3_physics all suites ok, 0 failed), 20 G200 rows flipped, global
PASS 7,547 → 7,567 proven by recount. The integrated InsertPair is the
nb5_e form; no b053 function code was integrated. No GitHub push in
this job. State (a) only.
