# Phase 5 — World streaming trustworthiness — STATUS

Lane started 2026-12-04 (JST). Scope: COMPARISON Tier-0 gap #7 (repo M2:
per-grid cell ownership, incomplete unload of physics/interactables/scripts,
per-load cache resets) + NAVM typed-map loader fix (Phase 1 finding: typed
map loads 0 records even from Fallout3.esm alone; raw index reaches all
NAVM records).
Baseline: f2ad34e (port/staged-changeset); cargo tests 99 passing.
Canon: original binary (Ghidra project fallout3) + real data.

## Log
- 04:0x — Read PLAN.md Phase 5, COMPARISON gap #7, PHASE1-STATUS NAVM note.
  Working copy ready: A:\Project\openfo3-p5, branch port/p5-streaming
  @ f2ad34e, origin = GitHub, identity set, clean. Local commits only.
- 04:1x — DEFECT INVENTORY (code-read, before fixes):
  NAVM: reader.rs read_all_navmeshes_map only descends into group types
  {6,8,9,0}; cell block/sub-block groups (types 2,3,4,5) are SKIPPED
  wholesale -> every NAVM nested under a cell block is missed -> map = 0.
  Raw flat index reaches all 8,750 (Fallout3.esm alone: 7,198).
  Phase 0 audit: NAVM parser misses only EDID (17 occurrences).
  STREAMING (viewer update.rs + loader + scene + physics):
  D1. loaded_cells_by_grid: ALL cells of a multi-grid diff load are
      recorded under the FIRST grid only -> wrong cells unloaded /
      other grids' cells never unloaded (leak).
  D2. Diff load uses data_dir hardcoded "A:/Project/OpenFallout3"
      (that path has NO Fallout3.esm -> first grid crossing panics in
      EsmReader::open expect) instead of self.data_dir. Also violates
      M2 prohibition on hardcoded absolute paths in the update loop.
  D3. Diff load creates FRESH NifCache + texture cache per load
      (M2 §2 per-load cache reset) instead of self.nif_cache/texture_cache.
  D4. Diff load's physics world is DISCARDED: streamed cells get no
      collision in the live world; refr_bindings of diff loads also
      discarded (doors/containers in streamed cells dead).
  D5. unload path calls ONLY scene.unload_cell: physics colliders/bodies
      never removed (RapierPhysicsWorld::unload_cell_physics exists but
      has ZERO callers; it also leaks rigid bodies — only collider
      handles are tracked, bodies stay in rigid_body_set).
      Interactables, placed lights, markers, animators, AI actors of
      unloaded cells all remain (leaks + dangling refs).
  D6. RenderScene::append does not offset mesh indices
      (anim_skin_meshes / anim_rigid_meshes / refr_mesh_ranges /
      actors' anim lists) -> appended scene's animated meshes point at
      the previous scene's meshes.
  D7. RenderScene::unload_cell removes meshes but does not remap the
      index-bearing lists -> surviving entries dangle or point at
      other cells' meshes after the retain shift.
  D8. Initial World load never registers with the streamer
      (loaded_grids / loaded_cells_by_grid empty, current_grid None)
      -> first check_update re-loads the whole 3x3 (duplicates).
  D9. Door transitions: streamer left stale (old world_edid/grids for
      interior scenes; not recreated for a new world); app.markers not
      replaced (old cell markers remain, new cell's missing).
  D10. Script GameMode dispatch runs for EVERY dispatcher instance
      each frame -> scripts of unloaded cells keep executing (M2:
      old cell's scripts must not remain active). Dispatcher instances
      are also the persistent-state store (local_vars) and M2 requires
      that state to SURVIVE unload -> fix = suspend/resume seam, not
      instance removal.
  Also: read_cells_in_world_region radius-0 reads return grid-None
  cells (e.g. persistent cell) for EVERY grid -> shared-cell
  refcounting is genuinely required (M2 §1).

## 2026-12-04 04:32 JST — Steps 3–5 implemented, cargo check green
- fo3_render: append() now offsets anim lists / refr_mesh_ranges / actor anim lists; unload_cell() removes + remaps all index-bearing lists and returns removed mesh indices; pub remap_mesh_index + unit tests; add_animated_static & add_actor take cell_id and tag their meshes + actor.
- fo3_script: EventDispatcher.suspended set + suspend/resume; GameMode skips suspended; attach clears suspension; instance state (local_vars) preserved. Bookkeeping test added.
- fo3_viewer: WorldStreamer refcounted register/unregister + 4 unit tests; check_update no longer mutates loaded set before load. Loader: LoadedSceneResult gains cell_ids / cells_by_grid / markers_by_cell / script_attachments; physics_target param (streaming builds physics directly into the live world, registered per cell); build_cell_physics uses register_cell_objects; D11 fixed (physics items = non-animated only, aligned with refr_mesh_ranges). InteractableObject/PlacedPointLight carry cell_id.
- update.rs streaming rewritten: self.data_dir + shared caches (D2/D3 fixed), per-grid loads registered under their own grid (D1 fixed), shared-cell dedup via sub-scene filtering, unload removes scene+physics+interactables+lights+markers+bindings+animators+AI and suspends scripts (D4/D5 fixed), streamed loads register AI + base/refr scripts.
- init.rs registers initial World cells with the streamer (D8); door.rs replaces markers and rebuilds/drops the streamer per target (D9).
- cargo check -p fo3_viewer: 0 errors (warnings only, pre-existing volume).
- NEXT: commit this unit; then Step 6 real-data integration test; Step 7 full cargo test + NAVM harness.

## 2026-12-04 05:0x JST — Step 6 first run: exterior cycles PASS, interior found a real leak class
- streaming_tests::streaming_cycles_over_real_data_return_to_baseline PASSED: B-only = 71 meshes / 21 collision / 46 refr_ranges / 22 bodies / 22 colliders / 46 bindings; A+B = 431 / 151 / 195 / 167 / 167 / 195 (+16 interactables, 8 actors); 3 cycles, unload A == B-only baseline exactly, unload both == all zero, refcounts empty.
- interior test FAILED on bindings leak: bindings whose mesh range is empty (meshless REFRs) can't be attributed by the remap-or-drop heuristic. Fix: explicit ownership ledger — LoadedSceneResult.refrs_by_cell (all REFR ids per cell), ViewerState.refrs_by_cell accumulated on load and consumed on unload (update.rs + test mirror; init/door set it). Remap stays as the index-integrity mechanism for survivors.
- NOTE: /tmp was wiped by a service restart (the known tmpfs hazard); scratch moved to ~/workspace/openfallout3/p5-scratch/ (put.sh/fetch.sh recreated there). PC tree unaffected.
- Re-run of both tests in progress.

## 2026-12-04 05:5x JST — PHASE 5 COMPLETE
Commits on port/p5-streaming (local only, NO push), tree clean:
- bae7427 NAVM typed map fix (reader group descent + EDID)
- 621db77 physics cell ownership (rigid bodies tracked per cell)
- 02afcfe streaming ownership/unload integrity + script suspend/resume
- 8fc5856 real-data streaming cycle tests + per-cell REFR ownership ledger (refrs_by_cell)
- 8ad23f2 NAVM typed-map census test over all 6 masters

VERIFICATION (all headless; in-game behaviour NOT exercised):
- NAVM: typed map 0 → 7,198 (Fallout3.esm) / 8,750 (all 6 masters: 7198+232+208+499+540+73). diff-harness-p5 esm --type NAVM over 6 masters: 932,168 records walked, NAVM 8,750, typed parse ok 8,750, parse ERRORS 0, subrecord drops 0 (consumed table regenerated for NAVM: EDID added, matching the parser's SUB_EDID use).
- Streaming cycles over real data (fo3_viewer streaming_tests, mirrors update.rs procedure): exterior B-only = 71 meshes/21 collision/8→0 actors... exact: B-only Counts{meshes 71, collision 21, actors 0, refr_ranges 46, bodies 22, colliders 22, bindings 46}; A+B Counts{meshes 431, collision 151, actors 8, refr_ranges 195, bodies 167, colliders 167, interactables 16, bindings 195}; 3 cycles: unload A == B-only baseline exactly; unload both == all-zero; streamer refcounts empty; binding indices validated in-range after every append/unload. Interior (Vault101d): load → unload all cells → meshes/actors/bodies/colliders/interactables/lights/bindings all 0.
- Physics unit test: two-cell unload returns counts to baseline, raycast still hits survivor, 3 cycles stable.
- Full workspace cargo test: 113 passed / 0 failed (99 baseline + 14 new: esm +3, physics +1, render +3, script +1, viewer +6).

Defect disposition D1–D13: all fixed (D1 per-grid registration; D2 self.data_dir; D3 shared caches; D4 physics built into live world + bindings merged with offset; D5 full per-cell unload incl. physics/interactables/lights/markers/bindings/animators/AI/scripts; D6 append offsets; D7 unload remaps; D8 init registers cells; D9 door replaces markers + rebuilds streamer; D10 dispatcher suspend/resume preserving local_vars; D11 physics items aligned with refr_mesh_ranges; D12/D13 animated statics + NPC actors cell-tagged).
Known residuals (pre-existing, out of scope, noted not fixed): (a) REFR-attached scripts (SCRI on REFR) were never attached for world cells at init (setup_scripts_for_cell only handles a named cell) — streamed cells now DO attach them via script_attachments; init path unchanged. (b) Door transitions don't re-run AI/script setup for the destination cell (pre-existing). (c) Animated statics still get no physics binding (pre-existing limitation, unchanged). (d) Load failure mid-stream still aborts via the loader's expect() panics (pre-existing failure mode).
Disk at finish: A: 219.9 GB free; C: 29.3 GB (unchanged from lane start; all Phase 5 work on A:; the daily guard owns C: cleanup).
