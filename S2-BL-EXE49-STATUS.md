# S2-BL-EXE49 STATUS — build lane BL-EXE49 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 19:53 JST
Lane: BL-EXE49
Jobs:
- JOB 1: (a)/(b) determination for shadowscenenode.cpp (CALL-01 strengthened standard)
- JOB 2: EXE-49 milestone build in A:\Project\openfo3-int6

## Log
- 19:53 Lane started.
- Pre-authorization header noted: project git/build/test work pre-authorized (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). Flagged own-output notices will be recorded precisely and work continued.
- Test-evidence rule noted (2026-12-07 19:49): counts only from log output actually read.
- Context read: S2-BL-EXE48-STATUS.md (method + EXE-48 = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, int6 HEAD 417d80b), S2-MG-37-STATUS.md (shadowscenenode.cpp re-completed; payload = crates/fo3_render/src/shadow_scene.rs, blob 0daa99c9, PC integrate b219f17, PC main 9ad65e5; MG-37 recorded (a) only, (b) determination belongs to build lane; pre-revert (b) revoked by CORR-06, must NOT be restored on that basis).
- Running totals before this job (per brief): (b) 8 / (a) 55 — shadowscenenode NOT yet counted in either. Confirmed counts: PASS 7,716 / バグ修正済み 8 / completed files 66/1,267 / push pending 12.
- JOB 1 in progress: checking shadow_scene.rs presence in int6, lib.rs registration, identifier searches; integrate tree as positive control.
- JOB 2 pending: preserve previous exe as fo3_viewer_prev.exe first, then release build from int6.

## JOB 2 — DONE: EXE-49 built, byte-identical to EXE-48
- Pre-state VERIFIED: int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — unchanged from EXE-48; git status --porcelain showed NO tracked modifications. Current exe before build = 10,957,312 bytes, SHA-256 3B72F138...B100EC25C = EXE-48 exactly.
- Preserve FIRST: copied fo3_viewer.exe -> fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified. Prev re-verified after build: unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 0.83s` (52 warnings, no errors). ssh wrapper exit was 1 due to warning output on stderr, not a build failure (same pattern as EXE-48). Cargo found tree up-to-date (HEAD unchanged), no recompilation; exe mtime still 2026-12-07 16:32:59.
- EXE-49: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-48: YES (same size, same SHA-256).
- Post-build: HEAD still 417d80b, git diff --name-only HEAD = empty.
- Exe NOT launched (build-verified only). Nothing pushed. Ledger not edited. No visible windows (SSH/PowerShell hidden session 0).

## Summary
- JOB 1: shadowscenenode.cpp = (a) only — shadow_scene.rs exists in int6 and is module-registered there, but int6's copy is the OLD audit-era form (SHA-256 E08ECB12..., 101,551 bytes, EligibilityListItem/test_accepts present, all VV-60 identifiers absent), NOT the verified payload (integrate: SHA-256 BF3E20DA..., 120,469 bytes, blob 0daa99c9). Payload presence fails under CALL-01 strengthened standard; additionally no viewer reference to the module exists in int6 fo3_viewer. Pre-revert (b) not restored. Updated totals: (b) 8 / (a) 56.
- JOB 2: EXE-49 milestone complete; byte-identical to EXE-48 because int6 HEAD (417d80b) did not change (MG-37 merged to integrate/main only, not int6). Prev preserved and verified.
- Confirmed counts (per brief/MG-37): PASS 7,716 / バグ修正済み 8 / completed files 66/1,267 / push pending 12.
Finished: 2026-12-07 ~20:0x JST
State: COMPLETE
- 19:5x JOB 1 evidence gathered (see JOB 1 section below): file shadow_scene.rs EXISTS in int6 but is the OLD audit-era form (SHA-256 E08ECB12..., 101,551 bytes — exactly the pre-fix PC form MG-37 identified), NOT the verified payload (SHA-256 BF3E20DA..., 120,469 bytes in integrate). New-payload identifiers absent in int6; old-form identifiers present. Verdict (a) only.

## JOB 1 — DONE: verdict (a) only for shadowscenenode.cpp
Presence evidence (CALL-01 strengthened standard: (b) requires the file's verified payload PRESENT in int6 AND confirmed live call path from running viewer):
- Test-Path A:\Project\openfo3-int6\crates\fo3_render\src\shadow_scene.rs = True; control A:\Project\openfo3-integrate\... = True. File name present in both.
- BUT content differs decisively: int6 file SHA-256 = E08ECB12144CC229192E47268A14D26AF518AA23B8E0D7157F272EEA98C3C1F1, 101,551 bytes — identical to the OLD audit-era form MG-37 recorded as the PC pre-fix working-tree hash (e08ecb12...). Integrate file SHA-256 = BF3E20DA2171C4A2A983ABB0DD9B30B7207D9271F9C6F7084A35F838BE9C4EDE, 120,469 bytes — exactly the VV-60 verified payload (blob 0daa99c9). The payload that earned PASS is NOT in int6.
- Per-identifier counts in shadow_scene.rs (Select-String, int6 vs integrate control):
  - EligibilityJudge: int6=0, integrate=9
  - RectangleClip: int6=0, integrate=9
  - check_proc_state_and_plane: int6=0, integrate=7
  - process_target_if_eligible: int6=1 (old signature), integrate=7
  - EligibilityListItem: int6=2, integrate=0 (old-form type VV-60 deleted)
  - test_accepts: int6=2, integrate=0 (old-form dead field VV-60 deleted)
- Module registration: int6 fo3_render\src\lib.rs HAS `pub mod shadow_scene;` + pub use of ShadowSceneNode etc. (same lines as integrate) — registration alone does not satisfy the standard; the registered module is the old content.
- Viewer call path: scoped findstr in A:\Project\openfo3-int6\crates\fo3_viewer\src\*.rs for shadow_scene / ShadowSceneNode / EligibilityJudge / RectangleClip -> no lines (viewer does not reference the module directly at all).
Conclusion: the verified payload (VV-60 b499117 content) is absent from the running tree — int6 still runs the pre-fix audit-era form whose row 00ae2490 was the "中身が違う" defect itself. Payload presence FAILS, so no (b). Verdict (a) only, decided fresh (pre-revert (b) NOT restored). Updated totals: (b) 8 / (a) 56 (shadowscenenode counted now in (a)).
