# S2-V-DOORS verification status

- Lane: S2-V-DOORS (verification, Step C protocol). Target: commit 8a32595 on
  A:\Project\openfo3-s2-w02 (branch port/s2-w02) — S2-W1-DOORS, DOORSLOPE-DIAG
  rows D-A1..D-A4. No code fixed in this lane; local reads only, no commits,
  no pushes.
- Verdict: **verified-PASS** (independent element re-audit PASS + scoped PC
  build/test PASS). STEP2-STATUS.md flipped for the D-A1..D-A4 scope as
  stated by the lane.

## Independent element re-audit (diff 8a32595 vs 2413b32, 8 files, +617/-93)

1. **D-A1 lock access — PASS.** `player_lock_access` (fo3_viewer
   action/interact.rs), applied to doors AND containers:
   - already unlocked (`vm.is_unlocked`) → Proceed (first check);
   - lock key form held (`get_item_count(key) > 0`) → `vm.unlock` in place +
     Proceed;
   - otherwise `lock_band(level)` (fo3_ui): level 255 → band 5 (Impossible),
     so key-only locks stay shut without the key and open with it (key check
     runs before the band check);
   - band != Impossible AND bobby pins > 0 → LockPickMenu route
     (`ViewerMode::Lockpick` + new ui/lockpick.rs `LockpickUiState`);
     pins == 0 → Blocked with message;
   - menu gate = pre-existing fo3_ui `gate()`: `menu_band` clamps band to
     0..4, skill read via `player_actor_value("Lockpick")` = AV index 36
     (0x24, confirmed in fo3_esm actor_values.rs), SkillTooLow prints the
     canon refusal text "You need a lockpick skill of {} to pick this lock.";
   - pin consumption on break: `on_pick_broken` → `vm.remove_item(FormId(
     0x0000000A), 1)`, session redrawn while pins remain, menu closes at 0;
   - unlock recorded on success: `on_unlocked` → `vm.unlock(target)`
     (covers both the pick-success and Force Lock success paths).
2. **D-A2 transform-controller physics — PASS.** loader/cell.rs now also
   collects animated (NiTransformController) items into `animated_items`;
   loader/physics.rs extracts the shared `build_refr_binding` builder (the
   normal path's binding construction is byte-for-byte the pre-existing
   logic) and adds `build_animated_static_physics`, which registers NIF
   colliders via `add_nif_collision_with_user_data(..., *form_id as u128)`
   (fo3_physics sets the collider `user_data` from that argument — verified
   in rapier/world.rs) and builds bindings from the mesh ranges captured
   around the unchanged `scene.add_animated_static` render call
   (`animated_mesh_ranges`). Render path itself unchanged.
3. **D-A3 Wasteland fallback — PASS.** action/door.rs: the
   `ViewerTarget::World("Wasteland", grid)` fallback is GONE (only occurrence
   of "Wasteland" in the diff is the removed line); an unresolvable
   destination now logs the destination door form id and returns without a
   transition — canon teleport-info ctor has no fallback.
4. **D-A4 static enable evaluation — PASS.** fo3_esm RefrRecord gains
   `record_flags` (from the record header) + `initially_disabled()` =
   flag 0x800. loader/cell.rs `refr_enabled` (recursive, depth cap 16):
   XESP present → state follows the parent (XESP overrides the refr's own
   0x800 flag), XESP flags 0x01 → inverted; no XESP → `!initially_disabled`;
   unresolved parent (not in the loaded-cell index) → enabled (default).
   The single refr loop in `prepare_cell_targets` skips disabled refrs
   before building render items, physics items, physics-only items and
   interactables (`try_resolve_interactable` is inside the same loop), and
   the door-spawn-point selection skips them too — so the evaluation applies
   to the spawn/render/physics/interactable sets. Static (loader-time) only,
   as scoped.
5. **Scope honesty — PASS.** No claim anywhere in the diff/comments that the
   lockpick XP reward (iXPRewardPickLock) is granted (no XP code or comment
   in the diff; the lane status records it as an absent seam), terminals
   remain on the pre-existing `is_unlocked` gate in the Terminal arm of
   perform_interact (hacking path, untouched by the diff), and D-A4 is
   presented as static loader-time evaluation only (no runtime Enable/Disable
   modelling claimed).
6. **Naming — PASS.** `git diff` grep for FUN_/DAT_/Cls_/GlobalObject/f3blk
   identifiers across all 8 files (code + comments): zero matches.

## Scoped build+test (PC, windowless, via ssh-pc.sh)

- Disk pre-check: A: 117.75 GB free, C: 32.65 GB free (both ≥ 30 GB floor).
- Env: CARGO_TARGET_DIR=A:\tmp\s2t-w02 (private), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- `cargo check -p fo3_esm -p fo3_ui -p fo3_viewer` — **PASS** (CHECK_EXIT=0;
  only pre-existing warnings). Both lane-flagged compile-risk points compiled
  clean: the fo3_ui root re-exports (gate / lock_band / LockGate /
  XorShiftRng / UiSettings) and the fo3_physics RigidBodyHandle path in the
  extracted `build_refr_binding` signature.
- `cargo test -p fo3_esm -p fo3_ui -p fo3_viewer` — **PASS** (TEST_EXIT=0),
  **200 passed / 0 failed / 1 ignored**:
  - fo3_esm: 110 passed / 0 failed (73 unit + 37 integration incl. real-data
    suites);
  - fo3_ui: 36 passed / 0 failed (33 unit + golden_formulas_differential 1 +
    golden_real_data 2);
  - fo3_viewer: 54 passed / 0 failed / 1 ignored (53 unit incl. the
    playercam/streaming real-data probes + no_engine_hardcoded_game_data 1).

## Remaining (not part of the flipped scope)

- D-A2 visual behaviour in the real runtime: for non-teleport animated
  doors the actor-instance animation player and InteractiveAnimator may
  both write the binding mesh ranges — collision + activation (the defect
  fixed here) do not depend on it; a real-runtime visual check remains
  open, as recorded by the implementation lane.
- Lockpick XP reward seam, terminal hacking path, runtime script
  Enable/Disable: out of scope as stated, unchanged.
