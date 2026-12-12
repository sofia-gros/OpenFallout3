# S2-BL-EXE52 STATUS — build lane BL-EXE52 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 20:33 JST
Lane: BL-EXE52
Jobs:
- JOB 1: (a)/(b) determination for the 30 files completed by MG-41 (CALL-01 strengthened standard)
- JOB 2: EXE-52 milestone build in A:\Project\openfo3-int6

## Log
- 20:33 Lane started. Pre-authorization header noted (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). Test-evidence rule noted (2026-12-07 19:49): counts only from log output actually read.
- Context read: S2-MG-41-STATUS.md (48 rows flipped, 30 files completed; PC integrate 439c24d, PC main 13ed68a; MG-41 recorded (a) for all 30, (b) determination belongs to build lane), S2-BL-EXE50-STATUS.md (method; EXE-51 = 10,957,312 bytes, SHA-256 3B72F138…B100EC25C per brief).
- The 30 completed canon files (from mg-41/census-post.txt COMPLETE list; exceptions small_11060714_00.cpp and tesscriptcompiler.cpp NOT complete, out of scope):
  1. src/bsaudio/bsaudiomanager.cpp → fo3_gamebryo_core/core_small3.rs
  2. src/f3staging/f3blk_00440000_o2_4.cpp → b001_staging_tables.rs
  3. src/f3staging/f3blk_00440000_o2_7.cpp → b001_staging_tables.rs
  4. src/f3staging/f3blk_00440000_o2_9.cpp → b001_staging_tables.rs
  5. src/f3staging/f3blk_004e0000_o2_3.cpp → b001_staging_tables.rs
  6. src/f3staging/f3blk_00500000_o2_5.cpp → staging_m46_d.rs (flip-only, already on PC)
  7. src/f3staging/f3blk_00500000_o2_7.cpp → staging_m46_a.rs
  8. src/f3staging/f3blk_00540000_o2_3.cpp → b001_staging_logic.rs
  9. src/f3staging/f3blk_00540000_od_2.cpp → b001_staging_logic.rs
  10. src/f3staging/f3blk_00580000_o2_2.cpp → staging_m46_a.rs + b010_ui_tiles.rs
  11. src/f3staging/f3blk_00580000_o2_5.cpp → b001_staging_logic2.rs
  12. src/f3staging/f3blk_005a0000_o2_11.cpp → staging_m46_a.rs
  13. src/f3staging/f3blk_005a0000_o2_13.cpp → b001_staging_logic2.rs
  14. src/f3staging/f3blk_005a0000_o2_15.cpp → b001_staging_logic2.rs
  15. src/f3staging/f3blk_005a0000_o2_3.cpp → staging_m46_a.rs
  16. src/f3staging/f3blk_005a0000_o2_5.cpp → b001_staging_logic2.rs
  17. src/f3staging/f3blk_005a0000_o2_6.cpp → staging_m46_a.rs
  18. src/f3staging/f3blk_005a0000_o2_9.cpp → staging_m46_a.rs
  19. src/f3staging/f3blk_00680000_o2_2.cpp → staging_m46_a.rs + b006_stand_ins.rs
  20. src/f3staging/f3blk_00800000_o2_2.cpp → box_distance.rs
  21. src/f3staging/f3blk_00880000_o2.cpp → vertex_conversion.rs
  22. src/f3staging/f3blk_009e0000_od_4.cpp → havok_geometry_utils.rs (flip-only)
  23. src/f3staging/f3blk_00c20000_o2.cpp → viewer_string_appends.rs
  24. src/f3staging/f3iso_00983070_o2.cpp → havok_geometry_utils.rs (flip-only)
  25. src/f3twins/small_11060551_05.cpp → b015_forwarders.rs
  26. src/f3twins/small_11060612_00.cpp → b038_small_twins.rs
  27. src/fallout/ai/combatcontroller.cpp → core_small3.rs
  28. src/havok/physics/collide/filter/defaultconvexlist/hkpdefaultconvexlistfilter.cpp → fo3_physics/wb1_e.rs (flip-only)
  29. src/havok/physics/collide/shape/hkpshape.cpp → fo3_physics/physics_type_codes.rs
  30. src/staging/blk_00d60000_o2_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp → wv_m47/m01_scalar.rs
- Running totals before this job (per brief): (b) 8 / (a) 76. Confirmed counts: PASS 8,129 / バグ修正済み 8 / completed files 116/1,267 / push pending 0 (GitHub main = PC local main = 13ed68a per brief).
- JOB 1 DONE (below): all 30 = (a).
- JOB 2 DONE (below): EXE-52 byte-identical to EXE-51.
- Note: first EncodedCommand attempt failed (mojibake error, no output); scripts were instead scp'd to A:\Project\ (explicit project paths, inline quoted options) and run with powershell -File. No project output was flagged.

## JOB 1 — DONE: all 30 files = (a) only
Evidence (from bl-exe52_check_out.txt output actually read; script ~/workspace/openfallout3/bl-exe52_check.ps1, scp'd to A:\Project\bl-exe52_check.ps1 and run via ssh-pc PowerShell -File):
- int6 (HEAD 417d80bcb03b6c9fce3ddf5c778576a362474e5e, unchanged): ALL 17 payload files Test-Path False; lib.rs reghits = 0 in both fo3_gamebryo_core and fo3_physics; git grep over int6 crates = 0 hits for ALL 17 spot identifiers; viewer references (crates/fo3_viewer grep for core_small3|b038_small_twins|wv_m47|physics_type_codes) = 0.
- Positive control integrate (HEAD 439c24da4663f0505f5358402723fcbbcdc640a6 = MG-41's 439c24d ✓): all 17 files exist; SHA-256 prefixes match MG-41 payload-hashes.txt exactly for every NEW payload (core_small3 1F9E8A5BCAE5, b001_staging_tables 4247B044D35D, staging_m46_a 2FD1932C2547, b001_staging_logic C4A24D04F3CA, b010_ui_tiles CC5F78A46445, b001_staging_logic2 9ECFA2EE04B4, b006_stand_ins 5D473DB02614, box_distance FA11823F8951, vertex_conversion DC50C08CF6AA, viewer_string_appends 1B2BCF425307, b015_forwarders 4D281F324A55, b038_small_twins 86FB6F6F2E83, wv_m47/m01_scalar CC79318B8527, physics_type_codes 4276A3152A1D); flip-only files present too (staging_m46_d 19,758 bytes 3AF621724059; havok_geometry_utils 15,759 A9E1F6D9BDE4 = same as MG-39 control; wb1_e 9,509 9D8F212A2397). lib.rs reghits GB 15 / PH 3; every spot identifier present via git grep.
- Per CALL-01 strengthened standard, (b) requires verified payload present in int6 AND a live call path there; payload presence fails for every file, so no call-path question arises. No form-difference notes: no identifier of any payload appears in int6 in any form (all 0 hits, unlike BL-EXE50's load_dynamic_effect shadow case).
Per-file verdicts:
1. bsaudiomanager.cpp — (a). core_small3.rs absent in int6; actor_controller_update 0 hits.
2. f3blk_00440000_o2_4.cpp — (a). b001_staging_tables.rs absent; form_type_field_value 0 hits.
3. f3blk_00440000_o2_7.cpp — (a). Same file absent (see #2).
4. f3blk_00440000_o2_9.cpp — (a). Same file absent (see #2).
5. f3blk_004e0000_o2_3.cpp — (a). Same file absent (see #2).
6. f3blk_00500000_o2_5.cpp — (a). staging_m46_d.rs absent in int6 (flip-only on integrate/main only); staging_m46_d 0 hits.
7. f3blk_00500000_o2_7.cpp — (a). staging_m46_a.rs absent; small_category_of 0 hits.
8. f3blk_00540000_o2_3.cpp — (a). b001_staging_logic.rs absent; remove_all_default_extra 0 hits.
9. f3blk_00540000_od_2.cpp — (a). Same file absent (see #8).
10. f3blk_00580000_o2_2.cpp — (a). staging_m46_a.rs + b010_ui_tiles.rs both absent; init_tile_3d 0 hits.
11. f3blk_00580000_o2_5.cpp — (a). b001_staging_logic2.rs absent; codex_resolve_selection 0 hits.
12. f3blk_005a0000_o2_11.cpp — (a). staging_m46_a.rs absent (see #7).
13. f3blk_005a0000_o2_13.cpp — (a). b001_staging_logic2.rs absent (see #11).
14. f3blk_005a0000_o2_15.cpp — (a). Same file absent (see #11).
15. f3blk_005a0000_o2_3.cpp — (a). staging_m46_a.rs absent (see #7).
16. f3blk_005a0000_o2_5.cpp — (a). b001_staging_logic2.rs absent (see #11).
17. f3blk_005a0000_o2_6.cpp — (a). staging_m46_a.rs absent (see #7).
18. f3blk_005a0000_o2_9.cpp — (a). staging_m46_a.rs absent (see #7).
19. f3blk_00680000_o2_2.cpp — (a). staging_m46_a.rs + b006_stand_ins.rs both absent; read_record_353 0 hits.
20. f3blk_00800000_o2_2.cpp — (a). box_distance.rs absent; line_box_squared_distance 0 hits.
21. f3blk_00880000_o2.cpp — (a). vertex_conversion.rs absent; convert_vertex_components 0 hits.
22. f3blk_009e0000_od_4.cpp — (a). havok_geometry_utils.rs absent in int6; weld_triangle_vertices 0 hits.
23. f3blk_00c20000_o2.cpp — (a). viewer_string_appends.rs absent; copy_viewer_string 0 hits.
24. f3iso_00983070_o2.cpp — (a). havok_geometry_utils.rs absent (see #22).
25. small_11060551_05.cpp — (a). b015_forwarders.rs absent; forward_byte_copy 0 hits.
26. small_11060612_00.cpp — (a). b038_small_twins.rs absent; save_with_base4 0 hits.
27. combatcontroller.cpp — (a). core_small3.rs absent (see #1).
28. hkpdefaultconvexlistfilter.cpp — (a). wb1_e.rs absent in int6; wb1_e 0 hits.
29. hkpshape.cpp — (a). physics_type_codes.rs absent; shape_container_code_for 0 hits.
30. blk_00d60000_o2_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp — (a). wv_m47/m01_scalar.rs absent; compare_float_descending 0 hits.
Updated totals: (b) 8 / (a) 76 + 30 = 106.

## JOB 2 — DONE: EXE-52 built, byte-identical to EXE-51
- Pre-state VERIFIED (from bl-exe52_check_out.txt actually read): int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — unchanged since EXE-49/50/51; git status showed only pre-existing untracked files (int31–int35 logs, target-int* dirs), NO tracked modifications. Current exe before build = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C = EXE-51 exactly.
- Preserve FIRST: copied fo3_viewer.exe -> fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified; re-verified after build: unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer (script ~/workspace/openfallout3/bl-exe52_build.ps1, scp'd to A:\Project\bl-exe52_build.ps1; VM output copy ~/workspace/openfallout3/bl-exe52_build_out.txt).
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 0.83s` (52 warnings, no errors). Cargo found tree up-to-date (HEAD unchanged), no recompilation.
- EXE-52: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-51: YES (same size, same SHA-256).
- Post-build: HEAD still 417d80b, git diff --name-only HEAD = empty.
- Exe NOT launched (build-verified only). Nothing pushed. Ledger not edited. No visible windows (SSH/PowerShell hidden session 0).

## Summary
- JOB 1: all 30 MG-41-completed files = (a) only. None of the verified payloads is present in int6 (int6 still runs the old audit-era crate layout; every payload file absent, every spot identifier 0 hits, no lib.rs registrations). Updated totals: (b) 8 / (a) 106.
- JOB 2: EXE-52 milestone complete; byte-identical to EXE-51 because int6 HEAD (417d80b) did not change (MG-41 merged to integrate/main only, not int6). Prev preserved and verified.
- Confirmed counts (per brief/MG-41): PASS 8,129 / バグ修正済み 8 / completed files 116/1,267 / push pending 0.
Finished: 2026-12-07 20:4x JST
State: COMPLETE
