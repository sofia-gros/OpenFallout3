# IDENT146 RELEASABLE — PLACEMENT

Verified against BASE (~/workspace/openfallout3/vm-drafts/BASE/crates/, 14 crates):
fo3_bsa, fo3_combat, fo3_esm, fo3_gamebryo_core, fo3_navigation, fo3_nif,
fo3_physics, fo3_render, fo3_save, fo3_script, fo3_testbed, fo3_ui, fo3_vfs, fo3_viewer.

Rules applied (from each row's canon source-file attribution in classified.json):
- src/gamebryo2.2/** -> fo3_gamebryo_core (ident146_rel_gamebryo.rs)
- src/havok/** -> fo3_physics (ident146_rel_havok.rs); plus two Havok-attributed
  staging rows (VA 0x0090efc0 shape stub, VA 0x00a4c6e0 Havok serialize identity)
- game-code rows (src/f3staging/**, src/f3twins/**, src/staging/**) ->
  fo3_gamebryo_core (ident146_rel_game_a.rs / ident146_rel_game_b.rs), following
  the existing BASE convention that TES/game accessor drafts live in
  fo3_gamebryo_core (tes_form.rs, setter_accessors.rs, bound_accessors.rs).
  fo3_viewer was rejected: it is the integration/runtime crate and AGENTS.md
  forbids hardcoding game data into engine code.

All four new modules are <=400 lines.
