# S2-RA-18T2 — Independent scoped tests for shadowscenelight.cpp (ledger-G008)

- Lane: RA-18T2 (test-runner only; no code, ledger, or verdict edits made)
- Gate: VERIFICATION.md §4(b) independent test leg for shadowscenelight.cpp (ledger-G008). Trace re-audit RA-18 already passed 10/10; this run supplies the missing independent test leg.
- Clone: ~/workspace/openfallout3/vm-drafts/ra-18t (reused from RA-18T, never pushed)
- Commit tested: 43464fdfe9c75301f9aa253f3e82374301b59fe5 (verified via `git rev-parse HEAD` before and after the run; clone working tree clean after the run)
- Environment: VM, `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/ra-18t-target-ra18t2, toolchain 1.99.1 prepended to PATH
- Owner pre-authorization (2026-12-07 14:57 JST) applied throughout; work was not parked.

## Results

### 1. `cargo test -p fo3_gamebryo_core vv19`
- Exit code: 0 (EXIT1=0)
- test result: ok. **10 passed; 0 failed**; 0 ignored; 1028 filtered out
- Tests (all ok): vv19_tests::clear_refs_walks_and_clears_in_range_only, vv19_tests::add_geometry_paths, vv19_tests::fence_creates_only_when_missing, vv19_tests::render_faces_scene_path, vv19_tests::render_faces_mode7_mask_skips, vv19_tests::shadow_pass_order, vv19_tests::shadow_update_plane_cull, vv19_tests::shadow_update_fade_and_dirty, vv19_tests::teardown_order_and_fields, vv19_tests::walk_recursion_and_dispatch

### 2. `cargo test -p fo3_gamebryo_core b055`
- Exit code: 0 (EXIT2=0)
- test result: ok. **15 passed; 0 failed**; 0 ignored; 1023 filtered out
- Tests (all ok): b055_tests::activate_pending_moves_last, b055_tests::attenuation_cases, b055_tests::alloc_inits, b055_tests::lazy_and_tag, b055_tests::name_table_and_copy_state, b055_tests::pixel_conversion, b055_tests::pop_front_back_order, b055_tests::pop_part_cases, b055_tests::registry_remove_swap, b055_tests::remove_at_middle_and_element, b055_tests::scalar_deleting_and_arg_store, b055_tests::shader_range_and_face_bit, b055_tests::shadow_defaults_and_translation, b055_tests::staging_a_pure, b055_tests::staging_c_defaults

## Notes
- First attempt ran in a foreground/background exec session and was SIGTERM-killed (exit signal 15, no output) while still queued waiting for the shared flock — no tests had run and no results were produced by that attempt. Per the owner's pre-authorization, the lane did not park: the same commands were re-launched detached (setsid + flock, same discipline, same private target dir) and ran to completion once the lock was acquired. Full log: ~/workspace/openfallout3/ra-18t2-scratch/test.log (runner: ~/workspace/openfallout3/ra-18t2-scratch/run.sh).
- Private target dir deleted after the run (verified absent).
- No failures to report; no code, ledger, or status/verdict flips were made by this lane.
