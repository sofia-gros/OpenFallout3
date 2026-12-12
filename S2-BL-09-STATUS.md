# S2-BL-09 — (a)/(b) Determination for 6 Files (MG-18..MG-23) + EXE-40 + Push of 6 Pending Main Commits (OpenFallout3 Step 2 / 手順⑦の②)

- Lane: BL-09 (build lane)
- Date/time (JST): 2026-12-07 18:05–18:08 approx.
- Owner pre-authorization: running builds, tests and git on this project's worktrees is pre-authorized by the owner (2026-12-07 14:57 JST). The owner is NOT gaming, so a visible desktop-session run for the push was allowed. No code was edited; nothing was copied into int6. The exe was NOT launched (build confirmation only). No execution-risk stop occurred in this job.
- PC access: only via `~/workspace/horizon-pc-setup/ssh-pc.sh`. No key material read/copied/globbed; no scp was needed in this job.

---

## PRE-STATE (verified by BL-09 before acting, via ssh-pc.sh + VM ls-remote)

- A:\Project\openfo3-integrate: local `main` tip **b727ba7** (b727ba73dccf70b124f4928e275039d190f36833), `integrate` tip **369c3a0** (369c3a024719e80ac90c51fae9e7f258b53390c8), `origin/main` = 1f3723b, `git rev-list --count origin/main..main` = **6**, current branch `integrate`, working tree clean — exactly as briefed.
- A:\Project\openfo3-int6 (execution tree): branch `port/int-20261205`, HEAD **417d80b** (417d80bcb03b6c9fce3ddf5c778576a362474e5e) — unchanged, as briefed. (Untracked scratch files only — int31/int32/int33/int35 name/log lists and target-int* dirs from earlier lanes; no tracked modifications.)
- GitHub main before push (VM `git ls-remote`): 1f3723b3e9a5ab7734af22357d5da940f47e96bf.
- Ledger basis at dispatch: global PASS 7,567, completed files 56/1,267.

---

## JOB 1 — (a)/(b) determination for the 6 files integrated since the last check

Criterion (strengthened, owner 2026-12-07 16:30): a file is **(b)** ONLY if (i) its verified payload is present in int6 AND (ii) code-level proof shows it is ACTUALLY CALLED from a live execution path (viewer render loop, scene loading, etc.). Present + compiling is NOT enough; uncalled = (a) dormant. Payload file names taken from S2-MG-18..MG-23-STATUS.md.

Method (all searches scoped to explicit directories in A:\Project\openfo3-int6):
- File-existence check (PowerShell `Test-Path`) for every payload file.
- Identifier search (`findstr /s /i /m`) for the payload module identifiers across `crates/fo3_gamebryo_core/src/*.rs`, `crates/fo3_bsa/src/*.rs`, `crates/fo3_physics/src/*.rs`, `crates/fo3_render/src/*.rs`, `crates/fo3_viewer/src/*.rs`: patterns `bolt_shader`, `b069_`, `b014_game_b`, `b016r_`, `b062_`, `nb5_e`, `physics_agents5`, `b053_axis`, `wb4_p`, `wb1_e`, `sweep_raycast`, `BoltShader`, `find_extra_recursive` — **zero hits for every pattern** (both search runs returned no file names).

### 1. boltshader.cpp (ledger-G007, 3 rows; MG-18; main be6b480 / integrate d590c43)
Payload: `crates/fo3_gamebryo_core/src/bolt_shader.rs` + `crates/fo3_gamebryo_core/src/bolt_shader/tests.rs` + `pub mod bolt_shader;` in lib.rs.
- int6: both payload files `exists=False`; `bolt_shader` / `BoltShader` identifier search: zero hits.
- **Verdict: (a) dormant** — criterion (i) fails; criterion (ii) moot.

### 2. f3blk_00b80000_o2.cpp (ledger-G033, 31 rows; MG-19; main 2d5a542 / integrate 4a66726)
Payload: `crates/fo3_bsa/src/b069_zlib_blocks.rs`, `b069_zlib_core.rs`, `b069_zlib_deflate.rs`, `b069_zlib_inflate.rs`, `b069_zlib_inflate_refill_tests.rs`, `b069_zlib_state.rs` + lib.rs wiring.
- int6: all checked payload files `exists=False` (blocks/core/deflate/inflate/state); `b069_` identifier search: zero hits.
- **Verdict: (a) dormant** — criterion (i) fails; criterion (ii) moot.

### 3. f3blk_004e0000_o2_2.cpp (ledger-G012, 4 rows; MG-20; main 7b8510f / integrate 1f11cb2)
Payload (new-to-main part): `crates/fo3_gamebryo_core/src/b014_game_b.rs` (holds find_extra_recursive / refr_query) + `pub mod b014_game_b;` (b014_game_c.rs was 3-way merged, but the b-module is the file's new payload).
- int6: `b014_game_b.rs` `exists=False`; `b014_game_b` / `find_extra_recursive` identifier search: zero hits.
- **Verdict: (a) dormant** — criterion (i) fails; criterion (ii) moot.

### 4. nipath.cpp (ledger-G074, 4 rows; MG-21; main c8c8018 / integrate b2fa1be)
Payload: `crates/fo3_gamebryo_core/src/b016r_path.rs` + `pub mod b016r_path;`.
- int6: `b016r_path.rs` `exists=False`; `b016r_` identifier search: zero hits.
- **Verdict: (a) dormant** — criterion (i) fails; criterion (ii) moot.

### 5. f3blk_00a80000_o2_2.cpp (ledger-G032, 21 rows; MG-22; main 308fe74 / integrate 0426b8a)
Payload: `crates/fo3_physics/src/b062_havok_a.rs`, `b062_havok_b.rs`, `b062_havok_c.rs`, `vec4.rs` + lib.rs wiring.
- int6: all four payload files `exists=False`; `b062_` identifier search: zero hits. (No `b0*.rs` files exist at all in int6's fo3_physics/src.)
- **Verdict: (a) dormant** — criterion (i) fails; criterion (ii) moot.

### 6. hkp3axissweep.cpp (ledger-G200, 20 rows; MG-23; main b727ba7 / integrate 369c3a0)
Payload: 13 modules in `crates/fo3_physics/src/` — `nb5_e.rs`, `physics_agents5.rs`, `physics_small.rs`, `wb1_e.rs`, `wb2_d.rs`, `wb2_e.rs`, `wb3_e.rs`, `wb4_d.rs`, `wb4_f.rs`, `wb4_n.rs`, `wb4_p.rs`, `b053_axis_sweep2.rs`, `b053_axis_sweep.rs` + lib.rs wiring.
- int6: all 13 payload files `exists=False` (each checked individually); identifier search for `nb5_e`, `physics_agents5`, `b053_axis`, `wb1_e`, `wb4_p`, `sweep_raycast`: zero hits. Directory listing of int6 fo3_physics/src shows no `wb*.rs` / `nb*.rs` / `b0*.rs` files at all.
- **Verdict: (a) dormant** — criterion (i) fails; criterion (ii) moot.

### JOB 1 summary
All 6 files are **(a) dormant**: every verified payload is absent from the execution tree int6 and no identifier/call evidence exists there, so no live call path can exist under the strengthened (b) criterion. Same pattern as all BL-05..BL-08 determinations. Nothing was copied into int6.

---

## JOB 2 — EXE-40 milestone build

Procedure: preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch.

### Tree state (A:\Project\openfo3-int6)
- Branch port/int-20261205, HEAD 417d80bcb03b6c9fce3ddf5c778576a362474e5e (verified before and after — unchanged).

### Previous exe preserved FIRST
- Pre-build exe: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (the EXE-39 binary).
- Copied to `target\release\fo3_viewer_prev.exe` BEFORE the build → prev: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C. Verified.

### Release build
- Command (in A:\Project\openfo3-int6): `cargo build --release -p fo3_viewer`
- Result: `Finished release profile [optimized] target(s) in 0.88s` — everything already fresh; int6 HEAD/sources unchanged since EXE-35, so nothing relinked. Pre-existing warnings only. No code patched. (Judged by the "Finished" output line, not the ssh wrapper exit code.)

### New exe confirmed (NOT run)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target)
- Size: **10,957,312 bytes**
- Timestamp: 2026-12-07 16:32:59 (unchanged — no-op freshness build)
- SHA-256: **3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C**
- **Identity: EXE-40 is byte-identical to EXE-39** (same size, same full SHA-256), as expected — int6 is unchanged and all 6 newest payloads are (a), absent from int6. EXE-40 is the per-integration-cycle build-confirmation record that the current integrated state builds clean; it adds no new content to the exe.

---

## JOB 3 — Push of the 6 pending main commits (desktop-session route)

- Route: desktop-session pattern (schtasks /IT). The SSH + gh-helper route was NOT used (failed before with exit 255). Owner NOT gaming — visible desktop-session run allowed.
- Driver created on PC: `A:\tmp\bl09-push.cmd` (plain `git push origin main` inside A:\Project\openfo3-integrate, output to A:\tmp\bl09-push.log; NO exit-code line, per BL-07 caution — the result rests on the push output text + ls-remote). Note: the driver was written with forward-slash paths after an SSH-layer backslash-doubling artifact was spotted in the first draft's read-back; the final driver was read back clean before running.
- Executed via: `schtasks /Create /TN BL09Push /TR "cmd /c A:\tmp\bl09-push.cmd" /SC ONCE /ST 23:59 /F /IT /RU metal` + `schtasks /Run /TN BL09Push`.
- Push log (A:\tmp\bl09-push.log, retained on PC as evidence):
  ```
  To https://github.com/sofia-gros/OpenFallout3.git
     1f3723b..b727ba7  main -> main
  ```
- Cleanup done: scheduled task BL09Push deleted (`schtasks /Delete /TN BL09Push /F`), driver A:\tmp\bl09-push.cmd deleted (verified: DRIVER_DELETED).
- **Verification from the VM** (`git ls-remote https://github.com/sofia-gros/OpenFallout3.git refs/heads/main`):
  ```
  b727ba73dccf70b124f4928e275039d190f36833	refs/heads/main
  ```
  GitHub main HEAD = b727ba7 = the PC local main tip. All 6 pending commits are now on GitHub.
- Post-push PC check: after `git fetch origin` in openfo3-integrate, `git rev-list --count origin/main..main` = **0** — push pending cleared.

## Result
- JOB 1: all 6 files (boltshader.cpp, f3blk_00b80000_o2.cpp, f3blk_004e0000_o2_2.cpp, nipath.cpp, f3blk_00a80000_o2_2.cpp, hkp3axissweep.cpp) stay **(a) dormant** — payloads proven absent from int6 per file (Test-Path on every payload file + zero-hit identifier searches), so no live call path exists under the strengthened (b) criterion.
- JOB 2: EXE-40 **SUCCESS**, placed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe, **10,957,312 bytes**, SHA-256 3B72F138…B100EC25C, **byte-identical to EXE-39** (int6 HEAD 417d80b unchanged); previous exe preserved as fo3_viewer_prev.exe before overwriting. Not launched.
- JOB 3: Push **SUCCESS** via desktop session — GitHub main advanced 1f3723b → b727ba7 (6 commits: be6b480, 2d5a542, 7b8510f, c8c8018, 308fe74, b727ba7), proven by push log + VM-side ls-remote. Scheduled task and driver cleaned up; push pending = 0.
