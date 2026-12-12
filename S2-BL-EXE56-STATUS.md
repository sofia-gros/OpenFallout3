# S2-BL-EXE56 STATUS — build lane BL-EXE56 (OpenFallout3 step 2 / 手順⑦)

Started: 2026-12-07 23:17 JST
Lane: BL-EXE56
Job: EXE-56 milestone build in A:\Project\openfo3-int6 (統合のたびの exe 更新、オーナー指示)

## Log
- Pre-authorization header noted (owner standing 2026-11-26; execution-risk stop on project's own output does not park this lane). Test-evidence rule: counts/hashes only from output actually read.
- Method followed from predecessor record S2-BL-EXE55-STATUS.md (EXE-55 = 10,957,312 bytes, SHA-256 3B72F138…B100EC25C, int6 HEAD 417d80b).
- FULLTEST NOT run (owner stop instruction in effect). Build only.
- No project output was flagged during this lane. No visible windows (SSH/PowerShell hidden session 0). No schtasks used. Nothing pushed. Ledger not edited. Exe NOT launched (build-verified only).

## Pre-state — VERIFIED (from bl-exe56/bl-exe56_check_out.txt actually read)
- int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — matches brief expectation exactly.
- Branch = port/int-20261205 — as briefed.
- LOG1 = 417d80b FIX-PLAYERCAM: probe ground on zero-translation frames in step_move
- git status: only pre-existing untracked files (int31–int35 logs, target-int* dirs), NO tracked modifications. TRACKED-DIFF empty.
- Current exe before build = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (= EXE-55 exactly, measured).
- Prev before build = same size/hash (EXE-55's preserved copy).

## Build — DONE
- Preserve FIRST: build script copied fo3_viewer.exe -> fo3_viewer_prev.exe before building; PREV after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified; re-verified after build (PREV-AFTER): unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer
  - Scripts: VM ~/workspace/openfallout3/bl-exe56/bl-exe56_check.ps1 and bl-exe56_build.ps1, scp'd to A:\Project\bl-exe56_check.ps1 / bl-exe56_build.ps1 with inline quoted scp options, explicit project files only.
  - Logs: ~/workspace/openfallout3/bl-exe56/bl-exe56_check_out.txt, ~/workspace/openfallout3/bl-exe56/bl-exe56_build_out.txt
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 1.02s` (52 warnings, no errors). Cargo found tree up-to-date (HEAD unchanged), no recompilation.

## EXE-56 result — measured
- A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Old exe (before build) SHA-256: 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (10,957,312 bytes)
- New exe SHA-256: 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (10,957,312 bytes)
- Byte-identical to previous exe (EXE-55): YES — measured by SHA-256 and size, not inferred. Reason: int6 HEAD (417d80b) did not change since EXE-55.
- Post-build: HEAD still 417d80bcb03b6c9fce3ddf5c778576a362474e5e, git diff --name-only HEAD = empty.

## Summary
- EXE-56 milestone complete; build succeeded, prev preserved and verified, new exe byte-identical to EXE-55 because int6 HEAD 417d80b is unchanged.
Finished: 2026-12-07 23:2x JST
State: COMPLETE
