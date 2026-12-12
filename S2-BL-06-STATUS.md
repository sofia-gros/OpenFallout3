# S2-BL-06 — 5 integrations (a)/(b) determination + EXE-37 Milestone Build (OpenFallout3 Step 2)

- Lane: BL-06 (build lane)
- Date/time (JST): 2026-12-07 17:15–17:25 approx.
- Owner pre-authorization: 2026-12-07 14:57 JST (builds/tests/git on this project's worktrees pre-authorized); owner NOT gaming. All PC work windowless via ~/workspace/horizon-pc-setup/ssh-pc.sh (SSH session 0 only; no schtasks /IT, no visible window). PC searches scoped to ONE absolute directory at a time. No code was edited; nothing was copied into int6. The exe was NOT launched (build confirmation only).
- PASS basis at dispatch: 7,262.

---

## PART 1 — (a)/(b) determination for the 5 most recent integrations

Criterion (owner 2026-12-07 16:30, strengthened): (b) requires BOTH
(i) the verified payload present in the execution tree (A:\Project\openfo3-int6) byte-identical to main's, AND
(ii) code-level proof the part is actually CALLED from a live execution path (pub mod / pub use wiring alone does NOT count; CALL-01 method).
Payload identity is taken from git BLOBS in A:\Project\openfo3-integrate (`git rev-parse <merge-commit>:<path>`), never from PC working-tree files.

Execution tree state (verified before and after): A:\Project\openfo3-int6, branch port/int-20261205 @ 417d80bcb03b6c9fce3ddf5c778576a362474e5e, tracked tree clean. Main tip in A:\Project\openfo3-integrate: c99590f82dcc992143c3316ff00b91a5632c5ca0.

### 1. nipsysmeshupdatemodifier.cpp (ledger-G072, 18 rows; main merge 7877c76)
Payload in main: `crates/fo3_gamebryo_core/src/b058_mesh_update.rs` (blob 6d1fefc43cbfeb50336c6ba23b27750061370955), `b058_mesh_update2.rs` (04b638e84aec817bc4dade784baa1b0b30b3f77d), `b058_point3_extra.rs` (151a84be2ad0a708d09c0cbfbaeda141f9b7852f), `b058_point3_interp.rs` (4bbf53ba0441b66f4b5a68e9a367e1fddfd4a5b1) + lib.rs wiring + tests/b058_mesh_update_tests.rs. Verified functions include `MeshUpdateModifier::process_clone`, `create_mesh_update_modifier`, `update_meshes_from_particles`.
- int6: all 4 payload files absent (Test-Path = False). No `b0*.rs` files exist anywhere in int6's fo3_gamebryo_core/src. lib.rs declares none of these modules. Search of fo3_gamebryo_core/src, fo3_render/src, fo3_viewer/src for `MeshUpdateModifier|update_meshes_from_particles|create_mesh_update_modifier` → zero hits; the only `NiPSysMeshUpdateModifier` occurrences in int6 are an RTTI name string (fo3_gamebryo_core/src/rtti_objects.rs) and a class-name string (fo3_nif/src/stream_load_save.rs) — pre-existing name tables, not the verified payload.
- **Verdict: stays (a)** — criterion (i) fails; nothing to call, criterion (ii) moot.

### 2. hkawaveletcompressedanimation.cpp (ledger-G078, 21 rows; main merge e4a0830)
Payload in main: `crates/fo3_physics/src/b063_wavelet.rs` (blob 62509bde96b765c0a10908545f87774d8e073c27), `b063_wavelet_decode.rs` (cca8f8beeccfbdf8dd94bc135ea7db2221ad139e), `b063_wavelet_sample.rs` (29882a4cc407f8437cc1c44d8aca707d9eac5296) + lib.rs wiring. Verified functions include `quantization_block_size`, `frame_index_and_fraction`, `swap_compressed_header`, `decode_quantized_block`, `acquire_block_data`.
- int6: all 3 payload files absent. No `b0*.rs` files in fo3_physics/src; lib.rs declares no wavelet module (mods: bhk_rigid, collision_layers, geometry_mesh, mopp, refr_runtime, rapier, traits, short_rows_1, world_core, character_controller, havok_accessors, stdcall_noops). Search of fo3_physics/src (+ rapier/, mopp/ subdirs), fo3_render/src, fo3_viewer/src for `quantization_block_size|frame_index_and_fraction|swap_compressed_header|decode_quantized_block|wavelet` → zero hits.
- **Verdict: stays (a)** — criterion (i) fails; criterion (ii) moot.

### 3. nipsysfieldmodifier.cpp (ledger-G072, 4 rows; main merge 3589e2c)
Payload in main: `crates/fo3_gamebryo_core/src/psys_field_modifier.rs` (blob 9d5f578999022ca9c9211deda9c5a2d84fc58c27) + lib.rs wiring. Verified types/functions include `ParticleFieldModifierState` (`is_equal_to`, `load_binary`, …), `ParticleModifierState`, `FieldObjectState`.
- int6: payload file absent; no `psys*.rs` files in fo3_gamebryo_core/src; lib.rs declares no such module. Search of fo3_gamebryo_core/src, fo3_render/src, fo3_viewer/src for `ParticleFieldModifierState|psys_field_modifier` → zero hits.
- **Verdict: stays (a)** — criterion (i) fails; criterion (ii) moot.

### 4. crt_callback_status_o2_variant.cpp (ledger-G076, 19 rows; main merge 9c7448d)
Payload in main: `crates/fo3_gamebryo_core/src/b058_crt_callbacks.rs` (blob 6943a99efada8858314a0ff8b0eb38456eaf985e), `b058_crt_callbacks2.rs` (5e2f18ef3f7b1b11bc76d42b55b4f24ce15213be) + lib.rs wiring + tests/b058_tests_b.rs. Verified functions include `CallbackRegistry`, `register_float_keys`, `register_callback_set_b`, `register_bezier76_keys`.
- int6: both payload files absent; lib.rs declares no such module. Search of fo3_gamebryo_core/src, fo3_render/src, fo3_viewer/src for `CallbackRegistry|register_float_keys|register_bezier76_keys|b058_` → zero hits.
- **Verdict: stays (a)** — criterion (i) fails; criterion (ii) moot.

### 5. nimatrix3.cpp (ledger-G071, 15 rows; main merge c99590f)
Payload in main: `crates/fo3_gamebryo_core/src/b050_matrix3.rs` (blob 7834e603d712e7fe5cd05a8ba8bfdb7f5e71aa4d), `b050_matrix3_eigen.rs` (04852606d0899ce056e44dc4dd24f9e939935bd8) + lib.rs wiring. Verified functions include `Matrix3Entries` (`from_rows`, `identity`, `multiply`, `multiply_transposed_left`), `transform_points_batch`, `acos_clamped`, `decompose_to_euler_angles`, `make_euler_xyz`, `tridiagonalize`, `eigen_solve`.
- int6: both payload files absent; lib.rs declares no such module. Search of fo3_gamebryo_core/src, fo3_render/src, fo3_viewer/src for `Matrix3Entries|transform_points_batch|decompose_to_euler_angles|acos_clamped|tridiagonalize|b050_` → zero hits.
- **Verdict: stays (a)** — criterion (i) fails; criterion (ii) moot.

### Part 1 summary
All 5 files stay **(a)** (verified and merged into main only; payloads not present in the execution tree, so no live call path can exist). Same pattern as the BL-05 hkmatrix4 precedent. Per the brief, nothing was copied into int6.

---

## PART 2 — EXE-37 milestone build

Procedure followed: EXE-35/36 procedure per S2-BL-04-STATUS.md / S2-BL-05-STATUS.md (preserve prev FIRST → release build in the tree's own target dir → confirm new binary at the shortcut target; build confirmation only, never launch).

### Tree state (A:\Project\openfo3-int6)
- Branch: port/int-20261205
- HEAD: 417d80bcb03b6c9fce3ddf5c778576a362474e5e (verified before and after the build — unchanged; same HEAD as EXE-35 and EXE-36)
- Tracked working tree: clean (`git status --porcelain --untracked-files=no` returned no entries)

### Previous exe preserved FIRST
- Pre-build exe: target\release\fo3_viewer.exe — 10,957,312 bytes, timestamp 2026-12-07 16:32:59 (the EXE-36 binary)
- Preservation copy executed: `Copy-Item target\release\fo3_viewer.exe target\release\fo3_viewer_prev.exe -Force`
- Resulting fo3_viewer_prev.exe: 10,957,312 bytes, timestamp 2026-12-07 16:32:59 (matches the pre-build exe)

### Release build
- Command (in A:\Project\openfo3-int6): `cargo build --release -p fo3_viewer`
- Exit status: 0 (success)
- Cargo result: `Finished release profile [optimized] target(s) in 0.89s` — everything already fresh: int6 HEAD and sources are unchanged since the EXE-35 build (16:32), so cargo relinked nothing. Errors: none. Warnings only (pre-existing style warnings, incl. 52 in fo3_viewer). No code was patched.

### New exe confirmed (NOT run)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (exact shortcut target location)
- Size: **10,957,312 bytes**
- Timestamp: 2026-12-07 16:32:59 (unchanged, because the build was a no-op freshness check)
- SHA-256: 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C — identical to fo3_viewer_prev.exe (the EXE-36 binary)
- The exe was not launched; build confirmation only.

## Result
- PART 1: all 5 integrations stay **(a)** — payloads absent from int6 (verified by blob comparison against main merges 7877c76 / e4a0830 / 3589e2c / 9c7448d / c99590f and by identifier searches across the execution tree); no call chain exists to trace; nothing copied.
- PART 2: EXE-37 milestone build: **SUCCESS** (exit 0). fo3_viewer.exe in place at the shortcut target, 10,957,312 bytes; previous exe preserved as fo3_viewer_prev.exe (10,957,312 bytes). The binary is byte-identical to EXE-36 because int6 is unchanged since EXE-35/36 — EXE-37 is the per-integration update record confirming the current integrated state builds clean; it adds no new content to the exe, consistent with all 5 new integrations being (a).
