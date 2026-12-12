# S2-BL-05 — hkmatrix4 (a)/(b) determination + EXE-36 Milestone Build (OpenFallout3 Step 2)

- Lane: BL-05 (build lane)
- Date/time (JST): 2026-12-07 16:48–17:00 approx.
- Owner pre-authorization: 2026-12-07 14:57 JST (work proceeds); owner NOT gaming (declared 2026-12-07 16:32). All PC work windowless via ~/workspace/horizon-pc-setup/ssh-pc.sh (SSH session 0 only; no schtasks /IT, no visible window). PC searches scoped to ONE absolute directory at a time. No code was edited; nothing was copied into int6. The exe was NOT launched (build confirmation only).

---

## JOB 1 — hkmatrix4.cpp (ledger-G091, 16 rows): (a)/(b) determination

Criterion (owner 2026-12-07 16:30, strengthened): (b) requires BOTH
(i) the verified payload present in the execution tree (A:\Project\openfo3-int6) byte-identical to main's, AND
(ii) code-level proof the part is actually CALLED from a live execution path (pub mod / pub use wiring alone does NOT count; CALL-01 method).

Payload (merged into main): `crates/fo3_physics/src/b052_matrix4.rs` + `b052_matrix4_tests.rs`.
Verified payload functions (read from A:\Project\openfo3-integrate @ 16b50e7c8832b96562ff1b1cb786f44b9852c03b, `crates/fo3_physics/src/b052_matrix4.rs`): `pub struct Matrix4` (:8) with `zero` (:15), `convert_to` (:19), `scalar_pair` (:25), `apply_scalar_pair` (:31), `copy_rows_and_apply` (:38), `add_assign` (:47), `subtract_assign` (:53), `scale_rows_by_first` (:60), `dot4` (:70), `multiply_with_swapped_columns` (:76), `multiply` (:88), `multiply_assign` (:95), `fourth_column_near` (:105), `clear_fourth_column` (:116), `transpose_to` (:124), `transpose_from` (:133), `copy_to` (:142), `copy_from_floats` (:147), `copy_rows_and_clear` (:152), `scaled_copy_to_dst` (:162).

### Evidence from the execution tree (A:\Project\openfo3-int6, branch port/int-20261205 @ 417d80bcb03b6c9fce3ddf5c778576a362474e5e)

1. **Payload file absent**: `Test-Path crates\fo3_physics\src\b052_matrix4.rs` → False; `b052_matrix4_tests.rs` → False. Directory listing of `crates\fo3_physics\src` contains only: mopp/, rapier/, bhk_rigid.rs, character_controller.rs, collision_layers.rs, geometry_mesh.rs, havok_accessors.rs, lib.rs, refr_runtime.rs, short_rows_1.rs, stdcall_noops.rs, traits.rs, world_core.rs — no matrix4 module of any name.
2. **No equivalent module**: search of `crates\fo3_physics\src\*.rs`, `...\rapier\*.rs`, `...\mopp\*.rs` for `b052_matrix4`, `Matrix4`, `convert_to`, `multiply_with_swapped_columns`, `fourth_column_near`, `copy_rows_and_apply`, `scale_rows_by_first` returned **zero hits**. None of the verified functions exist in int6 under any name found.
3. **No wiring, no callers**: `crates\fo3_physics\src\lib.rs` declares no matrix4 module (its pub mods are bhk_rigid, collision_layers, geometry_mesh, mopp, refr_runtime, rapier, traits, short_rows_1, world_core, character_controller, havok_accessors, stdcall_noops). Search of `crates\fo3_viewer\src\*.rs` for `b052` / `matrix4` returned zero hits — there is no call site to trace; the call chain cannot even start.

### Verdict: stays (a)

Criterion (i) fails outright — the verified payload is not present in int6 at all (and no equivalent carrying the same verified functions was found), so criterion (ii) is moot: there is nothing in the execution tree to be called. hkmatrix4.cpp remains **(a)** (verified and merged into main, not in the exe). Per the brief, nothing was copied into int6 in this job.

### Flag for the parent (hash discrepancy, not resolved by this lane)

The brief states the payload SHA-256 as 7e29818f…b46d95. The file actually measured in A:\Project\openfo3-integrate @ 16b50e7 (`crates\fo3_physics\src\b052_matrix4.rs`, Get-FileHash SHA256) is **B88B23CD4380C27B035152EAFE663A42588E2A4B0E7E3B21423546F36DE9A025**. This may simply be the main @ 57148fd version vs the integrate-branch version, but the two hashes do not match as stated and should be reconciled by the parent before any future byte-identity comparison against int6.

---

## JOB 2 — EXE-36 milestone build

Procedure followed: EXE-35 procedure per S2-BL-04-STATUS.md (preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch).

### Tree state (A:\Project\openfo3-int6)

- Branch: port/int-20261205
- HEAD: 417d80bcb03b6c9fce3ddf5c778576a362474e5e (verified before and after the build — unchanged; same HEAD as EXE-35)
- Tracked working tree: clean (`git status --porcelain --untracked-files=no` returned no entries)

### Previous exe preserved FIRST

- Pre-build exe: target\release\fo3_viewer.exe — 10,957,312 bytes, timestamp 2026-12-07 16:32:59 (the EXE-35 binary)
- Preservation copy executed: `Copy-Item target\release\fo3_viewer.exe target\release\fo3_viewer_prev.exe -Force`
- Resulting fo3_viewer_prev.exe: 10,957,312 bytes, timestamp 2026-12-07 16:32:59 (matches the pre-build exe)

### Release build

- Command (in A:\Project\openfo3-int6): `cargo build --release -p fo3_viewer`
- Exit status: 0 (success)
- Cargo result: `Finished release profile [optimized] target(s) in 0.79s` — everything was already fresh: int6 HEAD and sources are unchanged since the EXE-35 build (16:32), so cargo relinked nothing. Errors: none. Warnings only (same pre-existing style warnings as EXE-35 across fo3_esm, fo3_gamebryo_core, fo3_bsa, fo3_render, fo3_navigation, fo3_physics, fo3_viewer). No code was patched.

### New exe confirmed (NOT run)

- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target location)
- Size: **10,957,312 bytes** (identical to EXE-35, as expected — the int6 tree has not changed since EXE-35; in particular the hkmatrix4 payload is not in this tree, per Job 1)
- Timestamp: 2026-12-07 16:32:59 (unchanged, because the build was a no-op freshness check)
- The exe was not launched; build confirmation only.

## Result

- JOB 1: hkmatrix4.cpp stays **(a)** — payload absent from int6, no equivalent module, no callers; nothing copied.
- JOB 2: EXE-36 milestone build: **SUCCESS** (exit 0). fo3_viewer.exe in place at the shortcut target, 10,957,312 bytes; previous exe preserved as fo3_viewer_prev.exe (10,957,312 bytes). Note the binary is byte-size-identical to EXE-35 because int6 is unchanged since EXE-35 — EXE-36 confirms the current integrated state builds clean, it does not add new content to the exe.
