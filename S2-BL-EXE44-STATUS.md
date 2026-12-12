# S2-BL-EXE44 STATUS — build lane EXE-44 (OpenFallout3 Step 2 / 手順⑦の②)

- Lane: EXE-44 (build lane)
- Date/time (JST): 2026-12-07 19:14– JST
- Owner pre-authorization: running builds, tests and git on this project's worktrees is pre-authorized by the owner (2026-12-07 14:57 JST; reaffirmed 18:35, 18:39). The owner ordered the exe rebuilt and replaced at EVERY integration (2026-12-07 16:30). Owner is not gaming; work windowless where the procedure allows. No code edited; nothing copied into int6; no GitHub push in this lane. The exe will NOT be launched (build confirmation only).
- PC access: only via `~/workspace/horizon-pc-setup/ssh-pc.sh` (session 0, windowless). No key material read/copied/globbed; no scp needed.

## Context carried in
- MG-28 integrated niparticleinfo.cpp (ledger-G072, 3/3 rows) into PC integrate/main (integrate 7674f55, main 2258090) — payload `crates/fo3_gamebryo_core/src/particle_info.rs`. MG-28 recorded state: "(a) 部品として検証済み (main accumulation only) — not (b)".
- MG-29 integrated nimemstream.cpp (ledger-G074, 5/5 in-scope rows) into PC integrate/main (integrate 6301956, main 0d39296) — payloads `crates/fo3_physics/src/wb1_b.rs`, `wb2_b.rs`, `crates/fo3_gamebryo_core/src/wb3_b.rs`, `nb5_c.rs`. MG-29 recorded state: "(a) only".
- EXE-43: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (byte-identical to EXE-42), at A:\Project\openfo3-int6\target\release\fo3_viewer.exe.
- Running totals entering this lane: (b) 8 / (a) 52, completed files 60/1,267 (per EXE-43). MG-28 brought completed to 61; MG-29 net 61 (CORR-06 concurrent −1, MG-29 +1 — per MG-29 record).

## Pre-state (verified by EXE-44 before acting)
- A:\Project\openfo3-int6: HEAD **417d80b** — unchanged; `git diff --name-only HEAD` = **0** tracked modifications.
- A:\Project\openfo3-integrate: integrate **6301956**, main **0d39296** — matching MG-29's record (main now 0d39296 as briefed); payload files present there (particle_info.rs / wb1_b.rs / wb3_b.rs Test-Path = True).
- Pre-build exe at the shortcut target verified as the EXE-43 binary: 10,957,312 bytes, SHA-256 3B72F138…B100EC25C, timestamp 2026-12-07 16:32:59.
- **Input-change judgment: NOTHING changed in int6's inputs since EXE-43.** MG-28/MG-29 integrations landed in the integrate/main trees only; int6 itself is untouched (HEAD and diff unchanged, payloads absent — see JOB 1). A no-op freshness build and a byte-identical exe are therefore expected.

## JOB 1 — (a)/(b) judgments under the CALL-01 strengthened standard
Criterion: **(b)** requires a CONFIRMED LIVE CALL PATH — the verified code actually called in the running tree's (int6) execution, not merely linked or present.

### niparticleinfo.cpp (payload: `crates/fo3_gamebryo_core/src/particle_info.rs`)
- `Test-Path crates\fo3_gamebryo_core\src\particle_info.rs` in int6 → **False**. Payload absent from int6 (present in integrate/main only, verified True there).
- **Verdict: (a) only.** Presence fails, so no caller chain can exist in int6. Matches MG-28's own recorded state. Not inflated.

### nimemstream.cpp (payloads: `wb1_b.rs` + `wb2_b.rs` in fo3_physics; `wb3_b.rs` + `nb5_c.rs` in fo3_gamebryo_core)
- Test-Path in int6: wb1_b **False**, wb2_b **False**, wb3_b **False**, nb5_c **False**. All four modules absent from int6 (present in integrate/main only).
- **Verdict: (a) only.** Presence fails, so no live call path exists. Matches MG-29's own recorded state. Not inflated.

### Shared caller search
- Identifier search (`findstr /s /i /m`) for `particle_info`, `ParticleInfo`, `mem_stream`, `MemStream`, `wb1_b`, `wb2_b`, `wb3_b`, `nb5_c` across `crates/fo3_gamebryo_core/src/*.rs`, `crates/fo3_physics/src/*.rs`, `crates/fo3_viewer/src/*.rs`, `crates/fo3_render/src/*.rs`, `crates/fo3_bsa/src/*.rs` in int6 → **zero hits**.
- Running totals now: **(b) 8 / (a) 54** (EXE-43's (a) 52 + MG-28's 1 + MG-29's 1), completed files **61/1,267** (per MG-29's net count after CORR-06's concurrent −1).

## JOB 2 — EXE-44 milestone build
Procedure (same as EXE-40…43 cycles): preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch.

### Previous exe preserved FIRST
- Pre-build exe verified as the EXE-43 binary: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C.
- Copied to `target\release\fo3_viewer_prev.exe` BEFORE the build → prev: 10,957,312 bytes, same SHA-256. Verified again after the build (unchanged).

### Release build
- Command (in A:\Project\openfo3-int6 via PowerShell Set-Location, direct cargo path): `C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer`
- Result: `Finished release profile [optimized] target(s) in 11.99s` — everything already fresh; int6 HEAD/sources unchanged, so nothing relinked. Pre-existing warnings only (52 warnings on fo3_viewer bin). No code patched. (Judged by the "Finished" output line, not the ssh wrapper exit code — the wrapper returned 1 because PowerShell surfaced cargo's stderr warnings; per the established pattern this is not a build failure.)

### New exe confirmed (NOT run)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target)
- Size: **10,957,312 bytes**
- Timestamp: 2026-12-07 16:32:59 (unchanged — no-op freshness build)
- SHA-256: **3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C**
- **Identity: EXE-44 is byte-identical to EXE-43** (same size, same full SHA-256), as expected — int6 is unchanged and both new payloads are (a), absent from int6. EXE-44 is the per-integration-cycle build-confirmation record that the current integrated state builds clean; it adds no new content to the exe.
- int6 HEAD after the build: 417d80b — unchanged.

## Result
- JOB 1: niparticleinfo.cpp **(a) only** and nimemstream.cpp **(a) only** — payloads proven absent from int6 (Test-Path False on all 5 payload files + zero-hit identifier searches), so no live call path exists under the strengthened (b) criterion. Totals: (b) 8 / (a) 54, completed 61/1,267.
- JOB 2: EXE-44 **SUCCESS**, placed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe, **10,957,312 bytes**, SHA-256 3B72F138…B100EC25C, **byte-identical to EXE-43**; previous exe (EXE-43) preserved as fo3_viewer_prev.exe before the build and re-verified after. Not launched. No push in this lane.

## Progress log
- 19:14 lane start; EXE-43 template + MG-28/MG-29 records read; status file created.
- 19:1x pre-state verified on PC (int6 417d80b clean, all 5 payload files absent; integrate 6301956 / main 0d39296, payloads present); identifier searches zero hits → both files (a) verdicts recorded.
- 19:2x prev preserved (10,957,312 bytes, hash = EXE-43); release build Finished in 11.99s; new exe hash/size verified byte-identical to EXE-43; prev re-verified intact. Job complete.
