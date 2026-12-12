# S2-BL-07 — EXE-38 Milestone Build + GitHub Push of 10 Pending Main Commits (OpenFallout3 Step 2)

- Lane: BL-07 (build lane)
- Date/time (JST): 2026-12-07 17:32–17:36 approx.
- Owner pre-authorization: 2026-12-07 14:57 JST (builds/tests/git on this project's worktrees pre-authorized); owner NOT gaming (declared 2026-12-07 16:03/16:32) — visible desktop-session execution allowed for the push. No code was edited; nothing was copied into int6. The exe was NOT launched (build confirmation only).
- Ledger PASS basis at dispatch: 7,380 / files 47/1,267.

---

## Verified state before acting (PC, via ssh-pc.sh)

- A:\Project\openfo3-integrate: current branch `integrate` @ dec0dd3 (integrate nimeshparticlesystem), local `main` = 24971baaa94908ae7765d54a4a2a370732506115 — exactly as briefed.
- Pending push range verified on PC: `git log 57148fd..24971ba` = exactly the 10 briefed commits (7877c76, e4a0830, 3589e2c, 9c7448d, c99590f, b710db9, 6c2c14b, 0e553bf, 93e4755, 24971ba).
- A:\Project\openfo3-int6: branch port/int-20261205 @ 417d80bcb03b6c9fce3ddf5c778576a362474e5e, tracked tree clean — unchanged, same HEAD as EXE-35/36/37.

---

## PART 1 — (a)/(b) determination for the 2 newest integrations

Criterion: (b) requires BOTH (i) the verified payload present in the execution tree (A:\Project\openfo3-int6) byte-identical to main's, AND (ii) code-level proof of a live call path (CALL-01 method). Payload identity taken from git blobs in A:\Project\openfo3-integrate.

### 1. f3blk_00a60000_o2_2.cpp (ledger-G032, 53 rows; main merge 93e4755)
Payload in main: `crates/fo3_physics/src/b080_constraints.rs` (blob 32b3094293a44f98b7938851a6ff7da62275af7c), `b080_core.rs` (77fffa47ac3330b77b06037e0d4e3795c7297a32), `b080_curves.rs` (b9b7ff1d30826c829398970f7fd6d6dd0584fc05), `b080_display.rs` (26740895df1eda7ffda4ad549d79e4830cd10b37), `b080_drawers.rs` (4a5ef03ec413b4603c75ee201f259d26cbaec686), `b080_render_cmd.rs` (13503e8c93f810c342dbe4906e2d77202c57543f), `b080_solver.rs` (3c0f4fc288c1736b9aa3adbd75fbf3c078d036fa) + lib.rs wiring. Verified functions include `build_matrix6`, `sweep_matrices`, `chain_motor_axis_velocity`, `apply_impulse`.
- int6: all 7 payload files absent (no `b0*.rs` files exist anywhere in int6's fo3_physics/src or fo3_gamebryo_core/src); neither lib.rs declares any b080 module. Identifier search (`MeshParticleSystem|update_particle_deferred|b057_mesh|build_matrix6|sweep_matrices|chain_motor_axis_velocity|b080_`) across fo3_physics/src, fo3_gamebryo_core/src, fo3_render/src, fo3_viewer/src: zero hits in physics/render/viewer; the two core hits are false positives — `NI_MESH_PARTICLE_SYSTEM_RTTI` name string in rtti_objects.rs:1153 (pre-existing RTTI table, belongs to file 2 below) and `short_004bb080_behavior` in short_rows_1.rs:908 (a memory-address substring 0x004bb080 in a test name, not the payload).
- **Verdict: stays (a)** — criterion (i) fails; nothing to call, criterion (ii) moot.

### 2. nimeshparticlesystem.cpp (ledger-G072, 18 rows; main merge 24971ba)
Payload in main: `crates/fo3_gamebryo_core/src/b057_mesh_particle.rs` (blob 223015651b887fbab95f3d12c4f0195fe8030512) + `b057_mesh_tests.rs` (2518458e9bbedd02e30564cba309d6f5510af46d) + lib.rs wiring. Verified types/functions include `MeshParticleSystem` (`new_system`, `clone_system`, `destroy`), `update_particle`, `update_particle_deferred`, `unsupported_warning`.
- int6: both payload files absent; lib.rs declares no b057 module. Same identifier search as above: the only `MeshParticleSystem`-related occurrence in int6 is the pre-existing RTTI name string `NI_MESH_PARTICLE_SYSTEM_RTTI` ("NiMeshParticleSystem") in fo3_gamebryo_core/src/rtti_objects.rs:1153 — a name table entry, not the verified payload; no `update_particle` / `update_particle_deferred` / `b057_mesh` hits anywhere.
- **Verdict: stays (a)** — criterion (i) fails; criterion (ii) moot.

### Part 1 summary
Both files stay **(a)** (verified and merged into main only; payloads not present in the execution tree, so no live call path can exist). Same pattern as all BL-05/BL-06 determinations. Nothing was copied into int6.

---

## PART 2 — EXE-38 milestone build

Procedure: same as EXE-37/BL-06 (preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch).

### Tree state (A:\Project\openfo3-int6)
- Branch port/int-20261205, HEAD 417d80bcb03b6c9fce3ddf5c778576a362474e5e (verified before and after — unchanged), tracked tree clean.

### Previous exe preserved FIRST
- Pre-build exe: target\release\fo3_viewer.exe — 10,957,312 bytes, timestamp 2026-12-07 16:32:59 (the EXE-37 binary).
- `Copy-Item target\release\fo3_viewer.exe target\release\fo3_viewer_prev.exe -Force` → fo3_viewer_prev.exe: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C.

### Release build
- Command (in A:\Project\openfo3-int6): `cargo build --release -p fo3_viewer`
- Exit status: 0. Cargo: `Finished release profile [optimized] target(s) in 0.87s` — everything already fresh; int6 HEAD/sources unchanged since EXE-35, so nothing relinked. Warnings only (pre-existing, incl. 52 in fo3_viewer). No code patched.

### New exe confirmed (NOT run)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target)
- Size: **10,957,312 bytes**
- Timestamp: 2026-12-07 16:32:59 (unchanged — no-op freshness build)
- SHA-256: 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- **Identity note: EXE-38 is byte-identical to EXE-37** (same SHA-256, same size), because the execution tree int6 is unchanged by the recent integrations — both newest payloads (and all integrations since EXE-35) are (a), absent from int6. EXE-38 is the per-integration-cycle build-confirmation record that the current integrated state builds clean; it adds no new content to the exe.

---

## PART 3 — Push of the 10 pending main commits (desktop-session route)

- Route: proven desktop-session pattern (SSH + gh-helper route NOT used).
- Driver created on PC: `A:\tmp\bl07-push.cmd` (plain `git push origin main` inside A:\Project\openfo3-integrate, output to A:\tmp\bl07-push.log). Note: a first driver draft containing `%ERRORLEVEL%` was discarded before any run — the variable was expanded to `0` at file-creation time through the SSH cmd layer, which would have forged the exit line; the final driver carries no exit-code line and the result is proven by the push output + ls-remote instead.
- Executed via: `schtasks /Create /TN BL07Push /TR "cmd /c A:\tmp\bl07-push.cmd" /SC ONCE /ST 23:59 /F /IT /RU metal` + `schtasks /Run /TN BL07Push`.
- Push log (A:\tmp\bl07-push.log, retained on PC as evidence):
  ```
  To https://github.com/sofia-gros/OpenFallout3.git
     57148fd..24971ba  main -> main
  ```
- Cleanup done: scheduled task BL07Push deleted (`schtasks /Delete /TN BL07Push /F`), driver A:\tmp\bl07-push.cmd deleted.
- **Verification from the VM** (`git ls-remote https://github.com/sofia-gros/OpenFallout3.git refs/heads/main`):
  ```
  24971baaa94908ae7765d54a4a2a370732506115	refs/heads/main
  ```
  GitHub main HEAD = 24971ba = the PC local main tip. All 10 pending commits are now on GitHub; push pending is cleared.

## Result
- PART 1: both newest integrations stay **(a)** — payloads absent from int6 (blob-verified against main merges 93e4755 / 24971ba; identifier searches prove no live call path).
- PART 2: EXE-38 **SUCCESS** (exit 0), placed at the shortcut target A:\Project\openfo3-int6\target\release\fo3_viewer.exe, **10,957,312 bytes**, byte-identical to EXE-37 (int6 unchanged); previous exe preserved as fo3_viewer_prev.exe. Not launched.
- PART 3: Push **SUCCESS** via desktop session — GitHub main advanced 57148fd → 24971ba (10 commits), proven by VM-side ls-remote line above. Local commits intact; scheduled task and driver cleaned up.
