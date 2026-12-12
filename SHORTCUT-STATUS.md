# Desktop Shortcut Lane — Status

## Task
Wait for Integration Round 4 to complete, build fo3_viewer (release) in A:\Project\openfo3-int4, then create two verified desktop shortcuts:
- `OpenFallout3 Downtown DC.lnk` — args: world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" DCWorld08 17 -8
- `OpenFallout3 Megaton.lnk` — args: world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" MegatonWorld
- Target (both): A:\Project\openfo3-int4\target\release\fo3_viewer.exe
- Working dir (both): A:\Project\openfo3-int4\target\release

## Log
- Lane started. Checked INTEGRATION4-STATUS.md: all 5 merges landed (port/main chain ends at fa42bbd, tree clean), verification in progress — cargo test --workspace running, harness copies prepared. NOT complete yet. Waiting and polling.
- Read-only PC check: int4_cargo_test.log finished, all suites "test result: ok", no failures found (36 ok-suites). Harness verification + publish + COMPLETE write-up still pending in the integration lane. Continuing to wait for the status file to record COMPLETE.
- INTEGRATION ROUND 4 COMPLETE (per INTEGRATION4-STATUS.md FINAL section): port/main tip fa42bbd4eb438c35887004f223f8cb31d10a7179; cargo test --workspace 274 passed / 0 failed / 1 ignored; loadorder 932,168; SCDA DIFFERENTIAL PASS; ctda-eval 65,688/0 fallback; pack-eval PASS; esm census 0 errors for all types; published locally to A:\Project\OpenFallout3 port/main, no push. Proceeding to release build in A:\Project\openfo3-int4.
- BUILD DONE: cargo build --release -p fo3_viewer in A:\Project\openfo3-int4, CARGO_EXIT=0, finished in 1m 20s. Exe confirmed: A:\Project\openfo3-int4\target\release\fo3_viewer.exe (10,122,240 bytes, 2026-12-04 11:18:40).
- SHORTCUTS CREATED + VERIFIED (script: A:\Project\openfo3-re\staging\make_shortcuts.ps1, ASCII-only; read-back via WScript.Shell):
  - C:\Users\metal\Desktop\OpenFallout3 Downtown DC.lnk — Target: A:\Project\openfo3-int4\target\release\fo3_viewer.exe; Args: world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" DCWorld08 17 -8; WorkDir: A:\Project\openfo3-int4\target\release. EXACT MATCH.
  - C:\Users\metal\Desktop\OpenFallout3 Megaton.lnk — Target: same exe; Args: world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" MegatonWorld; WorkDir: same. EXACT MATCH.
- Viewer NOT launched (per brief). No push anywhere.
## LANE COMPLETE
