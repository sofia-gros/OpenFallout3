# S2-MG-29 STATUS — merge lane: nimemstream.cpp (ledger-G074, 5 in-scope rows)

Date: 2026-12-07 19:08– JST
File: src/gamebryo2.2/corelibs/nisystem/nimemstream.cpp (ledger-G074 lines 40–45)
Rows in scope (5): 0089ffb0 seek_relative / 008a0010 write / 008a00a0 read /
008a0100 read_swap / 008a01c0 SetSwapMode — all judged (a) drafted-match
element-by-element by VV-46, scoped tests green on VM (2+2+4+3).
Row NOT touched: 0089ffd0 scalar deleting destructor — ledger 現代化層.
State after this job: **(a) 部品として検証済み (main accumulation
only)** — not (b); no live call path from the running tree (int6)
into these MemStream functions was confirmed per the CALL-01
standard, and (b) requires a later build-lane swap-in + build check
against the run tree.

Owner pre-authorization applied: this project's own git/builds/tests
are pre-authorized (2026-11-26 standing; reaffirmed 2026-12-07 14:57 /
18:35 / 18:39). No execution-risk stop yet; any flag will be recorded
here precisely and read-only parts continued.

## Pre-state (VM side, verified by MG-29)
- Proof record: S2-VV-46-STATUS.md — all 5 rows (a) drafted-match;
  draft in vm-drafts/wv-res branch `wv-res`; VV-46 clone draft files
  byte-identical to step2-scratch-wv-res crate copies.
- Draft mapping (drafted.tsv + VV-46):
  0089ffb0 -> fo3_physics wb1_b::MemStreamState::seek_relative
  008a00a0 -> fo3_physics wb1_b::MemStreamState::read
  008a0100 -> fo3_physics wb2_b::mem_stream_read_swap
  008a0010 -> fo3_gamebryo_core wb3_b::mem_stream_write
  008a01c0 -> fo3_gamebryo_core nb5_c::mem_stream_set_swap_mode
- Clone blobs @ vv-46/clone HEAD 00f5e5d (branch wv-res):
  wb1_b.rs d3358eebdf8753a11025a799dc9462b5b5fac152
  wb2_b.rs 02052f9facc4733f31d5ad93f84ca197e05cdcc9
  wb3_b.rs 711b46bdfda07e87c7b1055baa201cc8e76d1e82
  nb5_c.rs 2b89bf2f850b2bab84a3e8473ef0c43574fd5764
- Ledger pre-state (direct read of audit/chunks/ledger-G074.tsv):
  all 5 in-scope rows field 5 = 関数がない未実装; 0089ffd0 = 現代化層.
- CORR-06 watch: at lane start its reflect (ledger-reflect-75) exists
  as script but log is empty and G008 row 00ae2490 still reads 合格 —
  CORR-06 has NOT landed yet. Live recount at flip time will govern.

## PC pre-state (verified by MG-29 before acting)
- A:\Project\openfo3-integrate on branch integrate @ 7674f55
  (MG-28's commit), local main 2258090, origin/main b727ba7 —
  exactly the brief's stated state; working tree clean (0 changes).
  Push pending = 4 commits (coordinator's batch, NOT this lane's).
- The 4 draft module files were ABSENT on both PC branches
  (ls-tree empty) and no mem_stream code exists in the PC trees
  under any name (scoped ls-tree + directory listings) — new-file
  transfer case (MG-28 shape), modules carried wholesale as the
  verified draft files (MG-27 companion precedent; only this file's
  5 rows flip). The 4 files have no crate:: imports (self-contained).

## Payload
| file | git blob id (@ wv-res) | SHA-256 (staged) | lines |
|---|---|---|---|
| crates/fo3_physics/src/wb1_b.rs | d3358eebdf8753a11025a799dc9462b5b5fac152 | 4dbcaa8583ee3ab1a58e7eaaa8f1b7647795a2dcc8e6ecba7aa0d1fc94e4fcfa | 408 |
| crates/fo3_physics/src/wb2_b.rs | 02052f9facc4733f31d5ad93f84ca197e05cdcc9 | 8446598b35902c080584a77a0685bbc0e428d6eebd90905d8a210421562f73fb | 386 |
| crates/fo3_gamebryo_core/src/wb3_b.rs | 711b46bdfda07e87c7b1055baa201cc8e76d1e82 | fd88b2d2980c4a9a9c51e0d6477f94da5337d01960ded1669363c452b1473b2a | 1493 |
| crates/fo3_gamebryo_core/src/nb5_c.rs | 2b89bf2f850b2bab84a3e8473ef0c43574fd5764 | e782ecd354e9cfc4355863a5b5fd8c9a151111c692712040865a9d5884d877fa | 611 |
Staged under step2-verify-coord/ledger-reflect-76/payload/ via
`git show` from vv-46/clone; blob ids re-verified by hash-object
after staging (all 4 match). No decompiler identifiers in any file
(grep FUN_/DAT_ = 0 hits). lib.rs: `pub mod wb1_b;` + `pub mod
wb2_b;` (fo3_physics) and `pub mod wb3_b;` + `pub mod nb5_c;`
(fo3_gamebryo_core) appended on both PC trees.

## Transfer + PC scoped tests + commits
- Environment note: the PC cargo registry cache/src under
  C:\Users\metal\.cargo\registry was found EMPTY (only
  CACHEDIR.TAG) — MG-28's identical offline test, re-run as a probe,
  failed with "no matching package named `glam`". Something wiped
  the registry between MG-28 (19:1x, green) and MG-29; the first
  MG-29 test run was therefore run ONLINE, cargo re-downloaded the
  locked dependency set, and all later runs used --offline green.
  No project files were affected (Cargo.lock untouched).
- scp to the PC integrate tree (explicit paths, options
  inline/quoted); PC-side certutil SHA-256 matched all 4 staged
  hashes exactly. lib.rs appends confirmed by tail read-back.
- Scoped tests on integrate (direct cargo exe, session 0,
  windowless): wb1_b **2 passed / 0 failed**, wb2_b **2/0**,
  wb3_b **4/0**, nb5_c **3/0** — exactly VV-46's VM counts.
  Logs: A:\Project\mg29_test_int_phys_wb1.log / _wb2.log /
  mg29_test_int_core_wb3.log / _nb5.log.
- Commit on integrate: **6301956** "integrate nimemstream.cpp
  (ledger-G074, 5 rows verified)" on top of 7674f55; 6 files,
  +2,904; working tree clean after.
- Main replay: same 4 files scp'd onto the main checkout (hashes
  re-verified on the PC), same lib.rs appends, scoped tests on
  main: wb1_b **2/0**, wb2_b **2/0**, wb3_b **4/0**, nb5_c **3/0**.
  Logs: A:\Project\mg29_test_main_*.log.
- Commit on main: **0d39296** "merge to main: nimemstream.cpp
  (ledger-G074, 5 rows verified)" on top of 2258090; 6 files,
  +2,904. (PC local only; NOT pushed — coordinator's batch.)
- Blob identity (three-way): all 4 module blobs identical in
  vv-46/clone @ wv-res, PC integrate (6301956) and PC main
  (0d39296) — verified by git ls-tree on both PC branches.
- Push pending after: **5 commits** (`git rev-list --count
  origin/main..main` = 5). No exe rebuild in this job.
- PC tree left on branch `integrate` @ 6301956, working tree
  clean. MG-29's probe scripts under A:\Project root were deleted;
  the scoped-test logs remain there as evidence.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-76/reflect_mg29_g074.py
  (log: reflect_mg29_g074.log; change log:
  change_log_mg29_g074.tsv; backup:
  backup-before/ledger-G074.tsv.mg29-pre; payload copies under
  ledger-reflect-76/payload/).
- ledger-G074.tsv rows 0089ffb0 / 008a0010 / 008a00a0 / 008a0100 /
  008a01c0: field 5 関数がない未実装 → 合格 (script aborts on any
  other starting state). Machine diff vs backup: exactly these
  five lines changed, field 5 only, nothing else. Row 0089ffd0
  verified 現代化層 before and after — untouched.
- Full-chunk recount in the same step: **global PASS 7,574 →
  7,579** (+5 exactly). CORR-06 landed DURING this job: at lane
  start its reflect was script-only (G008 row still 合格, live
  PASS 7,575 after MG-28); by flip time CORR-06 had applied
  (00ae2490 → 関数あるが中身が違う, live PASS 7,574). The delta
  attributable to MG-29 is exactly +5.
- File census after (all G074 rows of the file): 合格 5 /
  現代化層 1 — nimemstream.cpp is **5/5 in-scope**, file complete.
- Completed files (integration-record basis, coordinator's
  counting): MG-29's own effect is **+1** (60 → 61 net live:
  CORR-06's −1 for shadowscenenode took the MG-28 figure of 61
  down to 60, this flip brings it back to **61** / 1,267).

## Bottom line
nimemstream.cpp is fully merged at 5/5 in-scope: the verified
implementation (VV-46 element-level (a) drafted-match on all 5
rows, VM scoped tests green 2+2+4+3) is blob-identical in PC
integrate (6301956) and PC local main (0d39296) — wb1_b
d3358eeb…, wb2_b 02052f9f…, wb3_b 711b46bd…, nb5_c 2b89bf2f…,
all == the wv-res draft; the PC scoped tests are green on both
trees with the same counts (2/2/4/3); the 5 G074 ledger rows are
flipped to 合格 and the global PASS total is 7,579 by raw recount
(+5 over the live post-CORR-06 total of 7,574). Remaining for the
coordinator: push PC local main 0d39296 (5 commits in the batch)
and the exe rebuild in the build cycle. State (a) only.

## Progress log
- 19:08 lane start; VV-46 + MG-26/MG-28 templates read; VM pre-state
  verified (above). PC pre-state check next.
- 19:0x PC pre-state verified exactly as briefed; payload staged +
  blob-verified; registry-wipe found and worked around (online
  first run re-populated the locked deps).
- 19:1x integrate transfer + scoped tests green (2/2/4/3); commit
  6301956.
- 19:1x main replay: transfer, scoped tests green (2/2/4/3),
  commit 0d39296; blob identity verified; tree restored to
  integrate, clean.
- 19:1x ledger flip applied and recount-proven (7,579; CORR-06's
  concurrent −1 measured live). Job complete.
