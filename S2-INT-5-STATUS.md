# S2-INT-5 Integration Status (round 5)
Started: 2026-12-05 11:17 JST (dispatch time)
Integration tree: A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD 59029a27b525a733d75b3b84ae578d52b60d382a (INT-4 final)
Merge set (capped, exactly these, nothing beyond):
- w01 (A:\Project\openfo3-s2-w01, branch port/s2-w01) through 125d77d35c1b14f9706995abf136de45f8eb9f8e (NEXT26 cap; exclude NEXT27 unflipped WIP beyond it)
- w05 (A:\Project\openfo3-s2-w05, branch port/s2-w05) through 9bdfd5e (CA-29 cap; exclude 9c68a29 CA-30 unflipped)
Merge order: w01, then w05. Smoke check after merges: cargo check -p fo3_esm -p fo3_ui -p fo3_nif (CARGO_BUILD_JOBS=3, cargo = C:\Users\metal\.cargo\bin\cargo.exe, target dir int6's own on A:). NO exe build in this lane (EXE-5 separate).
Expected contained verified-PASS census after this round: 3,075 (2,990 + CA-27 25 + NEXT26 10 + CA-28 25 + CA-29 25).
Status: COMPLETE.

## Smoke check
- Telemetry before smoke: RAM 30.1% used, GPU 41.07 C / 0% util, A: free 109.85 GB, C: free 33.74 GB (both >=30 GB floor). No other cargo/rustc processes active.
- `cargo check -p fo3_esm -p fo3_ui -p fo3_nif` (CARGO_BUILD_JOBS=3 via PowerShell env assignment, cargo = C:\Users\metal\.cargo\bin\cargo.exe, target dir = int6's own on A:, windowless via SSH session 0): **PASS, exit code 0**, finished in 5.59s; 0 error lines in log (A:\Project\openfo3-re\staging\int5-check.log on PC). Warnings only: pre-existing manifest unused-dependency warning (fo3_gamebryo_core in fo3_nif). NO integration-only compile errors.
- No tests run in this lane (compile smoke only, per brief); no ledger rows flipped; no exe built; fo3_viewer.exe untouched (EXE-5 is a separate lane).

## FINAL RESULT (S2-INT-5, 2026-12-05)
- Integration branch port/int-20261205 in A:\Project\openfo3-int6: **FINAL HEAD 35293f58b9b1bd7ebdfb94faa60c7245385c25d2**, tree CLEAN, NO MERGE_HEAD (re-verified after smoke check).
- 2/2 capped stacks merged, 2 merge commits, **0 conflicts**.
- Caps respected: both caps are ancestors of HEAD; excluded 6b0d64a (w01 NEXT27) and 9c68a29 (w05 CA-30) are NOT ancestors.
- Contained verified-PASS census after this round: 3,075 (2,990 + CA-27 25 + NEXT26 10 + CA-28 25 + CA-29 25), per brief accounting.
- No pushes, no GitHub writes.

## Post-merge verification
- Ancestor checks vs final HEAD: caps YES (125d77d, 9bdfd5e); excluded NOT ancestors — OK: 6b0d64a334861782648036fd7aa4102465e2b92f (w01 NEXT27), 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc (w05 CA-30).
- No conflict markers in crates/ (git grep '^<<<<<<<' = no matches).
- Temporary refs/int5/* fetch refs removed; HEAD unchanged.
- Process check before merges: no cargo/rustc/git processes running on PC at check time.

## Merges landed
- w01 125d77d35c1b14f9706995abf136de45f8eb9f8e (NEXT26, CAPPED) -> merge commit 0b4a23100770c299d1c5e1085da27644b112cbff (CLEAN, no conflict; tagged_holders.rs +697)
- w05 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8 (CA-29, CAPPED) -> merge commit 35293f58b9b1bd7ebdfb94faa60c7245385c25d2 (CLEAN, no conflict; fo3_ui lib.rs auto-merged, setting_collection.rs +893)

## Conflicts
- NONE so far. Zero conflicts in both merges.

## Log
- 11:17 JST: status file created; INT-3/INT-4 records read (both prior rounds: zero conflicts, caps fetched from sibling worktrees into temporary refs, merged in order w01 then w05).

## Pre-merge verification (2026-12-05, PC read-only)
- No cargo/rustc/git processes running on PC at check time — nothing live against int6. PASS.
- int6: branch port/int-20261205, HEAD 59029a27b525a733d75b3b84ae578d52b60d382a (matches expected INT-4 final), `git status --porcelain` EMPTY (clean), NO MERGE_HEAD.
- Telemetry before: RAM 29.2% used, GPU 40.62 C / 1% util, A: free 109.87 GB, C: free 34.43 GB (both >=30 GB floor).
- Source worktrees clean (porcelain empty), caps verified:
  - w01 (port/s2-w01): cap 125d77d35c1b14f9706995abf136de45f8eb9f8e "S003 NEXT26: queued record stack flush, group record begin, pending block write, tracker register, attached drain, file map cleanup, version check". Branch HEAD is 6b0d64a334861782648036fd7aa4102465e2b92f (NEXT27 WIP, EXCLUDED — merge the cap commit only, never the branch tip).
  - w05 (port/s2-w05): cap 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8 "fo3_ui: add twenty-ninth block of setting initializers (725 total)" (CA-29). Branch HEAD is 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc (CA-30, EXCLUDED — merge the cap commit only).
