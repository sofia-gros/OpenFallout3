# S2-BL-EXE43 STATUS — build lane EXE-43 (OpenFallout3 Step 2 / 手順⑦の②)

- Lane: EXE-43 (build lane)
- Date/time (JST): 2026-12-07 19:04– JST
- Owner pre-authorization: running builds, tests and git on this project's worktrees is pre-authorized by the owner (2026-12-07 14:57 JST; reaffirmed 18:35, 18:39). The owner ordered the exe rebuilt and replaced at EVERY integration (2026-12-07 16:30). Owner is not gaming; work windowless where the procedure allows. No code edited; nothing copied into int6; no GitHub push in this lane. The exe will NOT be launched (build confirmation only).
- PC access: only via `~/workspace/horizon-pc-setup/ssh-pc.sh` (session 0, windowless). No key material read/copied/globbed; no scp needed.

## Context carried in
- MG-27 integrated tallgrassgroup.cpp (src/bsshader/tallgrassgroup.cpp, ledger-G008, 3/3 rows: 00b59950 Reset / 00b599c0 Constructor / 00b59e70 Destroy) into the PC integrate/main trees (integrate 4d3ad7d, main b71c6b7) — payload modules `b010_geometry_a.rs` (Reset/Destroy) + `b010_geometry_d.rs` (Constructor + tests) in crates/fo3_gamebryo_core. PC scoped tests green (b010_geometry filter 5/5 on both trees); ledger flipped; global PASS 7,572 by raw recount. MG-27's own recorded state: "(a) 部品として検証済み (main accumulation only) — not (b)".
- EXE-42: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (byte-identical to EXE-41), at the shortcut target A:\Project\openfo3-int6\target\release\fo3_viewer.exe.
- Running totals entering this lane: (b) 8 / (a) 51 (MG-26 added one (a) file after EXE-42's (b) 8 / (a) 50), completed files 59/1,267 (MG-27 brings the file to 60 pending this lane's judgment record).

## Pre-state (verified by EXE-43 before acting)
- A:\Project\openfo3-int6: HEAD **417d80b** — unchanged; `git diff --name-only HEAD` = **0** tracked modifications.
- A:\Project\openfo3-integrate: integrate **4d3ad7d**, main **b71c6b7**, working tree clean (porcelain count 0); payload files present there (`Test-Path b010_geometry_a.rs` = True, `b010_geometry_d.rs` = True) — matching MG-27's record.
- Pre-build exe at the shortcut target verified as the EXE-42 binary: 10,957,312 bytes, SHA-256 3B72F138…B100EC25C, timestamp 2026-12-07 16:32:59.
- **Input-change judgment: NOTHING changed in int6's inputs since EXE-42.** MG-27's integration landed in the integrate/main trees only; int6 itself is untouched (HEAD and diff unchanged, payload absent — see JOB 1). A no-op freshness build and a byte-identical exe are therefore expected.

## JOB 1 — (a)/(b) judgment for tallgrassgroup.cpp under the CALL-01 strengthened standard
Criterion: **(b)** requires a CONFIRMED LIVE CALL PATH — the verified code actually called in the running tree's (int6) execution, not merely linked or present.
Payload (from MG-27): `crates/fo3_gamebryo_core/src/b010_geometry_a.rs` (rows 00b59950 Reset, 00b59e70 Destroy) + `b010_geometry_d.rs` (row 00b599c0 Constructor + tests) + `pub mod` registrations in lib.rs.
Evidence gathered in int6 (all searches scoped to explicit directories in A:\Project\openfo3-int6):
- `Test-Path crates\fo3_gamebryo_core\src\b010_geometry_a.rs` → **False**; `b010_geometry_d.rs` → **False**. The payload is not present in int6 at all (it exists only in the integrate/main accumulation trees, verified True/True there).
- Identifier search (`findstr /s /i /m`) for `b010_geometry`, `reset_grass_group`, `destroy_grass_group`, `grass_group` across `crates/fo3_gamebryo_core/src/*.rs`, `crates/fo3_viewer/src/*.rs`, `crates/fo3_render/src/*.rs`, `crates/fo3_physics/src/*.rs`, `crates/fo3_bsa/src/*.rs` → **zero hits**.
- **Verdict: (a) only.** Presence in the running tree fails, so no caller chain can exist in int6 and there is no live call path to trace. This matches MG-27's own recorded state ("(a) 部品として検証済み (main accumulation only) — not (b)"). Not inflated. Same pattern as EXE-41/EXE-42 judgments.
- Running totals now: **(b) 8 / (a) 52**, completed files **60/1,267**.

## JOB 2 — EXE-43 milestone build
Procedure (same as EXE-40/41/42 cycles): preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch.

### Previous exe preserved FIRST
- Pre-build exe verified as the EXE-42 binary: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C.
- Copied to `target\release\fo3_viewer_prev.exe` BEFORE the build → prev: 10,957,312 bytes, same SHA-256. Verified again after the build (unchanged).

### Release build
- Command (in A:\Project\openfo3-int6 via PowerShell Set-Location, direct cargo path — mise shims fail in SSH session 0): `C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer`
- Result: `Finished release profile [optimized] target(s) in 1.25s` — everything already fresh; int6 HEAD/sources unchanged, so nothing relinked. Pre-existing warnings only (52 warnings on fo3_viewer bin). No code patched. (Judged by the "Finished" output line, not the ssh wrapper exit code — the wrapper returned 1 because PowerShell surfaced cargo's stderr warnings; per the established pattern this is not a build failure.)

### New exe confirmed (NOT run)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target)
- Size: **10,957,312 bytes**
- Timestamp: 2026-12-07 16:32:59 (unchanged — no-op freshness build)
- SHA-256: **3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C**
- **Identity: EXE-43 is byte-identical to EXE-42** (same size, same full SHA-256), as expected — int6 is unchanged and the tallgrassgroup payload is (a), absent from int6. No input to int6 changed; the only change since EXE-42 was MG-27's integration into the integrate/main trees. EXE-43 is the per-integration-cycle build-confirmation record that the current integrated state builds clean; it adds no new content to the exe.
- int6 HEAD after the build: 417d80b — unchanged.

## Result
- JOB 1: tallgrassgroup.cpp judged **(a) only** — payload proven absent from int6 (Test-Path False on both payload files + zero-hit identifier searches), so no live call path exists under the strengthened (b) criterion. Totals: (b) 8 / (a) 52, completed 60/1,267.
- JOB 2: EXE-43 **SUCCESS**, placed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe, **10,957,312 bytes**, SHA-256 3B72F138…B100EC25C, **byte-identical to EXE-42**; previous exe (EXE-42) preserved as fo3_viewer_prev.exe before the build and re-verified after. Not launched. No push in this lane.

## Progress log
- 19:04 lane start; EXE-42 template and MG-27 record read; status file created.
- 19:0x pre-state verified on PC (int6 417d80b clean, payload absent; integrate 4d3ad7d / main b71c6b7 clean, payload present); identifier searches zero hits → (a) verdict recorded.
- 19:1x prev preserved (10,957,312 bytes, hash = EXE-42); release build Finished in 1.25s; new exe hash/size verified byte-identical to EXE-42; prev re-verified intact. Job complete.
