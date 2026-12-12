# P12-3 — Phase 12-C: FaceGen depth + lip→face-morph wiring

Lane: `port/p12-facegen` in `A:\Project\openfo3-p12-facegen` (local clone of port/main @ 710d30f). Local commits only, NO push. Started 2026-12-04 ~13:45 JST.

## Scope (from PHASE12-PLAN §12-C)
(1) .tri parse + use (49 files, currently unparsed);
(2) morph-synthesis differentials: sampled NPC_ heads — port face vs original
face from the same EGM/EGT/.tri + RACE inputs; fix divergences;
(3) wire .lip frames → face morphs in the viewer (11a's
SoundEngine::current_lip_frame() → morph weights, timed to audio);
(4) chargen slider → face differentials on sampled slider settings.
R5 risk: morph synthesis is a proprietary algorithm family; if differentials
diverge structurally, this grows and reports back before growing silently.

## Dependencies
- P12-2 (animation) owns NiGeomMorpherController/NiMorphData layouts (42+42
  blocks) — face MORPH TARGET evaluation in the NIF path. This lane starts
  with the FaceGen DATA side (NPC_/RACE FGGS/FGGA/FGTS → head geometry via
  EGM/.tri), which is independent. P12-2 morph-layout results consumed when
  they land (P12-2-STATUS.md — at lane start: clone setup only).
- 11a lip parser (fo3_render::lip, LipSync/LipFrame, sample(t) @30fps,
  16 phoneme + 17 generic f32 per frame) — in port/main since round 5.

## Canon
Original binary + real data; f3_decomp read-only cross-check.
NO self-interpretation — semantics proven from binary/data or recorded as
undecided.

## LIGHT-MODE RESUME (2026-12-04 ~14:40 JST, owner conditions while gaming)
Coding + differential investigation OK; NO cargo build/check/test/run, NO
Ghidra, nothing on the PC screen. Steps needing a build stop and record the
exact command owed. No commits of unverified code.

### Clone inventory (verified 2026-12-04 ~14:42 JST, git reads only)
- `A:\Project\openfo3-p12-facegen`, branch `port/p12-facegen`, HEAD = 710d30f
  (== port/main R5 tip). NO lane commits yet.
- Modified (unstaged): `crates/fo3_render/src/lib.rs`,
  `crates/fo3_viewer/src/main.rs` (tri + facegen_tests registration).
- Untracked: `crates/fo3_render/src/tri.rs`,
  `crates/fo3_viewer/src/facegen_tests.rs`,
  `crates/fo3_vfs/tests/probe_{extract_egm,head_dir,tri_census}.rs`.
- Clone tri.rs is byte-identical to scratch tri.rs (diff verified VM-side).
- This matches the stand-down record exactly; nothing lost in the outage.

### Static API verification for DRAFT-PATCHES (done VM-side, this session)
- tri: `TriModel::vertex_total`, `FaceMorphWeights::from_lip_frame(&LipFrame)`,
  `evaluate_tri_positions(model, base, weights)`, `parse_tri_model` — all
  present; lib.rs re-exports them at crate root (plus `pub mod tri`).
- facegen: `apply_geometry_morph(&mut [[f32;3]], &GeometryMorph, sym, asym)` ✓.
- audio: `SoundEngine::current_lip_frame(FormId) -> Option<LipFrame>`,
  FormId = `fo3_esm::FormId` ✓ (draft §7 type-correct).
- gpu_skin: create loop indexes `common.vertices/normals[orig_idx]`, buffer
  usage is plain `VERTEX` (draft §1a anchor exact); `GpuMesh{vertex_buffer,..}`.
- mesh: `GpuMesh::create` uses VERTEX|COPY_DST → `update_skinned_vertices`
  is legal on from_tri_shape_with_vc/skinned meshes ✓.
- actor.rs: `AnimatedRigidMesh` currently has ONLY mesh_index/bone_name/
  local_transform (draft §2 additions required); `RenderActorInstance::update`
  builds `part_refs` + `skel_bone_name_world_map` in scope at the rigid loop
  end (draft §4 hook point valid); add_actor params end
  `head_geometry_morph, head_fg_sym, head_fg_asym, cell_id` (draft §4/§6
  insertion point valid); add_animated_static literal needs the 3 new fields.
- traversal: EGM morph applied ONLY in the NiTriShape skin-instance branch
  (eval_data), shape name contains "head" — the rigid/strips paths use raw
  data. → CORRECTION to draft §4: build_binding must apply the build-time
  morph for SKIN entries only, not rigids. GPU partition loop at
  `for partition in &sp.partitions` (draft §3 enumerate point exact);
  3 rigid push sites (NiTriShape-skin-branch / NiTriShape-plain / NiTriStrips),
  all with `collector.part_index` + `shape|strips.geom.data` in scope ✓.
- types/race: `RaceRecord.head_parts: RaceParts{male,female: Vec<RacePartEntry
  {index, model: Option<String>, ..}>}` ✓ draft §5 type-correct;
  `EsmMasterContext.race_map: HashMap<FormId, RaceRecord>` ✓.
- loader: parts loop pushes only successfully loaded NIFs (index alignment
  between `parts` and any parallel vec must use the same conditional —
  draft §6 does); `nif_cache.get_or_load(path, vfs)`, `vfs.read/exists` ✓;
  add_actor call ends `.., fg_asym_ref, Some(npc.cell_id)` ✓.

### LIGHT-MODE WRITING DONE (2026-12-04 ~15:05 JST) — uploaded to clone, UNVERIFIED, no commits
All DRAFT-PATCHES §1–§8 implemented in the clone working tree (10 files:
fo3_render gpu_skin/lib/scene{actor,traversal,mod}, fo3_viewer
types/loader-actor/app-update/player-actor + facegen_tests §8 amendment).
Full git diff reviewed line by line VM-side; brace/paren balance verified
(code-stripped counts 0/0). Nothing compiled yet — see COMMANDS OWED.

What landed, beyond the draft:
- scene/mod.rs integration the draft missed: `retain_remap_face` in
  unload_cell + mesh_index offset in RenderScene::append (bindings would
  otherwise dangle/shift on streaming unload/merge — same machinery the
  PLAYERCAM remap fix uses); test helper `skin()` gained the new field.
- Draft §4 CORRECTION applied: build-time EGM morph is re-applied to
  binding base positions for SKIN entries only (traversal morphs only in
  the NiTriShape skin branch; rigid/strips paths use raw data).
- Draft §4 code fix: the draft's `let-else { return None }` inside the
  build_binding closure would return from add_actor itself — rewritten
  with `?`/`and_then`/`then_some` only.
- collect_anim_rigid_meshes_for_part (dead code, no callers) gained a
  leading `part_index` param so it still compiles with the new fields.
- Player add_actor sites (player/actor.rs ×2) pass `&[]`: the player has
  no .lip supply path in SoundEngine, so no bindings are created there.
- Legacy fallback head set is evidence-based (extracted file census):
  female variants exist ONLY for head/eyes; teeth/tongue/mouth use the
  common human names; mouthhuman added (was missing entirely).

UNDECIDED / open (recorded, not interpreted):
- Whether the original recomputes normals after FaceGen morph
  application: UNDECIDED. Port keeps bind normals (noted in code doc).
- RACE MODL prefix/shape: race_head_part_models normalizes both forms;
  the census dump (owed test run) is the arbiter.
- NPC_ HDPT head-part override list + NPC eyes field: NOT consumed by
  the loader yet (production uses RACE NAM0 + gender only). Whether the
  original's per-NPC override changes the loaded part set in-play is
  unproven — follow-up item, not silently dropped.
- SI.CTL / chargen (§9): not started; chargen.rs not yet read.
- Direct vs globalized race resolution coverage: measured by the §8
  census amendment when the owed test runs (production loader uses the
  direct lookup, same style as hair_map).

### COMMANDS OWED (run on resume, in order; all in the clone)
1. `cargo test -p fo3_render --lib` (tri 3/3 must stay green + gpu_skin
   tests + scene streaming_index tests with the new field).
2. `cargo check -p fo3_render -p fo3_viewer` — fix compile fallout
   (expected risk spots: closure borrow in loader entry/or_insert_with,
   collect_anim_rigid_meshes_for_part match on &NifBlock).
3. The 4 facegen_tests, detached with log (the run killed at stand-down):
   `cargo test -p fo3_viewer --bin fo3_viewer facegen_tests::` —
   read the RACE dump + census counts (direct vs globalized, MODL forms,
   SI.CTL head bytes) and record results here.
4. Full workspace `cargo test`.
5. Only after green: local commits on port/p12-facegen (no push).
   Suggested split: (a) tri module + tests [already in tree], (b) render
   wiring (gpu_skin/traversal/actor/mod), (c) viewer wiring
   (types/loader/update/player), (d) census amendment.

## STAND-DOWN (manager order 2026-12-04 14:28 JST)
Owner's PC crashing under multi-lane build load → NO new PC-side
cargo/build/test/Ghidra processes until the manager lifts this.
Verified at stand-down: no cargo.exe/rustc.exe running on the PC from
this lane (the facegen_tests build died with its killed SSH session).
VM-side prep may continue; lane is idle-waiting for the resume signal.

### Exact stop point
- DONE + on disk in the clone: fo3_render::tri (parser/evaluator/tables),
  lib.rs registration, facegen_tests.rs + main.rs `#[cfg(test)] mod`
  registration. fo3_render tri unit tests PASS (3/3, ran pre-stand-down).
- STOPPED MID-STEP: first run of the real-data tests
  (`cargo test -p fo3_viewer --bin fo3_viewer facegen_tests::...`) — the
  build was killed ~18 min in by the exec-session SIGTERM; no test
  results yet. On resume: re-run the 4 facegen_tests detached
  (Start-Process + log file), read results.
- NOT STARTED: loader/types fix (race-driven head parts + per-part
  egm/egt/tri), AnimatedRigidMesh part/geo fields, face bindings +
  lip wiring (scene + viewer hook), SI.CTL/chargen differential
  decision, full workspace cargo test, commits. All designs are worked
  out in this file's research section; code drafting continues VM-side
  during the stand-down where possible.
- (stand-down, VM-side drafting DONE) Complete splice-ready patch set
  written to ~/workspace/openfallout3/p12-3-scratch/DRAFT-PATCHES.md
  (§1 gpu_skin partition update + COPY_DST, §2 anim entry source
  fields, §3 traversal partition index, §4 FaceMorphBinding +
  apply_face_morphs + update hook, §5 types race head resolution,
  §6 loader fix, §7 app/update.rs lip hook, §8 census amendment,
  §9 SI.CTL plan). Key late finding: GPU partition meshes hold vertex
  SUBSETS (vertex_map) and their buffers lack COPY_DST — the naive
  update_skinned_vertices route would corrupt/panic; §1+§3+§4 handle
  it via partition-indexed rewrite. Lane now idle-waiting.

## HEAVY-MODE VERIFICATION FINISHER (2026-12-04 ~18:52 JST)
Build slot: this lane + MGEF arbitration lane (cap 2). CARGO_BUILD_JOBS=6,
windowless, sequential steps: (1) cargo test -p fo3_render --lib,
(2) cargo check -p fo3_viewer (+workspace per owed list), (3) 4 facegen_tests,
(4) cargo test --workspace, (5) 4 themed local commits. NO push.
- Clone state re-verified at start: branch port/p12-facegen @ 710d30f,
  10 modified + tri.rs/facegen_tests.rs/3 fo3_vfs probes untracked — matches
  the light-mode record exactly; nothing lost.
- Step 1 DONE: `cargo test -p fo3_render --lib` = **44 passed / 0 failed**
  (tri 3/3, gpu_skin 3/3, scene streaming_index 3/3, facegen, lip all green).
  Only pre-existing warnings (deprecated i16, unused `device` params in
  scene/actor.rs, dead PostChain fields). No compile fallout.
  Log: A:\Project\openfo3-re\staging\p123-step1.log.
- Step 2 DONE: `cargo check -p fo3_render -p fo3_viewer` = **exit 0, zero
  compile fallout** (warnings only, all pre-existing). The statically
  reviewed wiring type-checked as written.
  Log: A:\Project\openfo3-re\staging\p123-step2.log.
- Step 3 DONE (2 passed / 2 FAILED; suite wall time 2,061.82 s — the NPC
  census alone burned ~2,000 s CPU in the debug build; log:
  A:\Project\openfo3-re\staging\p123-step3.log):
  - tri_census_and_egm_crosscheck — **ok**: 49 tri files parsed, EGM
    cross-checks passed 49/49.
  - si_ctl_present — **ok**: SI.CTL present, 338,421 bytes, FRCTL001
    magic, chargen slider names in the head dump ("Brow Ridge - hig…").
  - nif_tri_vertex_correspondence — **FAILED** (facegen_tests.rs:142):
    exact-equality assert on core vertex 0 of
    meshes\characters\hair\beardchincurtain.nif:
    left [2.7233768, 6.880038, 2.5049953] vs right [2.723377, 6.880038,
    2.504995] — a 1-ulp f32 difference between the TRI-side and NIF-side
    values. NOT fixed (freeze; and which side's rounding the original
    matches is a body-audit question under the 19:03 rules, not a
    tolerance tweak to sneak in here).
  - race_head_parts_dump_and_npc_census — **FAILED** (assertion
    synthesized_ok == with_face). Census numbers: total NPCs 2,719;
    race_direct 2,511; race_globalized_only 0; with_face_coefficients
    2,511; synthesized_ok 0. Failure breakdown: "race unresolved" 208;
    "no head shape with EGM vertex count" 2,511 — i.e. the census's
    matching rule (a NIF shape whose vertex count == EGM vertex_count)
    matched ZERO of 2,511 face NPCs, so no synthesis was ever reached.
    Whether production's traversal path (EGM applied in the NiTriShape
    skin branch, shape name contains "head") hits the same mismatch is
    NOT proven by this test — recorded as an open body-audit item, not
    interpreted either way.
  - RACE MODL form (the §8 arbiter question): every dumped MODL string
    is "Characters\\Head\\<Name>.NIF" — relative, no "Meshes\\" prefix,
    uppercase .NIF. idx=1 (hair slot) has model=None for every
    race/gender; idx=0 carries modd=Some(2); female eye models are the
    *Female variants, child/old/ghoul head models as named in the dump
    (full dump in the step-3 log). Census file reads succeeded (the
    failures are at shape matching, not file-missing), so the
    "meshes\\" prepend normalization works on the census path.
- **STOPPED HERE under the OWNER FREEZE ORDER (2026-12-04 19:00 JST) +
  the 19:03 100% rules**: Step 4 (cargo test --workspace) NOT RUN;
  Step 5 (themed commits) NOT DONE — zero commits on port/p12-facegen,
  HEAD still 710d30f. Working tree exactly as at finisher start:
  10 modified (fo3_render gpu_skin/lib/scene{actor,mod,traversal},
  fo3_viewer app/update, loader/actor, main, player/actor, types) +
  untracked tri.rs, facegen_tests.rs, fo3_vfs/tests/probe_{extract_egm,
  head_dir,tri_census}.rs. No lane processes left running on the PC.
  The facegen code now awaits the full body-matching inventory like
  everything else; the two step-3 failures above are inventory input,
  not fixes-in-waiting for this lane.

## Progress log
- (finisher) PC link restored after ~15 min outage. fo3_render::tri module
  landed (parser mirroring FUN_00be34c0 + evaluate_tri_positions +
  FaceMorphWeights + exe-pinned channel tables); unit tests 3/3 PASS.
  Real-data test module written (crates/fo3_viewer/src/facegen_tests.rs):
  49-tri census + EGM cross-check, NIF↔TRI vertex correspondence
  (core 1:1 + extra==core-position invariant), RACE head-parts dump + full
  NPC census, SI.CTL recon. First run compiling now.
- (finisher) PC LINK OUTAGE from ~14:05 JST: ssh-pc.sh fails with
  "proxy closed connection" on every attempt (VM-side Tailscale enrolled;
  PC end unreachable — reboot/sleep/adapter unknown). tri.rs (parser +
  evaluation + unit tests) is written and staged locally at
  ~/workspace/openfallout3/p12-3-scratch/tri.rs, ready to upload the moment
  the link returns. Loader/wiring design is fully worked out from source
  copies (see defect notes above; get_actor_part_paths hardcodes are worse
  than first recorded: eyes `eyelright/eyelleft.nif`, teeth
  `teethlower/teethupper.nif`, tongue `tongue.nif` ALL nonexistent → those
  parts never load at all; mouth part missing entirely; head ignores
  gender/age variants). Fix = resolve head parts from RACE head_parts.
- (start) Read PHASE12-PLAN §12-C, PHASE9-STATUS (RACE FGGS/FGGA/FGTS parsed
  record-side; NPC_ face chains in npc.rs), PHASE11A-STATUS (.lip pinned;
  seam 6 = face-morph application is this lane), P12-2-STATUS (just started).
- Clone command ran: output showed clone completed, tip 710d30f, branch
  port/p12-facegen created, origin re-pointed, identity set (the trailing
  error was only cmd lacking Unix `head`). HOWEVER the exec result carrying
  that git output FAILED a runtime execution-risk check; the notice prohibits
  running/building/testing/git inside the clone and forbids self-exceptions.
  Lane HALTED before any substantive work. To unblock: owner's explicit
  go-ahead naming A:\Project\openfo3-p12-facegen (same one-line pattern that
  unblocked the threading/audit/flicker2 lanes), then re-dispatch.
- (finisher, owner go-ahead 13:39 「そのまま進めて」 covering all
  openfo3-p12-* clones) Work resumed. Clone verified clean @ 710d30f.

## Research results (finisher, all from canon: binary + real data + f3_decomp)

### .tri format — PINNED from the original's own loader
- f3_decomp `f3blk_00be0000_o2.cpp` contains the original FaceGen TriLoader
  (FUN_00be34c0, verified match): FRTRI003 layout = magic(8) + header
  {vertices, triangles, quads, labels, surfaceLabels, textures, flags,
  morphs, modifiers, extraVertices} u32×10 + reserved[16]; then vertices
  (vertices+extraVertices)×Vec3 f32; triangles×Triple u32; quads×Quad u32;
  labels (u32 index + u32 len + name); surfaceLabels (index + Vec3 + name);
  if flags&1: textures (textures==0 → per-vertex Vec2, else textures×Vec2 +
  textureTriangles + textureQuads); morphs (name + f32 scale + vertices×3×i16);
  modifiers (name + u32 count + count×u32 core indices; Σ counts must equal
  extraVertices).
- Census: tri=49, egm=250, egt=36 in the shipped BSAs. Python implementation
  of the loader consumes **49/49 files exactly**. Cross-check: EGM
  vertex_count == TRI vertices + extraVertices for all 49 pairs.
- TRI morphs are the ANIMATION morphs: head parts carry 38 named morphs =
  16 phonemes + expressions (Anger/Disgust/Fear/Happy/Sad/Surprise, brows)
  + moods. Modifiers (BlinkLeft 20 verts, LookUp 83, eye Look* 49 each…)
  hold ALTERNATE positions of indexed core verts (verified geometrically:
  blink displacement ≈0.5 = lid closure; eye look groups = rotated copies).
  Evaluation: out[core] = base + Σ w·delta; out[extra of modifier m with
  core c] = out[core c] + w_m·(stored_extra − base[c]).

### .lip channel → morph mapping — PINNED from the exe's own tables
Fallout3.exe (canon copy) .data name tables, cross-confirmed by f3_decomp
GetPhonemeName/GetModifierName/GetExpressionName/GetCustomName:
- Phoneme @0xF65AA0 [16]: Aah, BigAah, BMP, ChJSh, DST, **Eee**, Eh, FV, I,
  K, N, Oh, OohQ, R, Th, W — .lip phoneme[i] is this name. (TRI morph is
  spelled 'Ee'; exe table says 'Eee' — alias recorded.)
- Modifier @0xF65A58 [17]: BlinkLeft, BlinkRight, BrowDownLeft,
  BrowDownRight, BrowInLeft, BrowInRight, BrowUpLeft, BrowUpRight,
  LookDown, LookLeft, LookRight, LookUp, SquintLeft, SquintRight,
  HeadPitch, HeadRoll, HeadYaw — .lip generic[0..17] is THIS table
  (17 == generic channel count; generic[14..16] = HeadPitch/Roll/Yaw,
  matching the .lip loader's 3 runtime scale constants @0x0106eac8/ead4/eae0
  from 11a). Brow* exist as TRI morphs (deltas); Blink/Look/Squint/Head*
  are TRI modifiers / head-bone rotations.
- Expression @0xF65A1C [13]: Anger, Fear, Happy, Sad, Surprise +
  MoodNeutral/Afraid/Annoyed/Cocky/Drugged/Pleasant/Angry/Sad (emotion
  system, not .lip). Custom @0xF65A9C: VampireMorph (+CombatAnger @0xF65A50).
- Exe string pool also proves filename derivation: '%s.egm', '%s%s.egm',
  '%s.nif', '%s.tri', '%s%s.tri', '%s.egt' @0xDFBE4C.. — the original builds
  FaceGen filenames from the head model base name.

### Production defects found (current port)
- loader/actor.rs loads `headmale.egm` / `headmale.egt` — **neither exists
  in the data**. Male EGM falls back to headfemale.egm (vc 2289 vs male
  mesh), male EGT synthesis silently never happens.
- types.rs get_actor_part_paths hardcodes headhuman/headghoul NIF for all
  NPCs and `eyelright.nif`/`eyelleft.nif` eyes — **those eye NIFs do not
  exist** (real: eyerighthuman.nif / eyelefthuman.nif), so eyes never load.
  RACE head_parts (NAM0 section, per-gender INDX+MODL lists) carry the real
  models; NPC_ also has HDPT override list + eyes field.
