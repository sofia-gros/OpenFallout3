# S2-BL-EXE69 STATUS — build lane BL-EXE69 (OpenFallout3 step 2 / 手順⑦)

Started: 2026-12-08 07:59 JST
Lane: BL-EXE69
Job: EXE-69 milestone build in A:\Project\openfo3-int6 (統合のたびの exe 更新、オーナー指示) — MG-64 integrate=f57ea38 / main=e8db0e2, GitHub push済み

## Log
- Pre-authorization header noted (owner standing 2026-11-26; execution-risk stop on project's own output does not park this lane). Test-evidence rule: counts/hashes only from output actually read.
- Method followed from predecessor record S2-BL-EXE68-STATUS.md (EXE-68 = 10,957,312 bytes, SHA-256 3B72F138…B100EC25C, int6 HEAD 417d80b).
- FULLTEST NOT run (owner stop instruction in effect). Build only. Exe NOT launched.
- No project output was flagged during this lane. No visible windows (SSH/PowerShell hidden session 0). No schtasks used. Nothing pushed. Ledger not edited.

## Pre-state — VERIFIED (from bl-exe69/bl-exe69_check_out.txt actually read)
- int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — as expected in the brief, unchanged since EXE-68.
- Branch = port/int-20261205.
- LOG1 = 417d80b FIX-PLAYERCAM: probe ground on zero-translation frames in step_move
- git status: only pre-existing untracked files (int31–int41 logs, target-int* dirs), NO tracked modifications. TRACKED-DIFF empty.
- Current exe before build = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (= EXE-68 exactly, measured).
- Prev before build = same size/hash.

## Build — DONE
- Preserve FIRST: build script copied fo3_viewer.exe -> fo3_viewer_prev.exe before building; PREV after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified; re-verified after build (PREV-AFTER) and in post-check: unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer
  - Scripts: VM ~/workspace/openfallout3/bl-exe69/bl-exe69_check.ps1 and bl-exe69_build.ps1, scp'd to A:\Project\bl-exe69_check.ps1 / bl-exe69_build.ps1 with inline quoted scp options, explicit project files only.
  - Logs: ~/workspace/openfallout3/bl-exe69/bl-exe69_check_out.txt, ~/workspace/openfallout3/bl-exe69/bl-exe69_build_out.txt, ~/workspace/openfallout3/bl-exe69/bl-exe69_post_out.txt
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 0.87s` (52 warnings, no errors). Cargo found tree up-to-date (HEAD unchanged), no recompilation.

## EXE-69 result — measured (post-check re-measured)
- A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Old exe (before build) SHA-256: 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (10,957,312 bytes)
- New exe SHA-256: 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (10,957,312 bytes)
- fo3_viewer_prev.exe preserved: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C — verified before build, after build, and in post-check.
- Byte-identical to previous exe (EXE-68): YES — measured by SHA-256 and size, not inferred. Reason: int6 HEAD (417d80b) did not change since EXE-68.
- Post-build: HEAD still 417d80bcb03b6c9fce3ddf5c778576a362474e5e, git diff --name-only HEAD = empty.

## Summary
- EXE-69 milestone complete; build succeeded, prev preserved and verified, new exe byte-identical to EXE-68 because int6 HEAD 417d80b is unchanged.
Finished: 2026-12-08 08:0x JST
State: COMPLETE
