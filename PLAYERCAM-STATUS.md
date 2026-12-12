# OpenFallout3 — Player / Camera / Controls / Collision parity lane

## RESUMPTION (2026-12-04 14:11 check-in)

- The owner's PC crashed and rebooted ~13:56–14:05 JST. The post-fix full census re-run and the Megaton runtime sim were in flight on the PC and are presumed killed; both must be re-run.
- Clone inventory (last verified contact before the crash, git status): branch `port/fix-player-camera-controls` @ fa42bbd; 18 modified files + untracked `playercam_probe.rs`; **nothing committed yet** — all fixes are working-tree changes. All lane code also exists in VM scratch copies (`~/workspace/openfallout3/playercam-work/`, md5-verified syncs), so no work is lost even if the clone were damaged.
- Fixes complete in code (details below): streaming physics rollback (Fix A), player index remap + FP arms attach (Fix B), door/teleport/NewGame grounding (Fix C), camera spec to GMST/INI values, original key map + pointer-capture look, NoLighting textures, bhkNiTriStripsShape ×7 inflation, loader physics parity (physics-only items) + "ray" filter removal. Verified before the crash: `cargo check -p fo3_viewer` clean; Megaton runtime sim PASS (686 colliders stable, grounded, indices audited); ramp NIF regression PASS post-×7-fix (424.9 = source extent); Megaton volume census post-fix (87 large bodies, all genuine architecture).
- BLOCKER (as of 14:16): SSH to the PC via ssh-pc.sh returns "proxy closed connection" on repeated attempts since the reboot. Remaining work is queued behind it: census re-run → Megaton sim re-run → full workspace `cargo test` → 7 themed commits (local only). Retrying the connection; will proceed immediately when it answers.

## HEAVY-MODE RESUME (2026-12-04 17:13+ JST, finisher lane)

- Owner finished gaming; heavy work authorized at a PC-safe load. This lane is the ONLY building lane (manager serializes heavy builds one lane at a time). Sequential steps, CARGO_BUILD_JOBS=6, windowless.
- **Working-tree verification DONE (17:15):** PC connection is back. Clone git status matches the pre-crash inventory exactly (branch `port/fix-player-camera-controls` @ fa42bbd, 18 modified files + untracked `playercam_probe.rs`, nothing committed). MD5 of all 19 files compared PC ↔ VM scratch copies (`*-src/` + `playercam_probe.rs`): **19/19 byte-identical — the crash lost nothing, no restore needed.**
- Queue executing in order: ① census re-run → ② Megaton sim re-run → ③ full workspace `cargo test` → ④ 7 themed commits.
- ① Census re-run STARTED 17:17 (`cargo test -p fo3_viewer probe_collision_census_full`, CARGO_BUILD_JOBS=6, log `A:\Project\openfo3-re\staging\census-postfix.log`). First attempt failed instantly on a cmd `set` trailing-space quirk (`CARGO_BUILD_JOBS=6 ` unparsable) — fixed with quoted `set`, no code impact.
- **① Census re-run DONE 17:22 — ALL EXPECTATIONS MET.** Per-plugin lines all show orig_collision == port_collision with missing_filter/invisible/adapter = 0. **TOTAL: REFR=739,998, ACHR=3,324, ACRE=4,469, orig_collision=503,664, port_collision=503,664, missing total = 0 (was 797 pre-fix), no_model_entry=71,272 (by construction), missing bases 0 distinct.** Marker class: 11,167 REFRs, original-side collision 30, **port registrations 0 → 30** (parity). Shape families 100% convert (TriMesh 13,825/13,825, ConvexHull 2,046/2,046, Box 528/528, Capsule 350/350, Sphere 31/31, Compound/Other 164/164). **Undecided classes, measured globally (placed instances): phantom_bodies=1,240, sensor_layer_bodies=547** — recorded as measured per the 13:28 no-self-interpretation rule; neither class's treatment changed by this lane. Test: 1 passed in 252 s. Log copied to VM scratch (`playercam-work/census-postfix.log`).
- **② Megaton sim re-run DONE 17:25 — PASS.** `probe_megaton_runtime_sim`: colliders **686, stable through all 3,300 frames** (never stripped); player settles grounded at feet z=12918.219, fell_at=None; index audit tp_idx=18 → player ✓, fp_idx=19 → arms ✓; TP meshes visible in FP = 0. Test 1 passed in 109 s. Note on the count: it did NOT exceed 686 — the loader-parity population (missing 797→0, proven by the census above) does not intersect the sim's spawn-area streaming set (Megaton's filter-skipped markers carry no bodies); the sim's regression purpose — the streaming physics strip — is fully exercised and green. Log in VM scratch (`playercam-work/megaton-sim-postfix.log`).
- **③ Full workspace `cargo test` DONE 17:40 — ALL GREEN: 292 passed, 0 failed, 1 ignored** across 36 suites (fo3_viewer bin suite 49 tests incl. all playercam probes re-run, 333 s; total run 765 s). Log in VM scratch (`playercam-work/fulltest-postfix.log`).
- ④ Commits next: full diff (18 files, +713/−126) split into the 7 theme patches (VM scratch `playercam-work/patches/theme1..7.patch`, hunk-level split for the two mixed files door.rs and main.rs; split verified lossless).
- **④ COMMITS DONE 17:47 — LANE COMPLETE.** Seven themed local commits on `port/fix-player-camera-controls` (no pushes), working tree clean:
  1. `2d5919f` Fix streaming physics strip and stale player actor indices
  2. `4a66eb1` Ground door, teleport and NewGame spawns on the capsule centre
  3. `f51f6cc` Match the original camera and controls spec
  4. `de1c2fb` Resolve BSShaderNoLightingProperty diffuse textures
  5. `47d838b` Stop scaling bhkNiTriStripsShape vertices by HAVOK_SCALE
  6. `9c289af` Build physics for render-filtered REFRs (loader parity)
  7. `9c9f4c5` Add PLAYERCAM diagnostic probes (headless, cfg(test))
- Final state: HEAD tree == the md5-verified working tree that passed census + sim + full workspace test (292/0/1). Ready for integration round 6. Named seams unchanged (FP-arms separate-FOV pass; the two UNDECIDED collision classes — phantom 1,240 / sensor-layer 547 placed instances globally — measured, treatments untouched per the 13:28 rule). Owner playtest checklist below stands.

Lane: `port/fix-player-camera-controls` in `A:\Project\openfo3-playercam` (local clone of port/main @ fa42bbd). Local commits only, no push. Started 2026-12-04 12:19 JST. Last update: 2026-12-04 ~14:10 JST.

## Owner symptoms → verdicts

### 1. Player falls into the void in Megaton — ROOT CAUSE PROVEN (headless repro)

The streaming merge in `crates/fo3_viewer/src/app/update.rs` strips physics from cells that STAY loaded:

- On a grid change, each newly-needed grid is loaded with `load_scene(..., Some(physics_world))` — the sub-load builds physics for **all** cells it reads (including cells already loaded: persistent/gridless cells and neighbours) and registers the duplicates into the shared physics world under the same cell IDs.
- The merge then calls `physics_world.unload_cell_physics(cell_id)` for every sub-loaded cell that was already registered ("shared" cells), intending to remove the duplicates. `unload_cell_physics` removes **all** bodies registered for that cell — the originals AND the duplicates. The cell stays "loaded" (refcount ≥ 1) with its render meshes intact but **zero colliders, forever**.

Headless runtime simulation (real Controller + real streamer cycle at the Megaton spawn, `probe_megaton_runtime_sim`): after the first streaming cycle, `colliders=0`, the player falls from z≈13000 to z≈−58000 over 60 simulated seconds, never grounded. Matches the owner's screenshot/report exactly. In DC the same code path happens to be harmless at spawn (first cycle has no load work there), which is why downtown walked fine.

Fix (DONE, verified): snapshot the physics world's per-cell registry lengths before each grid sub-load; after the load, roll back **only the handles the sub-load added** for shared cells instead of unloading the whole cell.

### 2. Body sinks into the ground in the metro — ROOT CAUSE PROVEN (code)

`crates/fo3_viewer/src/action/door.rs` (door teleport) and `action/teleport.rs` (script MoveTo) set `character_controller.position` — which is the capsule **centre** — to a **floor-level** point:

- door.rs: raycast hit point + 5 → feet end up **59 units below the floor** (capsule half-height 44 + radius 20 = 64). Through thin interior floors the capsule resolves downward → sinking/falling. If the raycast misses, the raw door-marker position is used → feet 64 below floor.
- teleport.rs: marker position used directly as centre → same −64 embedding.

`app/init.rs` world spawn is correct by construction (floor + 65 as centre ⇒ feet ≈ floor + 1); the two teleport paths are not. Fix: centre = floor point + 64 (feet at floor) in both.

### 3. Extra detached arm + camera inside the face — ROOT CAUSE PROVEN (headless audit)

Player actor/mesh indices go stale on any streaming unload and on every door transition:

- `RenderScene::unload_cell` compacts `meshes` and `actors`; `app/update.rs` remaps `refr_bindings` and animators but **never remaps `PlayerActor`'s stored indices** (`third_person_actor_idx`, `first_person_arms_actor_idx`, `third_person_mesh_indices`, `first_person_mesh_indices`).
- Audit after the simulated Megaton streaming cycle: stored TP actor index no longer points at the player actor; stored TP mesh-index list points at 17 visible town meshes. From then on, `PlayerActor::update` writes the player transform/pose into **whatever NPC now occupies those indices** (an NPC body gets glued to the camera — the "face in the camera" and the spare arm beside it), while the real player meshes freeze at spawn.
- Door transitions are worse: `door.rs` replaces `app.scene` wholesale and never rebuilds the player actor, so after any door the player has no valid actor in the new scene at all.

Fix (DONE, verified): remap the player's stored indices on every unload (`PlayerActor::remap_after_unload`, same removed-index lists as bindings/animators); rebuild the player actor into the new scene on door transitions.

Separate, smaller defect in the same area: the first-person arms actor is placed at the player's **feet with yaw-only rotation** (`player/actor.rs`), not attached to the camera — even with correct indices it cannot look right. Fix: attach to the camera eye with yaw **and pitch**. The original renders FP arms with a separate FOV (fDefault1stPersonFOV=55°) pass; the port's single-pass renderer cannot do that without a second render pass — named seam for Phase 12 (see Seams).

### 4. "Megaton is full of markers, can't move" — mechanism narrowed

Census of MegatonWorld (13 cells, 938 REFRs): the named marker families — XMarker ×78, XMarkerHeading ×14, WallMarker ×17 — have **no collision bodies and are already skipped** by the loader filter in the port. They neither render nor block. What the owner saw as "markers everywhere" is consistent with (a) the white untextured plates (symptom 5) reading as marker glyphs, and (b) being stuck because of the physics strip (symptom 1) plus NPC bodies glued to the player (symptom 3). Marker mechanism pinned from evidence: Fallout3.exe contains the strings `EditorMarker`, `EditorMarker:0/1/2`, `EditorMarker.NIF` and the INI key `bEditorMarker`; WallMarker.NIF's geometry node is literally named `EditorMarker:0` (flags 0x0008000e, AppCulled bit NOT set — the mechanism is the node NAME, not the cull flag). The port already implements the same convention: `render::traversal::is_node_hidden` skips EditorMarker/Marker-named geometry, and the loader name-filter skips marker REFRs. Full-population marker numbers are in the census (running).

### 5. White checkered tiles — investigation running

Verdict (measured): missing DDS files are NOT the cause — 2,122 unique diffuse paths checked across all placeable models, only 10 VFS failures, none in Megaton (one is a literal developer test texture `greytestex.dds` missing in the original data too). The Megaton white tiles are the 31 visible REFRs whose NIFs use **BSShaderNoLightingProperty**: `render::find_texture_paths` only handled `BSShaderPPLightingProperty`, so these meshes got the white 2×2 fallback. Affected in Megaton: **FXMegatonWindowLight01 ×15** (the window-light planes — the "tiles" on the shack walls) and CounterLean ×16. Fix (DONE): `find_texture_paths` now resolves the NoLighting property's `file_name` as the diffuse texture.

### 6. F2 wireframe shows frames where nothing is (owner screenshot 13:24) — defect class identified, quantification running

**Owner rule (2026-12-04 13:28, binding for this whole lane): no self-interpretation.** A frame class's treatment is decided ONLY by evidence from the original — does Fallout3.exe's runtime register that class as collision or not, proven from the binary and the data. Guesses about what a frame is "for" (debug / sound / shadow) are NOT a criterion. Where the evidence doesn't decide, the class is recorded as UNDECIDED and left untouched. (This replaces any earlier "keep their real purpose" phrasing.)

**Owner testimony (2026-12-04 13:29, direct evidence of the original's behaviour):** in the real Fallout 3 the player has NO collision with these frames — he has played the original and never once collided with one. Target behaviour: any frame class the port registers as player-collidable is a divergence to fix.

Evidence assembled so far:
- Fallout3.exe contains the full Havok phantom class hierarchy as RTTI: `hkpPhantom`, `hkpSimpleShapePhantom`, `hkpAabbPhantom`, `hkpCachingShapePhantom`, `bhkSimpleShapePhantom`, `bhkShapePhantom`, `bhkAabbPhantom`, `bhkAcousticSpacePhantomCallbackShape`, `bhkWaterPhantomCallbackShape`. In the Havok runtime compiled into the exe, phantoms are a world-object category separate from rigid bodies (hkpEntity); they are never solved as solid bodies.
- Port defect, two stacked mechanisms (code-proven): (1) `fo3_nif::collision::extract_rigid_body` converts `BhkSimpleShapePhantom` blocks into `RigidBodyData` (mass 0 → static solid in Rapier). The original's data model keeps these as phantoms (separate block class in the NIF itself). (2) `fo3_physics::rapier::character::update` queries with `QueryFilter::default().groups(InteractionGroups::all())` — the character controller ignores the layer system entirely, so EVERY registered body blocks the player, including Trigger/AcousticSpace-layer bodies that the port's own `collision_layers.rs` maps as sensor groups (GROUP_5).
- The F2 wireframe draws the same `extract_collision_data` output (`render::collision::extract_collision_lines`), so the wireframe population == the physics population; fixing registration fixes both.
- Megaton quantification (probe `probe_megaton_volume_classes`, measured): **678 bodies placed in Megaton — RigidBody 630, RigidBodyT 48, Phantom 0; sensor/query-layer bodies 0; bodies with no visible object 0.** The phantom/sensor-class hypothesis is DEAD for Megaton (data). Layers present: Static 431, Transparent 189, Clutter 29, Props 21, AnimStatic 4, Terrain 2, TransparentSmall 2.
- **ACTUAL MECHANISM — PROVEN by measurement (2026-12-04): a 7× size inflation in one extraction arm.** `fo3_nif::collision::extract_shape`, `BhkNiTriStripsShape` arm, multiplied the wrapped `NiTriStripsData` vertices by `HAVOK_SCALE` (6.999). That data block is Gamebryo-native geometry data in game units (the same block the renderer draws at scale 1); only Havok-native data (hkPackedNiTriStripsData etc.) is in Havok metres. Proof case: `MegatonRampTurn90Reg.NIF` — strips data real extent 424.9 units → extracted body extent 2973.7 = ×6.999 exactly; its sibling packed-strips body extracted correctly (408.9 ≈ raw 58.42 × 6.999 ✓). Inflated shapes of rotated REFRs (ramps, lanterns, poles) stretch diagonally across the crater, float over rooftops, and block movement where the original has nothing — matching the owner's screenshot and testimony exactly. 95 bodies in Megaton had world extent > 900 before the fix, all on visible architecture (ramps worst: 4227 units wide).
- FIX (done, regression-asserted): the `BhkNiTriStripsShape` arm no longer applies HAVOK_SCALE; comment in code cites the measurement. `probe_ramp_nif_dump` now asserts no body of that NIF exceeds 700 horizontal units.
- Still UNDECIDED (not changed, per the 13:28 rule): (a) `BhkSimpleShapePhantom` → solid-body conversion in the extractor — zero instances in Megaton; global population being counted in the census before any decision. (b) The character controller's `InteractionGroups::all()` query ignoring the layer table — no sensor-layer bodies exist in Megaton, so it decides nothing there; note the ramps' walkable collision is layer 3 (Transparent) ×189, so layer NAME alone is not evidence of non-collision. Both items get census data first.

## Collision census (full population, all 6 ESMs) — method + interim

Method: for every placed REFR in every CELL/worldspace of all 6 ESMs (merged load order), resolve base object → model NIF → `fo3_nif::extract_collision_data` (original side: does the data carry collision?) vs what the port's loader actually builds (same extraction, minus loader-filter skips, minus adapter drops). Classes: normal / dedicated barrier-collision / dev-test markers / actors (ACHR/ACRE counted separately).

**First full run (pre-fix port model)**: REFR=739,998; ACHR=3,324; ACRE=4,469; original-collision REFRs=503,664; port-built=502,867; **missing=797, ALL from the loader name filter** (missing_adapter=0, missing_invisible=0); no_model_entry=71,272 (bases with no model record — no NIF collision by construction). Per plugin (REFR / orig / port / missing_filter / marker REFRs): Fallout3.esm 568,107 / 379,207 / 378,690 / 517 / 7,499; Anchorage 30,182 / 23,530 / 23,484 / 46 / 749; ThePitt 25,056 / 18,619 / 18,588 / 31 / 579; BrokenSteel 34,175 / 25,854 / 25,712 / 142 / 847; PointLookout 50,423 / 30,914 / 30,862 / 52 / 813; Zeta 32,055 / 25,540 / 25,531 / 9 / 680.
**Marker class**: 11,167 marker-family REFRs; original-side collision = 30; port = 0 (all 30 were inside the 797).
**28 missing bases, all filter false positives / over-broad patterns**: substring "ray" → Ashtray ×339, CafeteriaTray01 ×75, Ashtray03Smoke ×68, SurgicalTray* ×126, XrayLightbox01/02/03 ×46, SignGrayDitch ×4, RowHouseTowerAyellow01 ×8, DLC02AshtraySTATIC ×17; "marker" → DLC02MineExplosionMarker ×16 (a real mine-explosion object, model ElectricalSwitch02), DLC04ShovelingMarker ×7, RoadMarker01 ×6, DLC04LargePungaSeedMarker ×1; "glow" → DLC05ButtercupLegLow01 ×7, DLC05ButtercupGlow01 ×1; "effects\" prefix → ForceField impact FX ×101, TranqExit* ×2, Haroldroots ×1, MS10HaroldsHeartNoDD ×1, Box03 ×1.
**Fixes applied**: (1) loader now builds physics for every REFR whose NIF carries bodies, regardless of the render filter (physics-only items, no mesh bindings — `loader::physics::build_physics_only_colliders`); (2) the "ray" substring is removed from the render filter (every hit was a real visible object). Post-fix census re-run: IN PROGRESS (expected missing=0, marker port=30).
**Size axis (added after the wireframe evidence)**: the census originally counted bodies, not sizes — the ×7 bhkNiTriStripsShape inflation (symptom 6) was invisible to it. Megaton before/after: bodies with world extent >900: 95 → 87, and the remaining 87 are genuine architecture whose physics extent matches their rendered extent (houses ~1900, gates 1820, walls ~1500).

Shape-family provenance (port build vs original): the port builds Rapier colliders from the NIFs' own bhk* data via `fo3_nif::collision::extract_collision_data` + `fo3_physics::adapter` — same source data as the original. Conversion by family (distinct models): TriMesh 13,825/13,825; ConvexHull 2,046/2,046; Box 528/528; Capsule 350/350; Sphere 31/31; Compound/Other 164/164 — 100% convert. FO3 data contains no bhkCompressedMeshShape. Character controller parameters are the exception — see spec table below; several were invented and have been replaced with GMST/INI-derived values.

## Camera / controls spec (from the original — sources cited)

Key map decoded from the owner's `FalloutPrefs.ini` [Controls] (written by Fallout3.exe itself; 24/24 entries coherent; format [00][DIK scancode][mouse][gamepad]):

| Action | Original default | Port before | Port after (this lane) |
|---|---|---|---|
| Forward / Back / Slide L / Slide R | W / S / A / D | WASD + arrows | WASD (arrows removed — not in the original map) |
| Use (attack) | Left mouse | — (unbound) | Left mouse |
| Block | Right mouse + Left Alt | — | Right mouse / LAlt |
| Activate | E | E | E |
| Ready Item | R | R | R |
| Crouch/Sneak | Left Ctrl | LCtrl + RCtrl | LCtrl |
| Run | Left Shift | LShift + RShift | LShift |
| Always Run (toggle) | CapsLock | — | CapsLock |
| Auto Move | Q | — | Q |
| Jump | Space | Space | Space |
| Toggle POV | F + middle mouse | F + **V** | F + middle mouse |
| VATS | **V** | (V stolen by POV) | V |
| Menu Mode (Pip-Boy) | Tab | Tab | Tab |
| Rest (Wait) | T | T | T |
| Hotkey 1–8 | 1–8 | 1–8 (partially) | 1–8 |
| QuickSave / QuickLoad | **F5 / F9** | F5/F9 = debug no-ops | F5 / F9 (original wins) |
| Grab | Z | — | Z |

Camera/movement values (Fallout_default.ini + GMSTs from the merged load order, dumped by probe; owner prefs where noted):

| Parameter | Original | Source | Port before |
|---|---|---|---|
| World FOV | 75° | INI fDefaultFOV=75.0 | render actually used OrbitCamera 60° (PlayerCamera's 75° never reached the renderer) |
| 1st-person FOV | 55° | INI fDefault1stPersonFOV=55.0 | not implemented (seam) |
| Pip-Boy FOV | 47° | INI fPipboy1stPersonFOV=47.0 | — |
| Near plane | 5 | INI fNearDistance=5 | 1.0 |
| Mouse sensitivity | 0.0018 rad/count | owner FalloutPrefs fMouseSensitivity | drag-look 0.003, button-held only |
| Mouse look | pointer capture, always-on in explore mode | original behaviour | drag-with-button (removed) |
| 3rd-person shoulder offset | X=40, Z=−10 | GMST FOVERSHOULDERPOSX/Z | 30 / 0 (invented) |
| Wheel FP↔TP threshold | 30 | GMST FVANITYMODEWHEELMIN | 70 (invented) |
| Vanity auto-delay | 120 s | GMST FVANITYMODEAUTODELAY | not implemented |
| Chase smoothing | 0.05 | INI [HAVOK] fChaseDeltaMult | frame-rate lerp 1−0.85^… (different model) |
| Walk speed | 77 | GMST FMOVEBASESPEED | 130 |
| Run speed | 308 | 77 × GMST FMOVERUNMULT 4.0 | 300 |
| Sneak speed | 43.9 | 77 × GMST FMOVESNEAKMULT 0.57 | 90 |
| Eye height (1st person) | 118.0 | skeleton.nif node Camera1st, bind-pose WORLD position z=118.0 (probe-composed) | 124 (claimed "GMST" — no such GMST exists) |
| Focal height (3rd person) | 118.4 | skeleton.nif node Camera3rd, bind-pose WORLD position z=118.4 | 124 (same invented value) |

Note: `f1stPersonCameraHeight` and `fChaseCameraMax` do **not** exist as GMSTs — the port's `camera.rs` comments citing them are fabricated (values partly traced to OpenMW). Being corrected to the INI/GMST/skeleton evidence above.

## Debug keys (preserved as additions; moves recorded)

- F1 help, F2 collision wireframe, F3 fog toggle, F4 headlight, F7 refocus: unchanged.
- **F5 / F9: debug no-ops REMOVED — the original's QuickSave/QuickLoad win** (they were no-op placeholders, so nothing of value moves; the keys now carry the original game actions).
- **F12 free-orbit camera: collides with nothing in the original map, stays** as a viewer addition, as ordered.
- V is no longer a POV key (it is VATS in the original); POV stays on F + middle mouse.

## Seams (named, not fixed here)

- First-person arms separate-FOV render pass (55° vs world 75°): needs a second render pass in fo3_render — Phase 12 material.
- Animation interpolators largely untyped (Phase 12 tail): bind-pose artefacts in NPC/player poses may remain until then; the detached-arm symptom itself is fixed by the index/attachment work above, not by this seam.
- DX12 descriptor-heap exhaustion on large scenes (Phase 12 tail, from the crashfix lane) — unrelated to this lane; Vulkan is the default backend.

## Owner playtest checklist (after this lane lands)

1. Launch the Megaton shortcut: you should spawn standing at the town entrance area, no falling, no extra arm, camera behind/outside your head in 3rd person or clean eye view in 1st.
2. Walk through Megaton town end to end: no invisible walls where the original has none; markers (sound/wind/NPC/light glyphs) neither visible nor blocking.
3. Enter a metro station, walk the platforms/tunnels incl. stairs and ramps: no sinking into the floor, no falling through.
4. Mouse: look around without holding any button; scroll wheel zooms 3rd person and crosses into 1st person at closest; F and middle-click toggle POV; V opens VATS (not POV).
5. CapsLock toggles always-run; Q auto-moves; Z grabs; F5/F9 are quicksave/quickload.

## Verification so far (headless)

- `probe_megaton_grounding`: load-path spawn grounds (feet settle z≈12918, grounded) — proves data/collision build is fine; the fall is a runtime streaming bug.
- `probe_megaton_streamer_cycle`: unload-half of the cycle alone leaves 618/686 colliders and still grounds.
- `probe_megaton_runtime_sim` BEFORE fixes: full cycle → colliders 0, falls forever; player-index audit fails as described.
- `probe_megaton_runtime_sim` AFTER fixes (regression test, assertions on): colliders stay 686 through all streaming cycles, player lands and stays grounded (feet z≈12918), remapped player indices point at FormID 0x7/0x8 exactly, TP body stays hidden in FP. PASS.
- `probe_camera_node_world_pos`: Camera1st bind-pose world (0, −3.7, **118.0**); Camera3rd (0, −3.7, **118.4**) — implemented as the FP eye / TP focal heights.
- `probe_megaton_shader_classes`: visible Megaton REFRs by shader family {PPLighting: 703, NoLighting: 31} — the 31 are the white tiles.
- `probe_texture_census_megaton`: 2,122 diffuse paths, 10 failures, none in Megaton.
- Running: full-population collision census (all 6 ESMs). Remaining: full workspace `cargo test` green; fix commits.
