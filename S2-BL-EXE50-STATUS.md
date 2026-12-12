# S2-BL-EXE50 STATUS — build lane BL-EXE50 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 20:13 JST
Lane: BL-EXE50
Jobs:
- JOB 1: (a)/(b) determination for the 20 files completed by MG-39 (CALL-01 strengthened standard)
- JOB 2: EXE-50 milestone build in A:\Project\openfo3-int6

## Log
- 20:13 Lane started. Pre-authorization header noted (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). Test-evidence rule noted (2026-12-07 19:49): counts only from log output actually read.
- Context read: S2-MG-39-STATUS.md (22 rows flipped, 20 files completed; PC integrate a457f50, PC main 7e4bc6b, push pending 14; MG-39 recorded (a) for all 20, (b) determination belongs to build lane), S2-BL-EXE49-STATUS.md (method; EXE-49 = 10,957,312 bytes, SHA-256 3B72F138…B100EC25C, int6 HEAD 417d80b).
- The 20 completed canon files (from MG-39 reflect_mg39.py FLIPS map, minus the 2 flipped-but-not-completed f3blk_00ba0000_o2_3.cpp and hkmotionstate.cpp, which are out of scope):
  1. src/f3staging/f3iso_00833470_o2.cpp → fo3_gamebryo_core/dynamic_effect_load.rs (load_dynamic_effect)
  2. src/f3staging/f3iso_00979390_o2.cpp → fo3_physics/havok_geometry_utils.rs (weld_triangle_vertices)
  3. src/fallout/interface/hotkeyswheel.cpp → fo3_gamebryo_core/wb1_a.rs (hotkey_wheel_present; flip-only, already on PC integrate)
  4. src/fallout/misc/saveload/bgssaveloadfile.cpp → fo3_gamebryo_core/core_small2.rs (save_load_name_forward)
  5. src/fallout_shared/bgsdecalmanager.cpp → fo3_gamebryo_core/core_small2.rs (decal_value_lookup)
  6. src/fallout_shared/tesworldspace.cpp → fo3_gamebryo_core/wb2_a.rs (worldspace_cell_key)
  7. src/fallout_shared/tesscriptrunmanager.cpp → fo3_physics/wb1_b.rs (script_world_move; flip-only region)
  8. src/fallout_shared/magic/effectitem.cpp → fo3_gamebryo_core/nb6_c.rs (effect_item_is_hostile)
  9. src/fallout_shared/sky/sky.cpp → fo3_gamebryo_core/wb2_a.rs (sky_entry_store)
  10. src/havok/common/scenedata/alignscene/hkalignscenetonodeoptions.cpp → fo3_physics/wb2_c.rs (align_scene_accumulate)
  11. src/havok/physics/collide/broadphase/hkpbroadphase.cpp → fo3_physics/wb1_b.rs (broadphase_allocator_pair)
  12. src/havok/physics/collide/dispatch/hkpagentregisterutil.cpp → fo3_physics/nb5_i.rs (create_target_agent)
  13. src/havok/physics/collide/query/castutil/hkpworldlinearcaster.cpp → fo3_physics/nb6_d.rs (match_test seam)
  14. src/havok/physics/collide/query/collector/raycollector/hkpclosestrayhitcollector_o2_nood_variant.cpp → fo3_physics/wb2_e.rs (closest_ray_hit_collect + hit_fraction)
  15. src/havok/physics/collide/shape/hkpshapetype.cpp → fo3_physics/wb3_f.rs (shape_type_registration)
  16. src/havok/physics/constraintsolver/constraint/contact/hkpsimplecontactconstraintinfo.cpp → fo3_physics/wb3_g.rs (build_jacobian_contact)
  17. src/havok/physics/dynamics/collide/contactlistener/util/hkpcollisioncallbackutil.cpp → fo3_physics/wb2_f.rs (callback_target_dispatch)
  18. src/havok/physics/dynamics/collide/filter/constraint/hkpconstraintcollisionfilter.cpp → fo3_physics/physics_agents6.rs (ConstraintFilterOwner)
  19. src/havok/physics/dynamics/world/simulation/multithreaded/cpu/hkpcpuintegratemotionjob.cpp → fo3_physics/wb3_i.rs (integrate_motion_job)
  20. src/havok/unplaced/hkmap.cpp → fo3_physics/wb4_f.rs (edge_map_manifold_check; flip-only, byte-identical on PC integrate)
- Running totals before this job (per brief): (b) 8 / (a) 56. Confirmed counts: PASS 7,739 / バグ修正済み 8 / completed files 86/1,267 / push pending 14.
- JOB 1 in progress: presence checks in int6 with integrate as positive control.
- JOB 2 in progress, then DONE (below).

## JOB 2 — DONE: EXE-50 built, byte-identical to EXE-49
- Pre-state VERIFIED (from bl-exe50_check.ps1 output actually read): int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — unchanged from EXE-49; git status showed only pre-existing untracked files (int31–int35 logs, target-int* dirs), NO tracked modifications. Current exe before build = 10,957,312 bytes, SHA-256 3B72F138…B100EC25C = EXE-49 exactly.
- Preserve FIRST: copied fo3_viewer.exe -> fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified; re-verified after build: unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer (script A:\Project\bl-exe50_build.ps1; VM output copy ~/workspace/openfallout3/bl-exe50_build_out.txt).
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 0.92s` (52 warnings, no errors). Cargo found tree up-to-date (HEAD unchanged), no recompilation.
- EXE-50: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-49: YES (same size, same SHA-256).
- Post-build: HEAD still 417d80b, git diff --name-only HEAD = empty.
- Exe NOT launched (build-verified only). Nothing pushed. Ledger not edited. No visible windows (SSH/PowerShell hidden session 0).

## Summary
- JOB 1: all 20 MG-39-completed files = (a) only. None of the verified payloads is present in int6 (int6 still runs the old audit-era crate layout; every payload file absent, every target identifier 0 hits except the pre-existing different-form load_dynamic_effect name in fo3_nif/stream_load_save.rs for f3iso_00833470_o2.cpp, noted). Updated totals: (b) 8 / (a) 76.
- JOB 2: EXE-50 milestone complete; byte-identical to EXE-49 because int6 HEAD (417d80b) did not change (MG-39 merged to integrate/main only, not int6). Prev preserved and verified.
- Confirmed counts (per brief/MG-39): PASS 7,739 / バグ修正済み 8 / completed files 86/1,267 / push pending 14.
Finished: 2026-12-07 20:2x JST
State: COMPLETE
- 20:1x JOB 1 evidence gathered: int6's crates use the OLD audit-era layout entirely (fo3_physics/src = bhk_rigid/character_controller/world_core/...; fo3_gamebryo_core/src = *_dtors/accessors files) — NONE of the 17 payload files (dynamic_effect_load, havok_geometry_utils, wb1_a, core_small2, wb2_a, wb1_b, nb6_c, wb2_c, nb5_i, nb6_d, wb2_e, wb3_f, wb3_g, wb2_f, physics_agents6, wb3_i, wb4_f) exist in int6 (Test-Path False for all 21 checks), and int6 lib.rs files have 0 registrations for any of the new modules. Positive control (integrate): all files exist with the MG-39 payload hashes/lengths, lib.rs registrations present (gamebryo 4, physics 9). git grep over int6 crates for all 18 target identifiers = only hit fo3_nif/stream_load_save.rs (the pre-existing, DIFFERENT load_dynamic_effect stream-loader body MG-39 identified — not the f3iso_00833470 payload); every other identifier 0 hits in int6. Viewer references in int6 fo3_viewer/src = 0. Verdict: all 20 = (a).

## JOB 1 — DONE: all 20 files = (a) only
Per-file verdicts (CALL-01 strengthened standard: (b) requires verified payload present in int6 AND live call path there; payload presence fails for every file, so no call-path question arises):
1. f3iso_00833470_o2.cpp — (a). dynamic_effect_load.rs ABSENT in int6. Note (shadowscenenode-style form difference): int6 does contain a `load_dynamic_effect` name, but only inside fo3_nif/stream_load_save.rs — the different real-stream-loader body, not the verified B002 payload in fo3_gamebryo_core/dynamic_effect_load.rs (integrate control: exists, 5,354 bytes, SHA-256 DEA05939CA03…).
2. f3iso_00979390_o2.cpp — (a). havok_geometry_utils.rs ABSENT in int6 (integrate: 15,759 bytes, A9E1F6D9BDE4…); weld_triangle_vertices 0 hits in int6.
3. hotkeyswheel.cpp — (a). wb1_a.rs ABSENT in int6 (integrate: 12,510 bytes, 17AC202124EB…); hotkey_wheel_present 0 hits in int6.
4. bgssaveloadfile.cpp — (a). core_small2.rs ABSENT in int6 (integrate: 10,648 bytes, 26BB3D114557…); save_load_name_forward 0 hits.
5. bgsdecalmanager.cpp — (a). Same file core_small2.rs absent; decal_value_lookup 0 hits in int6.
6. tesworldspace.cpp — (a). wb2_a.rs ABSENT in int6 (integrate: 22,813 bytes, E9769BB34421…); worldspace_cell_key 0 hits.
7. tesscriptrunmanager.cpp — (a). wb1_b.rs ABSENT in int6 (integrate: 12,253 bytes, 16CB069D1957…); script_world_move 0 hits.
8. effectitem.cpp — (a). nb6_c.rs ABSENT in int6 (integrate: 790 bytes, 0991415627E4…); effect_item_is_hostile 0 hits.
9. sky.cpp — (a). wb2_a.rs absent (see #6); sky_entry_store 0 hits in int6.
10. hkalignscenetonodeoptions.cpp — (a). wb2_c.rs ABSENT in int6 (integrate: 12,926 bytes, 48B8348F108F…); align_scene_accumulate 0 hits.
11. hkpbroadphase.cpp — (a). wb1_b.rs absent (see #7); broadphase_allocator_pair 0 hits in int6.
12. hkpagentregisterutil.cpp — (a). nb5_i.rs ABSENT in int6 (integrate: 31,453 bytes, FA4F00306DC0…); create_target_agent 0 hits.
13. hkpworldlinearcaster.cpp — (a). nb6_d.rs ABSENT in int6 (integrate: 20,091 bytes, 0943C5016E72…); match_test 0 hits.
14. hkpclosestrayhitcollector_o2_nood_variant.cpp — (a). wb2_e.rs ABSENT in int6 (integrate: 14,219 bytes, B7CFDEAAA706…); closest_ray_hit_collect / hit_fraction 0 hits.
15. hkpshapetype.cpp — (a). wb3_f.rs ABSENT in int6 (integrate: 22,886 bytes, 3F229A4EFF16…); shape_type_registration 0 hits.
16. hkpsimplecontactconstraintinfo.cpp — (a). wb3_g.rs ABSENT in int6 (integrate: 30,908 bytes, 661BDB2A8EA9…); build_jacobian_contact 0 hits.
17. hkpcollisioncallbackutil.cpp — (a). wb2_f.rs ABSENT in int6 (integrate: 12,245 bytes, AD6DEAF50906…); callback_target_dispatch 0 hits.
18. hkpconstraintcollisionfilter.cpp — (a). physics_agents6.rs ABSENT in int6 (integrate: 16,440 bytes, B72981ACA8CC…); ConstraintFilterOwner 0 hits.
19. hkpcpuintegratemotionjob.cpp — (a). wb3_i.rs ABSENT in int6 (integrate: 34,298 bytes, 03FEFD619487…); integrate_motion_job 0 hits.
20. hkmap.cpp — (a). wb4_f.rs ABSENT in int6 (integrate: 42,126 bytes, C445A7FF79D4…); edge_map_manifold_check 0 hits.
Updated totals: (b) 8 / (a) 56 + 20 = 76.
Method note: first-pass Select-String -AllMatches match-count returned 0 even on the integrate control (PS 5.1 MatchInfo quirk), so identifier evidence was re-derived with git grep (control-positive, int6-negative as above) plus Test-Path / Get-FileHash / length per file. Raw check output: ~/workspace/openfallout3/bl-exe50_check_out.txt (VM copy); script A:\Project\bl-exe50_check.ps1.
