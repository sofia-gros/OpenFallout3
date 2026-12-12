# S2-BL-EXE51 STATUS — build lane BL-EXE51 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 20:20 JST
Lane: BL-EXE51
Jobs:
- JOB 1: presence check for the wv_b13 payload (MG-40, f3blk_007c0000_o2 lineage, 49 files) in running tree A:\Project\openfo3-int6, integrate tree as positive control. For the record only — flipped set already accounted (a) by MG-40; confirming nothing belongs in (b).
- JOB 2: EXE-51 milestone build in A:\Project\openfo3-int6

## Log
- 20:20 Lane started. Pre-authorization header noted (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). Test-evidence rule noted (2026-12-07 19:49): counts only from log output actually read.
- Context read: S2-BL-EXE50-STATUS.md (method; EXE-50 = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, int6 HEAD 417d80b), S2-MG-40-STATUS.md (342 rows flipped; payload = crates/fo3_combat/src/lib.rs `pub mod wv_b13;` + wv_b13/{mod.rs + 47 modules a..av}, 49 files +16,094/-0; PC integrate 983be00, PC local main ed54ac3; tests green both; PASS 8,081, file does NOT complete: 349/3/1 of 353).
- Confirmed counts per brief: PASS 8,081 / バグ修正済み 8 / completed files 86/1,267 / (b) 8 / (a) 76 / push pending 15.
- JOB 1 DONE (below).
- JOB 2 DONE (below).

## JOB 2 — DONE: EXE-51 built, byte-identical to EXE-50
- Preserve FIRST: copied fo3_viewer.exe -> fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified; re-verified after build: unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer (script ~/workspace/openfallout3/bl-exe51_build.ps1; output copy ~/workspace/openfallout3/bl-exe51_build_out.txt).
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 0.83s` (52 warnings, no errors). Cargo found tree up-to-date (HEAD unchanged), no recompilation.
- EXE-51: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-50: YES (same size, same SHA-256).
- Post-build: HEAD still 417d80b, git diff --name-only HEAD = empty.
- Exe NOT launched (build-verified only). Nothing pushed. Ledger not edited. No visible windows (SSH/PowerShell hidden session 0).

## Summary
- JOB 1: wv_b13 payload ABSENT in int6 (dir Test-Path False, lib.rs 0 registrations, all spot identifiers 0 git-grep hits), present in integrate control (48 files, `pub mod wv_b13;`, identifiers present). Nothing from MG-40 set belongs in (b); totals unchanged (b) 8 / (a) 76.
- JOB 2: EXE-51 milestone complete; byte-identical to EXE-50 because int6 HEAD (417d80b) did not change (MG-40 merged to integrate/main only, not int6). Prev preserved and verified.
- Confirmed counts: PASS 8,081 / バグ修正済み 8 / completed files 86/1,267 / (b) 8 / (a) 76 / push pending 15.
Finished: 2026-12-07 20:2x JST
State: COMPLETE

## JOB 1 — DONE: wv_b13 payload ABSENT in int6 (nothing belongs in (b))
Evidence (from bl-exe51_check_out.txt output actually read; script ~/workspace/openfallout3/bl-exe51_check.ps1, run via ssh-pc PowerShell EncodedCommand):
- int6: Test-Path A:\Project\openfo3-int6\crates\fo3_combat\src\wv_b13 = False. fo3_combat lib.rs wv_b13 hits = 0 (lib len 4,066, SHA-256 1BA1DF927958…). git grep over int6 crates: wv_b13 = 0 hits; all 6 spot identifiers = 0 hits (flagged_projectile_new, grenade_projectile_new, timed_trigger, attach_node_transform, body_part_arrays_new, find_target_in_range).
- Positive control integrate @ 983be00: wv_b13 dir exists, 48 .rs files, total 578,364 bytes (mod.rs 1,084 / 025C6E72FA0E…; a.rs 7,618 / 396D48244F67…; u.rs 20,484 / CC1999955862…; ar.rs 48,122 / 62467D2D3034…; av.rs 15,302 / 7C2CF6E4F657…). lib.rs has exactly 1 hit `pub mod wv_b13;` (len 4,057, SHA-256 691D92ED6AC9… = MG-40 merged lib). git grep identifiers present (flagged_projectile_new 2, grenade_projectile_new 2, timed_trigger 3, attach_node_transform 2, body_part_arrays_new 1, find_target_in_range 2).
- Conclusion: verified payload is NOT in the running tree int6, so nothing from the MG-40 flipped set belongs in (b). Totals unchanged: (b) 8 / (a) 76 (flipped set already accounted (a) by MG-40).
- int6 pre-state: HEAD 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b), git status only pre-existing untracked files (int31–int35 logs, target-int* dirs), NO tracked modifications. Current exe before build = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C = EXE-50 exactly.
