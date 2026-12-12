# S2-TEST-07-STATUS — independent test lane TEST-07

- Role: independent test leg for the vv19 draft bodies (shadowscenelight.cpp rows add_shadow_object / render_faces). No code modified, no ledger flipped.
- Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop occurred.
- Tree: ~/workspace/openfallout3/vm-drafts/vv-19 @ commit 43464fdfe9c75301f9aa253f3e82374301b59fe5 (HEAD "VV-19 verification fixes: shadowscenelight.cpp partial rows implemented from canon trace"), working tree clean at run start.
- Commands (both under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/test-07/target):
  1. cargo test -p fo3_gamebryo_core vv19
  2. cargo test -p fo3_gamebryo_core b055
- Full outputs: test-07/vv19.log, test-07/b055.log. Target dir deleted after testing.

## Results (independent run, 2026-12-07 19:0x–19:2x JST)

1. `cargo test -p fo3_gamebryo_core vv19` — exit 0. **10 passed; 0 failed; 0 ignored; 1028 filtered out.**
   Tests: clear_refs_walks_and_clears_in_range_only, add_geometry_paths, shadow_pass_order, shadow_update_fade_and_dirty, render_faces_scene_path, teardown_order_and_fields, shadow_update_plane_cull, walk_recursion_and_dispatch, render_faces_mode7_mask_skips, fence_creates_only_when_missing — all ok. Full output: test-07/vv19.log.
2. `cargo test -p fo3_gamebryo_core b055` — exit 0. **15 passed; 0 failed; 0 ignored; 1023 filtered out.**
   Tests: lazy_and_tag, activate_pending_moves_last, pixel_conversion, alloc_inits, attenuation_cases, name_table_and_copy_state, pop_front_back_order, pop_part_cases, remove_at_middle_and_element, scalar_deleting_and_arg_store, registry_remove_swap, shader_range_and_face_bit, shadow_defaults_and_translation, staging_a_pure, staging_c_defaults — all ok. Full output: test-07/b055.log.

- No failures. No code modified (tree still clean at 43464fd after the run). Private target dir test-07/target deleted after testing.
- This independently confirms VV-19's self-reported vv19 10/10 at 43464fd, and adds an independent b055 15/15. The test leg RA-18 could not run (execution-risk block) is now closed.
