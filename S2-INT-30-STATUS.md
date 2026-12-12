# S2-INT-30 — PC integration lane (BESPOKE lineage + L264 test slice into int6)

Started: 2026-12-05 23:20 JST
Machine: Gros's Windows PC (DESKTOP-RF3JTNI) via ssh-pc.sh, windowless only
Tree: A:\Project\openfo3-int6, branch port/int-20261205
Expected pre-HEAD: acfd3e1d5587c6a1ce7a1e7c583ca73732b63bfd, tree clean

## Stages
- [x] Pre-state verification: HEAD acfd3e1d5587c6a1ce7a1e7c583ca73732b63bfd OK, branch port/int-20261205 OK, tree clean OK. Disk: C: 32.5 GB free, A: 114.8 GB free (both >30 GB floor; C: is close — monitoring).
- [x] Pre-merge name-list capture: 325 tests listed (A:\tmp\int30-pre-list.txt on PC). Both merge commits were absent from int6 repo; fetched from sibling worktrees A:\Project\openfo3-s2-w64 (port/s2-w64) and A:\Project\openfo3-s2-w66 (port/s2-w66). BESPOKE lineage verified: 353a664 -> e7f2dc5 -> a6f2b4e on top of acfd3e1.
- [x] Merge 1 DONE: L264 bc76ca0 merged clean, merge commit ffb9203e087861d8275f59617742c242eabe6d29, extra_data.rs +122/-0. Smoke: fo3_gamebryo_core 330 passed / 0 failed. Name-list: pre 325 -> post 330, lost = 0.
- [!] Merge 2 CONFLICT — ABORTED per conflict rule, NOT hand-resolved. HEAD restored to ffb9203e087861d8275f59617742c242eabe6d29, tree clean. Awaiting coordinator decision on resolution shape (INT-28 precedent).
  - Conflicted path (only one): crates/fo3_gamebryo_core/src/extra_data.rs
  - Single content-conflict hunk in the conflicted working file: markers at lines 12195 (<<<<<<< HEAD), 12314 (=======), 13144 (>>>>>>> a6f2b4e).
  - Shape: pure EOF append-vs-append collision. Both sides append new #[cfg(test)] modules immediately after the same anchor (closing brace of the preceding test module, ~line 12192).
    - HEAD side (118 lines, from merge 1 / L264): `#[cfg(test)] mod add_link_position_tests { ... }`
    - BESPOKE side (829 lines): `#[cfg(test)] mod bespoke_get_or_create_tests { ... }` followed by `#[cfg(test)] mod bespoke7_get_or_create_tests { ... }`
  - No other files conflicted; the BESPOKE body changes auto-merged (only this hunk conflicted).
  - Suggested shape for coordinator (NOT applied): sequential concatenation of the three test modules at EOF — the modules are independent, no shared items observed.
- [ ] Final full crate smokes — NOT RUN (merge 2 incomplete; tree sits at post-merge-1 HEAD ffb9203)
- [ ] Contained accounting: expected 5,381 + 55 = 5,436. Landed so far: L264 +1 only -> contained at current HEAD = 5,382. Remaining +54 (BESPOKE-6 22 + BESPOKE-6-2 2 + BESPOKE-7 30) pending merge 2.

## Log
- Lane started; verifying pre-state on PC.
- Pre-state OK. Fetched both commits from sibling worktrees.
- Merge 1 (L264) clean: ffb9203e087861d8275f59617742c242eabe6d29. Smoke 330/0, name-list lost=0.
- Merge 2 (BESPOKE a6f2b4e) CONFLICT in extra_data.rs (single EOF test-module append hunk, detailed above). Merge ABORTED per rule; HEAD back at ffb9203, clean.
- Telemetry at abort: C: 32.5 GB free, A: 114.8 GB free (both above 30 GB floors).
- STOPPED here per conflict rule — coordinator to decide resolution shape. Final smokes and EXE gate not reached.
