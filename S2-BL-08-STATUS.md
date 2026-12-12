# S2-BL-08 — EXE-39 Milestone Build + GitHub Push of 3 Pending Main Commits (OpenFallout3 Step 2)

- Lane: BL-08 (build lane)
- Date/time (JST): 2026-12-07 17:43–17:52 approx.
- Owner pre-authorization: 2026-12-07 14:57 JST (builds/tests/git on this project's worktrees pre-authorized); owner NOT gaming (declared 2026-12-07 16:03/16:32) — visible desktop-session execution allowed for the push. No code was edited; nothing was copied into int6. The exe was NOT launched (build confirmation only).
- Ledger PASS basis at dispatch: 7,484 / files 50/1,267.

---

## Verified state before acting (PC, via ssh-pc.sh; GitHub via VM ls-remote)

- A:\Project\openfo3-integrate: current branch `integrate` @ 030ecf06c4e4175497386add435c5b7aa4c2abad, local `main` = 1f3723b3e9a5ab7734af22357d5da940f47e96bf — exactly as briefed.
- Pending push range verified on PC: `git log 24971ba..main` = exactly the 3 briefed commits (cf71e4f f3blk_00500000_o2_2, 2b51dcb f3blk_009a0000_o2_2, 1f3723b f3blk_00a40000_o2_3).
- GitHub main before push (VM `git ls-remote`): 24971baaa94908ae7765d54a4a2a370732506115.
- A:\Project\openfo3-int6: branch port/int-20261205 @ 417d80bcb03b6c9fce3ddf5c778576a362474e5e (unchanged, same HEAD as EXE-35–38); pre-build exe = EXE-38 binary (10,957,312 bytes, SHA-256 3B72F138…).

---

## JOB 1a — (a)/(b) determination for the 3 newest integrations

Criterion: (b) requires BOTH (i) the verified payload present in the execution tree (A:\Project\openfo3-int6), AND (ii) a live call path. Payloads taken from the main merge commits in A:\Project\openfo3-integrate (`git diff-tree -m --first-parent`).

### 1. f3blk_00500000_o2_2.cpp (ledger-G012, 4 rows; main merge cf71e4f)
Payload in main: `crates/fo3_gamebryo_core/src/b014_game_a.rs` (blob dfff935181a0f4829f0bbafec89d738f89cd7b5b), `b014_game_a2.rs`, `b014_game_c.rs`, `b014_game_c2.rs` + lib.rs wiring.
- int6: no `b014*` files exist in fo3_gamebryo_core/src (directory search returned nothing); identifier search for `b014_` across fo3_gamebryo_core/src, fo3_physics/src, fo3_render/src, fo3_viewer/src: zero hits.
- **Verdict: stays (a)** — criterion (i) fails; criterion (ii) moot.

### 2. f3blk_009a0000_o2_2.cpp (ledger-G029, 54 rows; main merge 2b51dcb)
Payload in main: 16 files `crates/fo3_physics/src/b079_*.rs` (agents, agents2, agents3, convexlist, core — blob 9c93612adcc5405f08de2ec46e70f5ef3ad36728, flip, flip2, heightfield, heightfield2, shapes, shapes2, solver, solver2, solver3, world, world2) + lib.rs wiring.
- int6: no `b079*` files exist in fo3_physics/src; `b079_` identifier search across the four source trees: zero hits.
- **Verdict: stays (a)** — criterion (i) fails; criterion (ii) moot.

### 3. f3blk_00a40000_o2_3.cpp (ledger-G031, 46 rows; main merge 1f3723b)
Payload in main: 10 files `crates/fo3_physics/src/b075_*.rs` (agent — blob a2ac2ef6de071865457c341f3d944c92fca97f1e, chain, constraint, constraint_b, geom, gsk, hull, hull_b, mopp, mopp_b) + lib.rs wiring.
- int6: no `b075*` files exist in fo3_physics/src; `b075_` identifier search across the four source trees: zero hits.
- **Verdict: stays (a)** — criterion (i) fails; criterion (ii) moot.

### Summary
All three files stay **(a)** (verified and merged into main only; payloads absent from the execution tree, so no live call path can exist). Same pattern as all BL-05/06/07 determinations. Nothing was copied into int6.

---

## JOB 1b — EXE-39 milestone build

Procedure: same as EXE-38/BL-07 (preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch).

### Tree state (A:\Project\openfo3-int6)
- Branch port/int-20261205, HEAD 417d80bcb03b6c9fce3ddf5c778576a362474e5e (verified before and after — unchanged).

### Previous exe preserved FIRST
- `Copy-Item target\release\fo3_viewer.exe target\release\fo3_viewer_prev.exe -Force` → fo3_viewer_prev.exe: 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C (the EXE-38 binary).

### Release build
- Command (in A:\Project\openfo3-int6): `cargo build --release -p fo3_viewer`
- Result: `Finished release profile [optimized] target(s) in 0.81s` — everything already fresh; int6 HEAD/sources unchanged since EXE-35, so nothing relinked. Pre-existing warnings only. No code patched.

### New exe confirmed (NOT run)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target)
- Size: **10,957,312 bytes**
- Timestamp: 2026-12-07 16:32:59 (unchanged — no-op freshness build)
- SHA-256: 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- **Identity note: EXE-39 is byte-identical to EXE-38** (same SHA-256, same size), because the execution tree int6 is unchanged by the recent integrations — all three newest payloads (and all integrations since EXE-35) are (a), absent from int6. EXE-39 is the per-integration-cycle build-confirmation record that the current integrated state builds clean; it adds no new content to the exe.

---

## JOB 2 — Push of the 3 pending main commits (desktop-session route)

- Route: proven desktop-session pattern (SSH + gh-helper route NOT used).
- Driver created on PC: `A:\tmp\bl08-push.cmd` (plain `git push origin main` inside A:\Project\openfo3-integrate, output to A:\tmp\bl08-push.log; no exit-code line, per BL-07 caution — result rests on push output + ls-remote).
- Executed via: `schtasks /Create /TN BL08Push /TR "cmd /c A:\tmp\bl08-push.cmd" /SC ONCE /ST 23:59 /F /IT /RU metal` + `schtasks /Run /TN BL08Push`.
- Push log (A:\tmp\bl08-push.log, retained on PC as evidence):
  ```
  To https://github.com/sofia-gros/OpenFallout3.git
     24971ba..1f3723b  main -> main
  ```
- Cleanup done: scheduled task BL08Push deleted (`schtasks /Delete /TN BL08Push /F`), driver A:\tmp\bl08-push.cmd deleted.
- **Verification from the VM** (`git ls-remote https://github.com/sofia-gros/OpenFallout3.git refs/heads/main`):
  ```
  1f3723b3e9a5ab7734af22357d5da940f47e96bf	refs/heads/main
  ```
  GitHub main HEAD = 1f3723b = the PC local main tip. All 3 pending commits are now on GitHub; push pending is cleared.

## Result
- JOB 1a: all three newest integrations stay **(a)** — payloads absent from int6 (verified against main merges cf71e4f / 2b51dcb / 1f3723b; file + identifier searches prove no live call path).
- JOB 1b: EXE-39 **SUCCESS**, placed at the shortcut target A:\Project\openfo3-int6\target\release\fo3_viewer.exe, **10,957,312 bytes**, byte-identical to EXE-38 (int6 unchanged); previous exe preserved as fo3_viewer_prev.exe. Not launched.
- JOB 2: Push **SUCCESS** via desktop session — GitHub main advanced 24971ba → 1f3723b (3 commits), proven by the VM-side ls-remote line above. Local commits intact; scheduled task and driver cleaned up.
