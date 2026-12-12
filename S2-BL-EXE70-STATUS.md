# S2-BL-EXE70 STATUS — build lane BL-EXE70 (OpenFallout3 step 2 / 手順⑦)

Started: 2026-12-10 08:39 JST
Lane: BL-EXE70
Job: (1) push shared tree A:\Project\openfo3-integrate main=4cba389 (MG-66 landing, reflect-113) to GitHub; (2) EXE-70 milestone build from integrate tree, replace A:\Project\openfo3-int6\target\release\fo3_viewer.exe (prev preserved).

## Standing rules applied
- Pre-authorization header noted (owner standing 2026-11-26; execution-risk stop on project's own output does not park this lane).
- Method followed from predecessor records S2-BL-EXE69-STATUS.md (build/preserve pattern) and README-PUSH-STATUS.md (schtasks /IT desktop-session push pattern, task deleted after).
- FULLTEST NOT run (owner stop instruction in effect). Release build of fo3_viewer only. Exe NOT launched.
- PC windowless via ssh-pc.sh (session 0). Cargo direct exe C:\Users\metal\.cargo\bin\cargo.exe. Heavy builds one at a time.
- No key material touched. scp options inline quoted, explicit project files only.

## Log
- 08:39 lane started; precedent records read.

## Pre-state — VERIFIED (bl-exe70_check_out.txt actually read)
- Disks: A: free 105.88 GB (OK); C: free 26.69 GB — BELOW the 30 GB floor (worse than the brief's 27.5–28.7 GB note). Build target stays on A: (integrate tree target dir). C: top-consumer scan running separately (bl-exe70_cdrive.ps1).
- Integrate tree: checked-out branch = main; HEAD = main = 4cba389853f727339831f5117caabc956d9c72d9 (MG-66 landing, reflect-113) as briefed; integrate = 112e6c991e95a6c2b0ea8bea883a68c19d914ca5 (same landing content). git status clean (no porcelain output).
- origin = https://github.com/sofia-gros/OpenFallout3.git; origin/main = e8db0e2f8ea5174e71719c04b67d70ae546bfaf1 (pre-push). NO refs/heads/integrate on origin -> per brief, push main only.
- int6 current exe = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (= EXE-69). prev identical.
- Integrate tree has no target/release/fo3_viewer.exe yet (fresh build needed; target on A:).

## Push — DONE, VERIFIED
- Method: schtasks /IT desktop-session task "BlExe70Push" (driver A:\tmp\bl-exe70-push.cmd, log A:\tmp\bl-exe70-push.log), per README-PUSH precedent. Task deleted after the run (schtasks /Delete confirmed).
- Push log (actually read): `e8db0e2..4cba389  main -> main`, EXIT=0.
- Independent verification (actually read): `git ls-remote origin refs/heads/main` = 4cba389853f727339831f5117caabc956d9c72d9. GitHub main tip now = 4cba389.
- integrate branch: no refs/heads/integrate exists on origin -> not pushed (per brief condition).
