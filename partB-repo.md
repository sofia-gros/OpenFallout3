# Step 5 — Part B: REPO-side inventory (sofia-gros/OpenFallout3)

Scope: `A:\Project\OpenFallout3` @ main == origin/main == `58cfc508` (2026-09-24),
read from a working-tree copy on the VM (2026-12-04). The tree carries a
**staged, uncommitted 20-file changeset (+772/−113)**; the copy reflects the
working tree, so every capability below is marked **[committed]** or
**[STAGED-only]** where the staged diff (exports/staged-diff.txt) is the
difference. The tree was not modified.

Method: full file census, module maps (lib.rs / records/mod.rs / NifBlock
enum / dispatch tables), targeted greps (todo!/unimplemented! = **zero in the
whole tree**; stub markers; save/ini/esp/combat searches), README /
ARCHITECTURE / docs / knowledge cross-read, and the staged doc
`docs/development_milestones.md` (the repo's own newest self-assessment —
candid and largely consistent with the code).

## B.0 Workspace census

47,285 lines of Rust, 11 crates, 185 .rs files. Plus: `docs/` (plan.md,
work_progress.md, bug.md, gamebryo_porting_plan.md, 5 screenshots, a committed
run log `scene.log`), `knowledge/` (36 spec/gap notes), `references/` (837 MB:
OpenMW, nifxml, NifSkope, bevyout sources — reference material, not code),
`tests/` (Python SendInput E2E harness + committed `e2e_run.log`).

| Crate | .rs lines | Role | One-line verdict |
|---|---|---|---|
| fo3_gamebryo_core | 214 | NiTransform/NiBound/colors over glam | Implemented (types only; no scene-graph runtime) |
| fo3_bsa | 506 | BSA v104 reader | Implemented for reading (see limits) |
| fo3_vfs | 357 | Loose+BSA virtual FS | Implemented, minimal |
| fo3_esm | 8,311 | ESM parser + typed records + master context | Partial — ~36 of ~100 record types typed |
| fo3_nif | 4,766 | NIF v20.2.0.7 parser | Partial — 47 block types typed, rest raw |
| fo3_navigation | 283 | NAVM graph + A* | Implemented, basic |
| fo3_physics | 1,039 | Rapier3D backend + KCC | Partial — shapes + character controller; no constraints/ragdoll |
| fo3_render | 11,263 | wgpu renderer, skinning, KF anim, FaceGen, UI XML | Partial — no water/particles/shadows/LOD |
| fo3_script | 10,083 | SCTX parser + AST VM + SCDA executor + CTDA | Partial — source-text VM broad, bytecode VM = 5 opcodes, CTDA ≈11 functions + true-fallback |
| fo3_viewer | 10,368 | Game runtime (winit/wgpu) | Partial — viewer + vertical slices; no save/load, no Pip-Boy, no combat, DLC unreachable |
| fo3_testbed | 95 | Standalone mesh viewer binary | Implemented (dev tool) |

## B.1 Crate by crate

### fo3_bsa — implemented (read path)
- header.rs / hash.rs / reader.rs: BSA v104 header, Bethesda hash, folder/file
  records, per-file zlib with the 0x40000000 compression-toggle bit honoured
  (reader.rs:233-260). **[committed]**
- Limits: read-only (no BSA writing — the original engine doesn't write BSAs
  either, so this is not a behavioural gap); no v103 (Oblivion) support —
  irrelevant for FO3.

### fo3_vfs — implemented, minimal
- manager.rs: mounts loose dir + multiple BSAs, path normalisation
  (case/separator), prefix/suffix lookup used by audio. No archive
  load-order/override semantics beyond mount order. **[committed]**

### fo3_esm — partial
- Low level (reader.rs, 1,011 lines): full GRUP/record walk of any plugin
  file, zlib-compressed records handled (reader.rs:105-115), subrecord
  splitting, streaming + seek. This layer loses nothing. **[committed]**
- Typed record parsers (records/, 26 modules): TES4, GMST, STAT, SCOL(? via
  items), DOOR, ACTI, FURN, CONT, TERM, SCPT, GLOB, LIGH(T), MISC, BOOK,
  ALCH, KEYM, WEAP, AMMO, ARMO, NPC_, CELL, WRLD, REFR, LAND, NAVM, LTEX,
  TXST, OTFT, HAIR, LVLI, DIAL, INFO, QUST, PACK, IDLE, MESG, SOUN —
  ≈36 types with real structs. `types.rs` defines only 41 REC_* constants.
- **Absent typed parsers** (records exist in the ESM, raw-walked only):
  CREA (constant defined, no parser — creatures have no typed path at all),
  RACE, EYES, CLAS, FACT, GRAS, TREE, ROAD, REGN, WATR, WTHR, CLMT, EFSH,
  EXPL, DEBR, IMGS, IMAD, FLST, PERK, BPTD, ADDN, AVIF, APPA, ARMA, ECZN,
  LGTM, MUSC, INGR, LSCR, ANIO, DOBJ, LVLN, LVLC, IDLM, NOTE, PROJ, TACT,
  MSTT, RFCT and more (exact original-side set: Part A census).
  Consequences: no creatures as typed actors, no races/eyes (chargen is
  hand-rolled in the viewer instead), no weather, no water, no perks, no
  factions, no imagespace (IMGS/IMAD — the viewer fakes image-space with
  string matching on EDID fragments, see staged milestones M0), no
  explosions/projectiles/notes.
- EsmMasterContext (master.rs): typed HashMaps for ~17 categories
  (model/npc/armor/outfit/hair/lvli/light/script/quest/pack/idle/mesg/soun/
  topic/info/navm + EDID maps). **Single-file only**: built from one ESM
  path; no master list, no override resolution, no load order.
- The viewer hardcodes that one file: `init.rs:38` joins `"Fallout3.esm"`;
  `initialize_vfs` mounts only 5 of the game's 16 BSAs (Meshes, Textures,
  Misc, Sound, Voices — **MenuVoices and all 10 DLC BSAs are never
  mounted**). → All 5 DLCs are completely unreachable at runtime.
  **[committed]**

### fo3_nif — partial
- file.rs/header.rs: v20.2.0.7 header, block table, per-block dispatch;
  parse failures degrade to `NifBlock::Unknown { type_name, data }` (raw
  bytes preserved, stream stays aligned) — reading never breaks, semantics
  do. **[committed]**
- Typed coverage: **47 `NifBlock` variants** (blocks/mod.rs): NiNode,
  BSFadeNode, NiTriShape/Data, NiTriStrips/Data, BSShader{PPLighting,
  NoLighting}Property, BSShaderTextureSet, NiMaterialProperty,
  NiAlphaProperty, NiStencilProperty, BSXFlags, NiString/Integer/Float
  ExtraData, BSBound, NiSkinData/Instance/Partition,
  BSDismemberSkinInstance, NiStringPalette, NiTransform{Interpolator,Data,
  Controller}, NiControllerSequence, NiBSpline{BasisData,Data,
  CompTransformInterpolator}, and 17 bhk/hk collision types.
- **Absent (fall to Unknown)**, verified by grep against the enum:
  NiLODNode, NiSwitchNode, NiBillboardNode, NiCamera, NiPointLight /
  NiDirectionalLight / NiSpotLight (no in-NIF lights at all),
  NiParticleSystem + modifiers, NiTexturingProperty, NiZBufferProperty,
  NiVertexColorProperty, NiSpecularProperty, NiWireframeProperty,
  NiMorphData / NiGeomMorpherController (FaceGen morphs are instead
  re-implemented from EGM/EGT in fo3_render/facegen.rs), NiVisController,
  NiTimeController base behaviours, bhk constraints
  (bhkRagdollConstraint, bhkHingeConstraint, …), BSSegmentedTriShape,
  NiPixelData/NiSourceTexture (textures are external DDS — by design).
  nif.xml defines ~200 block types for this version family; FO3 files use
  a subset (Part A gives file-format census; a block-type census of real
  NIFs was not part of A2's scope and is flagged as follow-up in the
  synthesis).

### fo3_navigation — implemented, basic
- graph.rs builds a NavGraph from NAVM records (vertices/triangles/door +
  external connections parsed in fo3_esm navm.rs); astar.rs A* over
  triangles; path.rs NavPath. Viewer ai.rs uses it for package movement.
  Milestones M3 (repo's own doc) lists what's missing: spatial index for
  nearest-poly (currently distance scan), funnel/string-pulling, arrival/
  failure semantics. **[committed]**

### fo3_physics — partial
- Rapier3D backend (rapier3d 0.22): bhk shape conversion (box/sphere/
  capsule/convex hull/packed tristrips via fo3_nif collision.rs),
  static/dynamic bodies, raycast, Kinematic Character Controller with
  slope/step/ground handling. Collision layers mapped from Havok layers.
- Absent: constraints/joints, ragdoll, rigid-body activation islands
  behaviour, buoyancy/water, Havok material response tables — i.e. a
  physics *approximation*, not Havok behaviour. The original's physics is
  Havok (in the exe, Part A); equivalence here is aspirational.
  **[committed]**

### fo3_render — partial
- Implemented: wgpu pipeline (wgpu 24), forward renderer with
  opaque/alpha-test/alpha-blend pass separation and distance-sorted
  transparency; diffuse + tangent-space normal + glow maps; LAND
  multi-texture splatting (BTXT/ATXT); cell ambient + directional +
  placed point lights (from LIGHT records, not NIF lights); fog;
  CPU skinning + GPU bone-palette skinning (gpu_skin.rs, NiSkinPartition);
  KF playback (animation.rs 1,089 lines: NiTransformInterpolator
  linear/slerp + B-spline), NiControllerSequence blending (sequence.rs);
  FaceGen EGM/EGT morph + texture composite (facegen.rs 701 lines);
  DDS loading (ddsfile crate, mipmaps); .fnt font + 2D text batch
  (ui/); partial parser+runtime for the game's own menu XML + texture
  atlases (ui_xml/ — used for HUD elements); scene graph traversal with
  bounds/culling (scene/).
- Absent (grep-verified zero hits for water|particle|shadow in
  fo3_render/src): **no water rendering, no particle systems, no shadow
  maps**, no LOD switching (NiLODNode unparsed), no environment/cube
  mapping beyond basic specular, no decals, no distant-LOD terrain
  (FO3's object/terrain LOD system), no SpeedTree, no post-processing
  chain (HDR/bloom/imagespace — the viewer fakes fades with a fullscreen
  quad + EDID string matching). **[committed]**, except the staged
  in-place skinned-vertex buffer update (perf fix) **[STAGED-only]**.

### fo3_script — partial (the widest gap vs. the original's design)
Three execution paths exist:
1. **SCTX source-text path (main path)** — parser/ (lexer/AST/parser for
   the GECK script language), ast_vm.rs evaluates statements; `functions/`
   dispatch chain (11 category modules) with **338 distinct command-name
   match arms** (387 arms total). BUT depth varies widely: many arms are
   state-flag stubs (e.g. weather functions return constants:
   state.rs:276 `GetCurrentWeatherPercent => 1.0`), and the VM's world
   model is the viewer's own HashMaps, not a simulation of the original's
   object model. **[committed]**
2. **SCDA compiled-bytecode path** — vm.rs `execute_bytecode` (line 912):
   **exactly 5 opcodes** implemented (SetStage, AddItem, Unlock, Enable,
   Disable); the first unknown opcode **breaks the loop and returns Ok**
   (silent truncation). The original engine executes SCDA, not SCTX —
   so on real data this path is what matters, and it is ~1% of the
   original's opcode space (opcodes.rs defines 11 OP_* + 24 FN_*
   constants). The repo's own milestones doc (M1) says the same.
   **[committed]**
3. **CTDA conditions** — conditions.rs implements **≈11 function IDs**
   (GetStage, GetDistance, GetInSameCell, GetIsSex, GetScriptVariable,
   GetIsID, Say/StartConversation-related, …) and the default arm
   **returns true for every unimplemented function** (conditions.rs,
   `_ => return true` — "暫定" comment admits it). FO3 uses ~150 condition
   functions in data. **[committed]**, plus **[STAGED-only]**:
   GetIsVoiceType (427) with NPC VTCK plumbing, corrected function IDs
   (GetScriptVariable 53 — committed code had it at 0x01AB, colliding
   with GetIsVoiceType), quest-variable resolution inside
   GetScriptVariable, dot-qualified variable persistence keys in ast_vm,
   `refr_base_map` on ScriptVm.
- QuestManager (quest.rs): stages, objectives, stage history — real.
- Event system (event.rs): GameMode/OnActivate/OnAdd/OnEquip block
  dispatch — real but tied to viewer events only.
- Leftovers: `crates/fo3_script/patch.rs … patch7.rs, patch_exec.rs,
  patch_struct.rs` sit at the crate root (not compiled; hygiene debt the
  repo's own AGENTS.md forbids), plus `src/eval_condition_patch.rs`.

### fo3_viewer — partial (a viewer with game vertical slices, not the game)
- Modes (main.rs): `newgame`, `cell <edid>`, `world <edid> [grid]`,
  `actor`, `anim`, mesh path. No title/main menu, no save slots.
- Implemented systems: cell/worldspace loading (loader/), exterior grid
  streaming skeleton (streamer.rs — milestones M2 documents its defects:
  per-grid cell ownership, unload completeness, per-load cache resets),
  door teleport transitions (action/door.rs via XTEL), player controller
  + 1st/3rd-person camera with wall collision, locomotion state machine,
  NPC assembly from ACHR+NPC_ (skeleton/head/eyes/mouth/hair/equipment
  via LVLI+OTFT), idle/package-driven NPC animation + NavMesh walking
  (ai.rs), interaction (E key: doors, containers, item pickup, NPC talk,
  terminals), dialogue UI with topic choice + voice/subtitle sync
  (ui/dialog, audio.rs SoundEngine), terminal UI (ui/terminal.rs),
  chargen menu (name/sex — chargen_menu.rs), HUD crosshair + overlays,
  Bink playback **by shelling out to an external `ffmpeg` process**
  (bink_player.rs:149,254 — the original decodes Bink in-process),
  ImageSpace fades faked by EDID substring match (milestones M0).
- Audio: rodio 0.20 with **vorbis + wav features only** (workspace
  Cargo.toml:28) — no MP3 decoder in the build. SoundEngine plays SOUN
  effects and INFO voice via rodio::Decoder. (What that means for the
  game's voice/music files depends on their actual formats — Part A BSA
  census.) **[committed]**, plus **[STAGED-only]**: PlaySound sink
  retention (fixes SFX being dropped instantly), background preload +
  loading window, NewGame target cell Vault101Infirmary→Vault101d,
  removal of a duplicated per-frame actor update, controller dt-clamp
  fix (game time no longer capped at 1/60 s per frame).
- **Absent entirely** (grep-verified): save/load (no code path at all),
  Pip-Boy (only a colour constant + a VM bool), lockpicking, hacking
  minigame (terminal UI exists; the hacking word game does not),
  barter, combat (no firing/projectile/damage code in the viewer),
  V.A.T.S., perks/SPECIAL chargen depth, game settings/INI (no
  fallout.ini reading anywhere — one comment references it), difficulty,
  hardcore anything, achievements/Steam, GFWL remnants (correctly
  irrelevant), gamepad input, subtitles settings, autosave/checkpoint
  logic.
- Known hardcode debt (repo's own docs/plan.md): EvaluatePackage /
  AddScriptPackage animation resolution was hardcoded to specific NPCs
  (Dad/Mom/DrLi) and the `idleanims/` folder; action/package.rs has
  since generalised part of this, milestones M3 still lists package
  evaluation semantics as future work. AGENTS.md Rule 3 forbids such
  hardcodes; the staged milestones doc reiterates the ban.

### fo3_gamebryo_core / fo3_testbed
- Core: NiTransform (with the Bethesda euler composition), NiBound,
  Color3/4 — types only. The Gamebryo object model (NiObject RTTI,
  refcounting, streaming) is not reproduced as a runtime; each crate
  models what it needs. Testbed: 95-line standalone mesh viewer.

## B.2 Test inventory

99 `#[test]` attributes in the working tree (97 committed + 2 staged in
fo3_viewer/controller.rs), zero `#[ignore]`:

| Crate | #[test] | What they actually cover |
|---|---|---|
| fo3_bsa | 1 | hash function |
| fo3_esm | 19 | synthetic record parsing (reader_tests, glob/npc/quest/scpt unit tests) + `tests/real_esm_test.rs`: opens the REAL Fallout3.esm, finds Vault101a, checks REFRs/doors/actors — **self-skips (returns pass) when the ESM path is absent** |
| fo3_gamebryo_core | 4 | transform math |
| fo3_navigation | 1 | A* on a synthetic graph |
| fo3_nif | 3 | header parse, bhk, shader blocks (synthetic bytes) |
| fo3_physics | 3 | shape conversion + raycast on synthetic bodies |
| fo3_render | 24 | animation interp, collision, facegen, gpu skin, mesh, pipeline, sequence, UI XML parser/atlas/runtime — all synthetic fixtures |
| fo3_script | 21 | VM statement execution (synthetic scripts), conditions, events, quest, parser, per-category function smoke tests |
| fo3_vfs | 8 | manager normalisation + `tests/dump_dialog_menu.rs` (a dump utility with asserts) |
| fo3_viewer | 15 | camera, controller (2 staged), input, interact, inventory, locomotion, dialog state, terminal, `tests/no_engine_hardcoded_game_data_test.rs` (greps engine source for forbidden game-specific strings) |
| fo3_testbed | 0 | — |
| (root) tests/e2e_game_test.py | — | Windows SendInput harness driving the real viewer process; `tests/e2e_run.log` is a committed run artifact |

**No test** covers: BSA reading of a real archive end-to-end (the 1 bsa
test is the hash), NIF parsing of real game files, DLC data, SCDA bytecode
beyond the 5 opcodes, save/load (feature absent), combat (absent),
streaming unload correctness, performance budgets. The real-ESM test
covers exactly one interior cell of one file.

## B.3 Docs vs. code (claims that exceed the code)

1. **Test count**: README badge claims "Tests 67/67 Passing"; README
   build section claims "44/44 件合格"; the tree actually contains 99
   `#[test]` attributes (97 committed). Three mutually inconsistent
   numbers; none is verifiable from the repo alone (no CI config in the
   tree — no .github directory was present in the copy).
2. **README feature claims vs. code**:
   - "CELL/REFR/LAND/STAT/DOOR/LIGHT/NPC_/ARMO/HAIR/LVLI レコードの完全
     デシリアライズ" — those types are indeed typed, but "完全" overstates
     subrecord coverage (e.g. NPC VTCK was missing until the staged
     changeset; unrecognised subrecords are skipped by design in every
     record parser).
   - "NIF … バイナリブロック完全解析" for the listed types — the listed
     types are parsed, but the doc's framing hides the Unknown-raw
     fallback for everything else (47 of ~200 types).
   - Roadmap table marks Phases 1–9 "完了" and Phase 10 "進行中", while
     the changelog section above it describes Phase 10 features as
     delivered; the staged milestones doc (newest source) contradicts
     both by listing save/load, combat, Pip-Boy, lockpick, barter,
     ESP/DLC load order as **未実装** and SCDA/CTDA as partial.
3. **knowledge/ gap docs are stale in the opposite direction**:
   `missing_engine_features.md` claims no pathfinding and no physics
   ("メッシュの描画のみで、重力や当たり判定がない") — both exist now;
   `missing_features_for_game_clear.md` claims no dialogue-choice UI —
   it exists. These docs predate the phases that addressed them and
   were never updated. The reliable self-assessment is the **staged**
   `docs/development_milestones.md` — which is itself not committed.
4. **ARCHITECTURE.md** workspace table omits nothing, but README's
   workspace diagram omits fo3_navigation and fo3_testbed.
5. **AGENTS.md 400-line rule**: 25+ .rs files exceed 400 lines (worst:
   fo3_nif/blocks/bhk.rs 1,211; fo3_render/animation.rs 1,089;
   fo3_script/vm.rs 1,069; fo3_esm/reader.rs 1,011) — the staged
   milestones doc's M0-B makes fixing this a precondition for new work.

## B.4 Staged-only capabilities (uncommitted changeset, +772/−113)

Everything below exists **only** in the staged diff; committed code lacks it:
1. NPC VTCK (voice type) subrecord parse (fo3_esm npc.rs/types.rs).
2. CTDA GetIsVoiceType (427) + speaker voice-type plumbing through
   viewer interact/ai/audio condition contexts; corrected IDs for
   GetDistance/GetScriptVariable (the latter was wrong at 0x01AB).
3. GetScriptVariable quest-variable resolution + pending-update lookup.
4. AST VM dot-qualified variable persistence under hex FormID keys.
5. ScriptVm::refr_base_map + viewer population of it.
6. In-place skinned-vertex GPU buffer updates (render perf; removes
   per-frame buffer reallocation).
7. Viewer background preload (VFS+ESM on a worker thread) + loading
   window; NewGame start cell corrected to Vault101d.
8. SoundEngine: non-dialogue SFX sink retention (PlaySound actually
   audible), dialogue INFO matching cleanup.
9. Controller: dt no longer clamped to 1/60 s (game timers ran ~6× slow
   at 10 FPS before this) + 2 unit tests.
10. Removal of duplicated per-frame scene.update_actors call.
11. docs/development_milestones.md — the M0–M6 plan (the repo's only
    current, honest roadmap).
