# S2-MG-28 STATUS — merge lane: niparticleinfo.cpp (ledger-G072, 2 remaining rows)

Date: 2026-12-07 19:04– JST
File: src/gamebryo2.2/corelibs/niparticle/niparticleinfo.cpp (ledger-G072)
Rows: G072:421 00ad16b0 (ctor) / G072:423 00ad1770 (LoadBinary) — the file's
remaining rows; G072:422 Equals already PASS (RA-49 + TEST-03).
State after this job: **(a) 部品として検証済み (main accumulation
only)** — not (b); no live call path from the running tree (int6)
into these particle-info functions was confirmed per the CALL-01
standard, and (b) requires a later build-lane swap-in + build check
against the run tree.

Owner pre-authorization applied: running builds, tests and git on this
project's worktrees is pre-authorized by the owner (2026-12-07 14:57 /
18:35 / 18:39 JST). No execution-risk stop has occurred in this job
(to be updated if one does).

## Pre-state (verified by MG-28 before acting)
- Proof records read: S2-RA-55-STATUS.md — independent element-level
  PASS on rows 421 (00ad16b0 ctor) + 423 (00ad1770 LoadBinary) @
  718363b, with RA-55's own independent write-check of the canon
  global confirmed (canon never writes it; ctor default provably
  (0,0,0)). S2-TEST-06F-STATUS.md — scoped leg green 6/6 @ 718363b
  (ra-55/clone, `cargo test -p fo3_gamebryo_core particle_info`).
  Row 422 (00ad16f0 Equals): RA-49 element PASS + TEST-03 green 3/3
  @ d3f1ff2 (the parent commit of 718363b; the Equals body is carried
  unchanged into 718363b's particle_info.rs, whose 6 tests include
  the 3 Equals tests — all green in TEST-06F).
- Verified implementation: ra-55/clone HEAD = 718363b "VV-42:
  implement niparticleinfo.cpp remaining 2 rows (G072:421 ctor,
  G072:423 LoadBinary)", parent d3f1ff2. Module:
  crates/fo3_gamebryo_core/src/particle_info.rs, blob
  9e1b8bf3a667b134a2f7b34d2ffa7bce16fc04c3, 296 lines, no decompiler
  identifiers (grep FUN_/DAT_ = 0 hits). Clone lib.rs registers
  `pub mod particle_info;` (line 14).
- Ledger pre-state (G072, verified by direct read of
  audit/chunks/ledger-G072.tsv): ALL THREE rows of the file are still
  field 5 = 関数がない未実装 — line 421 (00ad16b0), line 422
  (00ad16f0), line 423 (00ad1770). No earlier lane flipped any of
  them (no particle_info in any S2-MG-* record; no change_log entry
  for 00ad16f0). So the flip set for file completion is all 3 rows
  (expected delta +3); the brief's "remaining rows" = RA-55's two
  newly proven rows plus 422, whose proof (RA-49 + TEST-03) predates
  but was never reflected.
- PC pre-state (verified 19:0x by MG-28): A:\Project\openfo3-integrate
  on branch integrate @ 4d3ad7d (MG-27's commit), local main b71c6b7,
  origin/main b727ba7 — exactly the brief's stated state; working
  tree clean (0 changes); push pending = 3 commits (coordinator's
  batch, NOT this lane's). particle_info.rs is ABSENT on both PC
  branches (ls-tree empty); PC lib.rs has no particle_info
  registration (tail = b010_shader_a/b, b010_geometry_a/d).

## Payload — NOT yet on PC; transfer required
| file | git blob id (@ 718363b) | SHA-256 (staged) | lines |
|---|---|---|---|
| crates/fo3_gamebryo_core/src/particle_info.rs | 9e1b8bf3a667b134a2f7b34d2ffa7bce16fc04c3 | bf658bc18eacd562da6c2c949cef39f158eada45246ee820a6923d48ebdd191b | 296 |
Staged under step2-verify-coord/ledger-reflect-74/payload/; blob id
re-verified by hash-object after staging (9e1b8bf3…). lib.rs:
`pub mod particle_info;` to be appended on both PC trees (each tree
edited on its own content, per MG-25).

## Transfer + PC scoped tests + commits
- scp to the PC integrate tree (explicit path, options inline/quoted);
  PC-side Get-FileHash SHA-256 matched the staged hash exactly
  (bf658bc1…). lib.rs: blank line + `pub mod particle_info;` appended
  at the end; tail read-back confirmed.
- Scoped test on integrate (direct cargo exe, session 0, windowless):
  `cargo test --offline -p fo3_gamebryo_core particle_info` → lib
  suite **test result: ok. 6 passed; 0 failed** (1149 filtered out);
  other suites 0 tests, all ok. Log: A:\Project\mg28_test_int.log.
- Commit on integrate: **7674f55** "integrate niparticleinfo.cpp
  (ledger-G072, 3 rows verified)" on top of 4d3ad7d; 2 files, +298;
  working tree clean after.
- Main replay: same file scp'd onto the main checkout (hash
  re-verified on the PC: bf658bc1…), same lib.rs append, scoped test
  on main: **test result: ok. 6 passed; 0 failed** (979 filtered
  out); other suites 0 tests, all ok. Log: A:\Project\mg28_test_main.log.
- Commit on main: **2258090** "merge to main: niparticleinfo.cpp
  (ledger-G072, 3 rows verified)" on top of b71c6b7; 2 files, +298.
  (PC local only; NOT pushed — the push is the coordinator's batch.)
- Blob identity (three-way): particle_info.rs 9e1b8bf3… identical in
  ra-55/clone @ 718363b, PC integrate (7674f55) and PC main (2258090)
  — verified by git ls-tree on both PC branches.
- Push pending after: **4 commits** (`git rev-list --count
  origin/main..main` = 4). No exe rebuild in this job.
- PC tree left on branch `integrate` @ 7674f55, working tree clean.

## Progress log
- 19:04 lane start; proof records read (RA-55 PASS both rows @ 718363b,
  TEST-06F scoped green 6/6 @ 718363b).
- 19:0x pre-state verified (clone, ledger 3 rows unflipped, PC state
  exactly as briefed); payload staged + hash-verified.
- 19:1x integrate transfer + scoped test green (6/6); commit 7674f55.
- 19:1x main replay: transfer, scoped test green (6/6), commit
  2258090; blob identity verified; tree restored to integrate, clean.
- 19:2x ledger flip applied and recount-proven (7,575). Job complete.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-74/reflect_mg28_g072.py
  (log: reflect_mg28_g072.log; change log: change_log_mg28_g072.tsv;
  backup: backup-before/ledger-G072.tsv.mg28-pre; payload copy under
  ledger-reflect-74/payload/).
- ledger-G072.tsv lines 421 / 422 / 423, rows 00ad16b0 / 00ad16f0 /
  00ad1770: field 5 関数がない未実装 → 合格 (script aborts on any
  other starting state). Machine diff vs backup: exactly these three
  lines changed, field 5 only, nothing else.
- Full-chunk recount in the same step: **global PASS 7,572 → 7,575**
  (+3 exactly). The 7,572 starting point is the live total after
  MG-27's flip (which already included CORR-04's reclassification);
  the delta attributable to MG-28 is exactly +3.
- File census after (all G072 rows of the file): 合格 3 of 3 —
  niparticleinfo.cpp is **3/3**, file complete.
- Completed files (integration-record basis, coordinator's
  counting): **60 → 61** / 1,267.

## Bottom line
niparticleinfo.cpp is fully merged at 3/3: the verified
implementation (718363b lineage: VV-42 ctor + LoadBinary, VV-39
Equals; RA-55 element-level PASS on the two remaining rows with its
independent write-check confirmed, RA-49 PASS on Equals; TEST-06F
scoped leg green 6/6, TEST-03 green 3/3 for Equals) is
blob-identical in PC integrate (7674f55) and PC local main (2258090)
— particle_info.rs 9e1b8bf3… == 718363b; the PC scoped test is green
on both trees (particle_info filter 6/6 — exactly the file's 6
tests); the 3 G072 ledger rows are flipped to 合格 and the global
PASS total is 7,575 by raw recount (+3 over the live 7,572).
Remaining for the coordinator: push PC local main 2258090 (4 commits
in the batch incl. MG-25's 9827865, MG-26's aa87b30, MG-27's
b71c6b7, over origin/main b727ba7) and the exe rebuild in the build
cycle. State (a) only. Note for the record: the flip set is 3 rows,
not 2 — row 422's RA-49/TEST-03 proof was complete earlier but had
never been reflected in the ledger, so all three rows moved in this
one flip and the file completes here.
