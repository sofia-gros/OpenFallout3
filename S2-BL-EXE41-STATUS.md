# S2-BL-EXE41 STATUS — build lane EXE-41 (OpenFallout3 Step 2 / 手順⑦の②)

- Lane: EXE-41 (build lane)
- Date/time (JST): 2026-12-07 18:29–18:36 JST
- Owner pre-authorization: running builds, tests and git on this project's worktrees is pre-authorized by the owner (2026-12-07 14:57 JST 「進めてよい」). The owner ordered the exe rebuilt and replaced at EVERY integration (2026-12-07 16:30). **No execution-risk stop occurred in this job.** No code was edited; nothing was copied into int6; no GitHub push in this lane. The exe was NOT launched (build confirmation only).
- PC access: only via `~/workspace/horizon-pc-setup/ssh-pc.sh` (session 0, windowless). No key material read/copied/globbed; no scp was needed.

## Context carried in
- MG-24 completed nimatrix3.cpp 15/15 (ledger-G071): verified payload already present in the PC integration tree, blob-identical across RA-48 clone, PC integrate @ 369c3a0, PC main @ b727ba7; ledger row 00823590 flipped to 合格 with the address correction DAT_011a9444 → DAT_00f72570; PC scoped test `cargo test -p fo3_gamebryo_core b050_matrix3` 11/11. Verified totals: PASS 7,568 / remaining 22,339; completed files 57/1,267.
- EXE-40: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (byte-identical to EXE-39).

## Pre-state (verified by EXE-41 before acting)
- A:\Project\openfo3-int6: HEAD **417d80b** (417d80bcb03b6c9fce3ddf5c778576a362474e5e) — unchanged; `git diff --name-only HEAD` = **0** tracked modifications (untracked scratch entries only, as in prior cycles).
- A:\Project\openfo3-integrate: main **b727ba7**, integrate **369c3a0**, `git rev-list --count origin/main..main` = **0**, working tree clean.
- **Input-change judgment: NOTHING changed in int6's inputs since EXE-40.** The only integration since EXE-40 is MG-24's ledger flip + address correction in the VM-side ledger and the already-integrated (MG-09) b050 payload in the integrate/main trees; int6 itself is untouched. A no-op freshness build and a byte-identical exe were therefore expected, and that is what occurred.

## JOB 1 — (a)/(b) judgment for nimatrix3.cpp under the CALL-01 strengthened standard
Criterion: **(b)** requires a CONFIRMED LIVE CALL PATH — the verified code actually called in the running tree's (int6) execution, not merely linked or present.
Payload (from MG-24/MG-09): `crates/fo3_gamebryo_core/src/b050_matrix3.rs` + `b050_matrix3_eigen.rs` + `pub mod` registrations in lib.rs.
Evidence gathered in int6 (all searches scoped to explicit directories in A:\Project\openfo3-int6):
- `Test-Path crates\fo3_gamebryo_core\src\b050_matrix3.rs` → **False**; `b050_matrix3_eigen.rs` → **False**. The payload is not present in int6 at all.
- Identifier search (`findstr /s /i /m`) for `b050_matrix3`, `DecomposeToEulerAngles`, `decompose_to_euler` across `crates/fo3_gamebryo_core/src/*.rs`, `crates/fo3_viewer/src/*.rs`, `crates/fo3_render/src/*.rs`, `crates/fo3_physics/src/*.rs`, `crates/fo3_bsa/src/*.rs` → **zero hits**.
- **Verdict: (a) only.** Criterion (i) presence fails, so no caller chain can exist in the running tree; there is no live call path to trace. This matches MG-24's own recorded state ("(a) 部品として検証済み (main accumulation only) — not (b)"). Not inflated.
- Running totals now: **(b) 8 / (a) 49**, completed files **57/1,267**.

## JOB 2 — EXE-41 milestone build
Procedure (same as EXE-40 cycle): preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch.

### Previous exe preserved FIRST
- Pre-build exe verified as the EXE-40 binary: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C.
- Copied to `target\release\fo3_viewer_prev.exe` BEFORE the build → prev: 10,957,312 bytes, same SHA-256. Verified after the build as well.

### Release build
- Command (in A:\Project\openfo3-int6, direct cargo path — mise shims fail in SSH session 0): `C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer`
- Result: `Finished release profile [optimized] target(s) in 0.85s` — everything already fresh; int6 HEAD/sources unchanged, so nothing relinked. Pre-existing warnings only. No code patched. (Judged by the "Finished" output line, not the ssh wrapper exit code. Note: a first attempt via `cmd /c cd /d ... && cargo` failed because the cd did not take effect through the ssh wrapper — cargo reported no Cargo.toml under C:\Users\metal; the PowerShell Set-Location form was used instead and succeeded.)

### New exe confirmed (NOT run)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target)
- Size: **10,957,312 bytes**
- Timestamp: 2026-12-07 16:32:59 (unchanged — no-op freshness build)
- SHA-256: **3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C**
- **Identity: EXE-41 is byte-identical to EXE-40** (same size, same full SHA-256), as expected — int6 is unchanged and the nimatrix3 payload is (a), absent from int6. No input to int6 changed; the only change since EXE-40 was the VM-side ledger flip/correction from MG-24. EXE-41 is the per-integration-cycle build-confirmation record that the current integrated state builds clean; it adds no new content to the exe.
- int6 HEAD after the build: 417d80b — unchanged.

## Result
- JOB 1: nimatrix3.cpp judged **(a) only** — payload proven absent from int6 (Test-Path False on both payload files + zero-hit identifier searches), so no live call path exists under the strengthened (b) criterion. Totals: (b) 8 / (a) 49, completed 57/1,267.
- JOB 2: EXE-41 **SUCCESS**, placed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe, **10,957,312 bytes**, SHA-256 3B72F138…B100EC25C, **byte-identical to EXE-40**; previous exe preserved as fo3_viewer_prev.exe before overwriting. Not launched. No push in this lane (push pending was already 0).
