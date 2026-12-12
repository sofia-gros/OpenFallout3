# S2-BL-EXE42 STATUS — build lane EXE-42 (OpenFallout3 Step 2 / 手順⑦の②)

- Lane: EXE-42 (build lane)
- Date/time (JST): 2026-12-07 18:43–18:52 JST
- Owner pre-authorization: running builds, tests and git on this project's worktrees is pre-authorized by the owner (2026-12-07 14:57 JST 「進めてよい」). The owner ordered the exe rebuilt and replaced at EVERY integration (2026-12-07 16:30). **No execution-risk stop occurred in this job.** No code was edited; nothing was copied into int6; no GitHub push in this lane. The exe was NOT launched (build confirmation only).
- PC access: only via `~/workspace/horizon-pc-setup/ssh-pc.sh` (session 0, windowless). No key material read/copied/globbed; no scp was needed.

## Context carried in
- MG-25 integrated bsshaderproperty.cpp (ledger-G007, 3/3): payload files `b010_shader_a.rs` + `b010_shader_b.rs` transferred into the PC integration tree (integrate 7d0921a) and PC local main (9827865) — they were NOT present before; PC scoped tests green (b010 filter 6/6 on both trees); ledger flipped. Verified totals: PASS 7,571 / remaining 22,336; completed files 58/1,267. GitHub main still b727ba7 (push batch is the coordinator's, not this lane's).
- EXE-41: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (byte-identical to EXE-40).

## Pre-state (verified by EXE-42 before acting)
- A:\Project\openfo3-int6: HEAD **417d80b** — unchanged; `git diff --name-only HEAD` = **0** tracked modifications.
- A:\Project\openfo3-integrate: main **9827865**, integrate **7d0921a**, working tree clean (porcelain count 0); payload files present there (`Test-Path b010_shader_a.rs` = True, `b010_shader_b.rs` = True) — matching MG-25's record.
- Pre-build exe at the shortcut target verified as the EXE-41 binary: 10,957,312 bytes, SHA-256 3B72F138…B100EC25C, timestamp 2026-12-07 16:32:59.
- **Input-change judgment: NOTHING changed in int6's inputs since EXE-41.** MG-25's integration landed in the integrate/main trees only; int6 itself is untouched (HEAD and diff unchanged, payload absent — see JOB 1). A no-op freshness build and a byte-identical exe were therefore expected, and that is what occurred.

## JOB 1 — (a)/(b) judgment for bsshaderproperty.cpp under the CALL-01 strengthened standard
Criterion: **(b)** requires a CONFIRMED LIVE CALL PATH — the verified code actually called in the running tree's (int6) execution, not merely linked or present.
Payload (from MG-25): `crates/fo3_gamebryo_core/src/b010_shader_a.rs` + `b010_shader_b.rs` + `pub mod` registrations in lib.rs (rows 00b2ad00 opacity set, 00b2add0 depth override, 00b39410 select_pass_list).
Evidence gathered in int6 (all searches scoped to explicit directories in A:\Project\openfo3-int6):
- `Test-Path crates\fo3_gamebryo_core\src\b010_shader_a.rs` → **False**; `b010_shader_b.rs` → **False**. The payload is not present in int6 at all (it exists only in the integrate/main accumulation trees, verified True/True there).
- Identifier search (`findstr /s /i /m`) for `b010_shader`, `select_pass_list`, `ensure_spawned` across `crates/fo3_gamebryo_core/src/*.rs`, `crates/fo3_viewer/src/*.rs`, `crates/fo3_render/src/*.rs`, `crates/fo3_physics/src/*.rs`, `crates/fo3_bsa/src/*.rs` → **zero hits**.
- **Verdict: (a) only.** Presence in the running tree fails, so no caller chain can exist in int6 and there is no live call path to trace. This matches MG-25's own recorded state ("(a) 部品として検証済み (main accumulation only) — not (b)"). Not inflated. Same pattern as EXE-41's nimatrix3 judgment.
- Running totals now: **(b) 8 / (a) 50**, completed files **58/1,267**.

## JOB 2 — EXE-42 milestone build
Procedure (same as EXE-40/EXE-41 cycles): preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch.

### Previous exe preserved FIRST
- Pre-build exe verified as the EXE-41 binary: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C.
- Copied to `target\release\fo3_viewer_prev.exe` BEFORE the build → prev: 10,957,312 bytes, same SHA-256. Verified after the build as well.

### Release build
- Command (in A:\Project\openfo3-int6 via PowerShell Set-Location, direct cargo path — mise shims fail in SSH session 0): `C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer`
- Result: `Finished release profile [optimized] target(s) in 0.92s` — everything already fresh; int6 HEAD/sources unchanged, so nothing relinked. Pre-existing warnings only (52 warnings on fo3_viewer bin). No code patched. (Judged by the "Finished" output line, not the ssh wrapper exit code, per the established pattern.)

### New exe confirmed (NOT run)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target)
- Size: **10,957,312 bytes**
- Timestamp: 2026-12-07 16:32:59 (unchanged — no-op freshness build)
- SHA-256: **3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C**
- **Identity: EXE-42 is byte-identical to EXE-41** (same size, same full SHA-256), as expected — int6 is unchanged and the bsshaderproperty payload is (a), absent from int6. No input to int6 changed; the only change since EXE-41 was MG-25's integration into the integrate/main trees plus the VM-side ledger flip. EXE-42 is the per-integration-cycle build-confirmation record that the current integrated state builds clean; it adds no new content to the exe.
- int6 HEAD after the build: 417d80b — unchanged.

## Result
- JOB 1: bsshaderproperty.cpp judged **(a) only** — payload proven absent from int6 (Test-Path False on both payload files + zero-hit identifier searches), so no live call path exists under the strengthened (b) criterion. Totals: (b) 8 / (a) 50, completed 58/1,267.
- JOB 2: EXE-42 **SUCCESS**, placed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe, **10,957,312 bytes**, SHA-256 3B72F138…B100EC25C, **byte-identical to EXE-41**; previous exe preserved as fo3_viewer_prev.exe before overwriting. Not launched. No push in this lane (GitHub main still b727ba7; PC local main 9827865 push is the coordinator's batch).

## Progress log
- 18:43 lane start; MG-25 status and EXE-41 pattern read; status file created.
- 18:4x pre-state verified on PC (int6 417d80b clean, payload absent; integrate main 9827865 / integrate 7d0921a clean, payload present).
- 18:5x identifier searches zero hits → (a) verdict; prev preserved; release build Finished in 0.92s; new exe hash/size verified byte-identical to EXE-41. Job complete.
