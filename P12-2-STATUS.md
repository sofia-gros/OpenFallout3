# P12-2 — Phase 12-B: Animation / NIF interpretation tail

Lane: `port/p12-animation` in `A:\Project\openfo3-p12-anim` (local clone of port/main @ 710d30f). Local commits only, NO push. Started 2026-12-04 ~13:40 JST.

## Scope (from PHASE12-PLAN §12-B)
Type + EVALUATE the interpolator family in the animation path:
NiTransformInterpolator (107,250), NiBSplineCompTransformInterpolator (73,930),
NiTransformData (61,559), NiFloat/Bool/Point3 interpolators, NiBlend* general
evaluation, NiBoolTimelineInterpolator, NiBSpline* family, NiVisController (2,849),
bhkBlendController (753), NiGeomMorpherController/NiMorphData (42+42 → 12-C input),
NiPathInterpolator (42), BSTreadTransfInterpolator (5), BSSegmentedTriShape skinning
(1,374, currently bind pose), 5 legacy KF files @ v20.0.0.4, NiAmbientLight folding (14).

Canon: original binary + real data; f3_decomp source as read-only cross-check.
NO self-interpretation — layouts proven by exact size equations over the corpus (10c pattern).

## Survey results (2026-12-04, code-verified on the round-5 tree)
Already working (do NOT redo): KF sequence engine (AnimationClip/Player,
SequenceManager blending), NiTransformInterpolator + NiBSplineCompTransform
sampling, CPU+GPU skinning for NiTriShape, blend-interpolator parsers (10c,
particle use), NiFloat/Bool/Point3/Color interpolator parsers.
GAPS (this lane):
- No parser: NiVisController 2,849 · NiBoolTimelineInterpolator 1,146 ·
  bhkBlendController 753 · NiBSplineTransformInterpolator 107 (KF) ·
  NiBSplineCompPoint3 78 (KF) · NiBSplineCompFloat 61 (KF) · NiMorphData 42 ·
  NiGeomMorpherController 42 · NiPathInterpolator 42 · BSTreadTransf 5 (KF).
  Layouts pinned from nif.xml (local copy p10c-src/nif.xml).
- Evaluation ignores: NiTransformData XYZ-rotation keys; key types
  Quadratic(Bezier)/TBC/Const (samplers are linear/slerp only);
  float-control-point BSpline channels; blend interpolators in sequences;
  bool/path/tread/morph sampling entirely.
- BSSegmentedTriShape: traversal ignores geom.skin_instance → bind pose,
  never registered in the actor anim collector.
- NiAmbientLight: collected into scene.nif_ambient, never consumed.
- Legacy KF/NIF v20.0.0.4: header rejects outright (5 KF + 1 NIF in corpus).

## Progress log
- (start) Read PHASE12-PLAN §12-B + PHASE10C-STATUS named seams.
- Clone A:\Project\openfo3-p12-anim @ 710d30f, branch port/p12-animation, clean.
- Harness copy: A:\Project\openfo3-re\tools\diff-harness-p12anim (paths re-pointed).
- Survey done (above).
- **Parsers DONE + corpus-proven (commit a1fdc17)**: all 10 new types parse
  EXACT over the full corpus (20,744 files / 767,114 blocks, harness nif mode):
  NiVisController 2849/2849, NiBoolTimelineInterpolator 1146/1146,
  bhkBlendController 753/753, NiBSplineTransformInterpolator 107/107,
  NiBSplineCompPoint3 78/78, NiBSplineCompFloat 61/61, NiMorphData 42/42,
  NiGeomMorpherController 42/42, NiPathInterpolator 42/42,
  BSTreadTransfInterpolator 5/5. Typed-exact total 54,635, not-exact 0.
  Log: A:\Project\openfo3-re\staging\p12anim-nif.log.
- Next: evaluation in fo3_render::animation, arbitrated against f3_decomp
  Gamebryo 2.2 sources (nianimation/*.cpp, byte-exact).

## animprobe results (Fallout - Meshes.bsa, 13,723 files, 2026-12-04 ~14:15 JST)

- Rotation types: Linear 32,611 / **XyzRotation 10,685** / Tbc 113 / Const 74.
  XYZ groups are Quadratic ~10,424/axis — XYZ+Quadratic is the dominant
  creature-animation encoding; both now implemented.
- Key groups: trans Quadratic 84, scale Quadratic 4,961 / Tbc 54,
  posdata Quadratic 549, floatdata Quadratic 1,685 / Tbc 52, booldata
  Const 1,204. All covered by the new samplers.
- Sequence interpolators: NiTransform 70,324 / BSplineCompTransform 53,335 /
  NiBool 1,275 / NiBoolTimeline 476 / NiFloat 2,499 / NiPoint3 428 /
  BSplineCompFloat 47 / BSplineCompPoint3 75 / NiPath 3 / BSTread 5.
- VisController interpolators: NiBlendBool 160 / NiBool 90 / none 4.
- **BSSegmentedTriShape in Meshes: 677 total, skin_instance >= 0: 0.**
  Layout is corpus-proven, so FO3 segmented shapes in this BSA carry no
  NiSkinInstance — the "bind pose" seam needs re-examination (rigid node
  transform may be the whole story here). DLC BSAs still to probe.
- Morph files (9 in Meshes): birthday cake FX, pentagon crane/flag, dartgun,
  tripwire, harold heart, explosion splash, _male skeleton.
- Path files (10): 6 VATS cameras + dust/fan/artillery FX.
- Legacy 20.0.0.4 files (6, all of them): triggers\collisionboxstatic.nif +
  5 _male idle KF (talk_handsatside_moving{,2}, talk_handsatside_still2,
  pistolvariant01, eatidle).
- ~130 "[WARN] NiControllerSequence parse failed: UnexpectedEof" lines during
  the Meshes pass — under investigation (which files?).
- The earlier full-corpus probe run produced no output and its process is
  gone; per-BSA runs work (Meshes 8.8 s). Remaining BSAs probed individually.

## Evaluation code + differential harness (2026-12-04 ~14:40 JST, VM-side while PC link is down)

- PC SSH link DOWN since ~14:20 (proxy closes connections; owner-side
  network issue suspected — happened before on 2026-11-22). Work continues
  VM-side; sync + build pending link recovery.
- animation.rs: generic interpolator evaluation appended (float/bool/point3
  incl. blend + compact BSpline channels, path position + Follow/Bank,
  tread, morph weights + apply, visibility walk, controller local time).
  Clip dispatch extended: NiBSplineTransformInterpolator (float points),
  NiPathInterpolator, BSTreadTransfInterpolator (multi-target in apply_pose).
- BSpline control-point layout ARBITRATED from f3_decomp
  NiBSplineData::CalculateSplineValue: interleaved point-major
  (handle + iCount*dimension start, dimension*(degree+1) contiguous) —
  the port's existing compact layout is CORRECT.
- BSSegmentedTriShape: traversal now routes through the NiTriShape path
  (synthetic block) so skin_instance >= 0 shapes skin and register with the
  actor anim collector; unskinned ones take the same rigid path as
  NiTriShape. (Gamebryo: BSSegmentedTriShape is a NiTriShape subclass;
  segments are dismember-material data only.)
- NiAmbientLight: LightingUniform::fold_nif_ambient added and wired at
  both viewer lighting build sites (init + per-frame update).
- Harness "anim" mode written (full-corpus differential): pose finiteness /
  quat sanity / continuity maxima, per-type override coverage, skeleton
  bone-name consistency, CPU skinning vertex-motion check, vis/morph/path
  evaluation tallies, segmented skin census over ALL BSAs, path flag tally,
  morph relative_targets tally.
- OPEN: 152 Meshes KF files have NiControllerSequence parse failures
  (UnexpectedEof) — all humanoid (death/idle/talk). Extraction of
  2hadeath.kf for hand-decoding was staged when the link dropped.

## Status 2026-12-04 ~15:10 JST — PC link still down

- Link down ~1 h (proxy closes every connection). All remaining lane work
  that needs the PC (sync, build, corpus runs) is queued behind link
  recovery; VM-side code is complete and self-reviewed:
  animation.rs (samplers + XYZ + generic evaluation + clip wiring + unit
  tests), traversal.rs (segmented routing), lighting.rs + viewer wiring
  (ambient fold), harness main.rs (anim differential mode + seqfail
  diagnostics with bs_version/block size/first bytes).
- Brace/paren balance check on all edited files: clean (checked next line).

## STAND-DOWN — stopped here (2026-12-04 ~14:31 JST, manager order)

Reason: owner's PC crashing under load (too many lanes building at once).
No new PC-side cargo/build/test/Ghidra processes until the manager lifts
this. My pending background PC-connection retry was killed. Note: the PC
SSH link has in fact been DOWN since ~14:20 JST (every connection closed
by the proxy) — this lane has run no PC process since the animprobe
Meshes run finished ~14:15.

### DONE and committed on the PC (branch port/p12-animation, clone A:\Project\openfo3-p12-anim)
- Commit a1fdc17: 10 new NIF block parsers (NiVisController,
  NiBoolTimelineInterpolator, bhkBlendController,
  NiBSplineTransformInterpolator, NiBSplineCompPoint3Interpolator,
  NiBSplineCompFloatInterpolator, NiMorphData,
  NiGeomMorpherController, NiPathInterpolator,
  BSTreadTransfInterpolator) + dispatch/exports.
  Corpus proof PASSED over all BSAs (20,744 files / 767,114 blocks),
  typed-exact: NiVisController 2849/2849, NiBoolTimeline 1146/1146,
  bhkBlend 753/753, BSplineTransform 107/107, BSplineCompPoint3 78/78,
  BSplineCompFloat 61/61, NiMorphData 42/42, NiGeomMorpherController
  42/42, NiPathInterpolator 42/42, BSTread 5/5; not-exact 0.
  Log: A:\Project\openfo3-re\staging\p12anim-nif.log.

### DONE VM-side, NOT yet synced to PC, NOT compiled (staged in ~/workspace/openfallout3/p12-anim-src/)
- fo3_render/src/animation.rs:
  - Type-aware samplers applied (pre-stand-down): Linear/Const/
    Quadratic-Bezier/TBC for float+Vec3 channels; quaternion sampling
    dispatches on key type (Linear slerp / Const / Quadratic SQUAD /
    TBC KB-SQUAD); sample_quaternion gained the key_type parameter and
    its one caller was updated.
  - XYZ rotation sampling: sample_transform_interpolator now samples
    xyz_rotations[0..3] via sample_float and composes with
    quat_from_euler_xyz = f3_decomp NiQuaternion::SetFromEulerAngles
    (@fnv 0x00a6e1f0) verbatim. Corpus weight: XyzRotation 10,685
    NiTransformData (Meshes BSA), xyz groups Quadratic ~10,424/axis —
    this is the dominant creature-animation encoding.
  - Generic evaluation appended: sample_float/bool/point3_interpolator
    (single + blend with decomp rules: blend float = renormalized
    weighted sum over normalized_weight>0 contributors; blend bool =
    dominant weight wins; bool keys = step semantics per
    InterpolateBooleanKey @fnv 0x00a29250), compact BSpline float/point3
    channels, NiBSplineTransformInterpolator float-point sampling,
    NiPathInterpolator (position = percent-data → NiPosData sampling,
    proven from UpdateTransform/FindKeyPair; Follow orientation via
    tangent frame; Bank via decomp formula with 4/π continuity factor),
    BSTreadTransfInterpolator stateless α-blend (named seam: original
    delta-accumulation controller BSMultiTargetTreadTransfController
    does not occur in FO3 data), morph weights + apply_morph_targets
    (relative-target rule: target 0 weight forced 1.0, per
    UpdateMorphWeights @fnv 0x00a3aa10), evaluate_visibility over
    controller chains, controller_local_time, next_controller_of.
  - Clip wiring: AnimationClip::sample_bone_transform and apply_pose
    now dispatch NiBSplineTransformInterpolator + NiPathInterpolator;
    apply_pose handles BSTreadTransfInterpolator as multi-target.
  - Unit tests appended (mod p12_tests): Quadratic midpoint, TBC
    endpoints/monotonicity, Const, Euler formula exact outputs, bool
    step boundaries, blend renormalization (7.5 case), morph relative
    forcing + apply, tread midpoint, controller local time cycles.
- fo3_render/src/scene/traversal.rs: BSSegmentedTriShape pre-arm
  removed; shapes route through the NiTriShape path via a synthetic
  block (Gamebryo: it is a NiTriShape subclass), so skin_instance >= 0
  shapes skin and register with the actor anim collector.
- fo3_render/src/lighting.rs: LightingUniform::fold_nif_ambient
  (additive, clamped); wired in fo3_viewer app/init.rs and
  app/update.rs (both lighting build sites).
- Harness (~/workspace/openfallout3/p12-key/harness_main.rs; PC copy is
  BEHIND — has extractone + animprobe seqfail detection but not the
  latest): "anim" differential mode written (full-corpus pose
  finiteness/quat sanity/continuity maxima, per-type override coverage,
  skeleton bone-name consistency, CPU skinning vertex-motion check,
  vis/morph/path tallies, segmented skin census over ALL BSAs, path
  flag + morph relative tallies); animprobe seqfail diagnostics now
  record bs_version + block size + num controlled blocks + first 16
  bytes per failing file.
- Self-review done VM-side: brace/paren balance clean on all edited
  files, sampler call sites consistent tree-wide, no import or
  function-name collisions found. NOT compile-verified.

### Arbitration results recorded
- BSpline control-point layout: Gamebryo CalculateSplineValue reads
  interleaved point-major (handle + iCount*dimension start,
  dimension*(degree+1) contiguous) — the port's existing compact layout
  is CORRECT.
- Meshes BSA animprobe (13,723 files): rotation Linear 32,611 /
  XyzRotation 10,685 / Tbc 113 / Const 74; sequence interpolators
  NiTransform 70,324 / BSplineCompTransform 53,335 / NiBool 1,275 /
  NiBoolTimeline 476 / NiFloat 2,499 / NiPoint3 428 / CompFloat 47 /
  CompPoint3 75 / Path 3 / Tread 5; VisController interpolators
  NiBlendBool 160 / NiBool 90 / none 4.
- BSSegmentedTriShape in Meshes: 677 total, skin_instance >= 0: **0**.
  Layout is corpus-proven, so FO3 segmented shapes there carry no
  NiSkinInstance (rigid node transform is the original behaviour for
  them); DLC BSA census still owed (anim mode covers it).
- Morph files (9 in Meshes) and path files (10: 6 VATS cameras + FX)
  enumerated in the earlier status entry.

### OPEN / REMAINING (in order, on resume)
1. Sync staged files to A:\Project\openfo3-p12-anim + harness copy;
   cargo check -p fo3_render -p fo3_viewer; fix compile errors.
2. **Sequence parse failures: 152 KF files in Meshes** (all humanoid:
   2hadeath, 2hrdeath, idle/talk/sitchair/pipboy/radio...) —
   NiControllerSequence::read hits UnexpectedEof and the block degrades
   to Unknown, so those animations cannot play. Hypotheses: per-file
   bs_version tail difference (Anim Notes single Ref vs count+array) or
   ControlledBlock size difference. extractone harness mode is already
   on the PC; 2hadeath.kf extraction was staged when the link dropped.
   Run animprobe (now prints bsver/blocksize/numcb/first16 for each
   failing file), hand-decode, fix the parser.
3. Run harness "anim" mode over the full Data dir: differential
   numbers (finiteness, continuity maxima, coverage per type,
   skinning motion, vis switching, segmented census incl. DLC BSAs,
   path flags, morph relative tally).
4. Per-BSA animprobe for the 5 DLC Main BSAs (segmented census
   completion) — or read it from the anim mode output.
5. Legacy 20.0.0.4 files (exactly 6: triggers\collisionboxstatic.nif +
   5 _male idle KFs — talk_handsatside_moving{,2},
   talk_handsatside_still2, pistolvariant01, eatidle): scoped legacy
   reader vs bounded seam — decide after inspecting which block types
   they contain (5/3,572 KF files).
6. Full workspace cargo test green on the PC clone; logical commits
   on port/p12-animation (evaluation / traversal+lighting / harness).
7. Path Bank: confirm from data whether any of the 42 path
   interpolators set the Bank flag (anim mode tallies flags); the
   4/π factor is a documented inference, inert if Bank is unused.

## LIGHT-MODE RESUME (2026-12-04 ~14:40 JST, owner gaming)

Owner conditions: coding + differential investigation OK; NO heavy tests/builds;
PC must not crash; everything windowless. No cargo/Ghidra on the PC in this mode.
PC SSH link is BACK (echo + git status/log verified ~14:39).

- Staged-tree audit: LF-normalized git-blob comparison of the whole
  p12-anim-src tree against clone HEAD (a1fdc17) shows EXACTLY the 5
  expected edited files differ, nothing else:
  fo3_render/src/animation.rs, fo3_render/src/lighting.rs,
  fo3_render/src/scene/traversal.rs, fo3_viewer/src/app/init.rs,
  fo3_viewer/src/app/update.rs. Plus harness main.rs (p12-key/) for the
  harness copy.
- Static review of the staged code against the committed fo3_nif APIs
  (a1fdc17): lighting fold_nif_ambient, viewer call sites, traversal
  segmented→NiTriShape synthetic routing, sampler signatures, blend /
  morph / path / tread field accesses, test-module struct literals —
  all consistent EXCEPT two defect classes, FIXED VM-side in the staged
  animation.rs (still UNVERIFIED, no build run):
  1. `Vector3.to_glam()` called at 7 sites (pose.translation,
     NiPoint3Interpolator.value ×2, NiBSplineCompPoint3Interpolator
     .value, NiBlendPoint3Interpolator.value, tread t1/t2.translation)
     — fo3_nif Vector3 has NO to_glam() (only Quaternion does). Added a
     local `v3(&Vector3) -> Vec3` helper and rewrote the 7 sites.
  2. `next_controller_of` matched 4 NifBlock variants that do not
     exist in fo3_nif (NiMaterialColorController, NiFlipController,
     NiAlphaController, NiTextureTransformController — those blocks
     parse as Unknown). Arms removed; they fall through to `_ => -1`
     with an explanatory comment.
- Remaining static risk: brace balance was checked pre-stand-down;
  the two fixes above are mechanical. First build will confirm.
- SYNC DONE (~14:52): the 5 files + harness main.rs uploaded to the PC
  clone / harness copy; SHA-256 of all 6 matches the staged copies
  byte-for-byte; clone `git status` shows exactly the 5 expected
  modified files, nothing else. NO build run (light mode).

## 152-KF investigation — ROOT CAUSE PROVEN (2026-12-04, VM-side byte analysis)

Method: BSA metadata + file bytes pulled by ranged reads only
(staging script p12anim-readmeshes.ps1, base64), decompressed and
hand-decoded on the VM. Files examined in full: _male\2hadeath.kf,
_male\2hrdeath.kf, creatures\smspinebreaker\2hadeath.kf,
_male\idleanims\sirelaxedc.kf, creatures\mirelurkking\mtidle.kf,
characters\_male\idleanims\talk_toplayerrhcasualh060.kf (bs27,
via partial stream) + sequence heads of 9 more (bs 27–34).

**The port's NiControllerSequence layout is wrong in four places.**
Proven layout (20.2.0.7, all files fit byte-exact):
- Head: name_index i32, **field @4 (NOT the count** — values run
  ncb+3..+7, semantics unresolved), **num_controlled_blocks @8 i32**.
  The port reads the count from @4 → reads too many ControlledBlocks
  → overruns the block Cursor → UnexpectedEof → block degrades to
  Unknown → the KF yields no clip. That is the failure mechanism.
- ControlledBlock = 29 bytes, stream order:
  [A i32][B i32][C i32][priority u8][node_name i32][E i32][F i32][G i32]
  - **B = interpolator Ref — PROVEN**: in 2hlholster.kf the B values
    equal the file's interpolator block indices exactly (35/35, in
    order); same pattern in every decoded file.
  - node_name at offset 13 (port reads it at 9 → garbage 0x00FFFFFF,
    so even a size-tolerant parse would target wrong nodes).
  - priority u8 at offset 12 (after C), constant per file in samples
    (0/13/15/20/26). A = 1 on cb0, -1 on all others (controller-slot
    candidate, unresolved). C = -1, E = -1 (property type),
    F = 'NiTransformController' string idx, G = -1 in all samples.
  - Port's layout [interp][ctlr][prio][node][ptype][ctype][cid][iid]
    has the right total (29) but wrong field positions.
- After the blocks: **Q i32 = -1** (unidentified Ref, present in all
  examined files), then the 7-field tail: weight f32, text_keys i32,
  cycle u32, frequency f32, start f32, stop f32, manager i32.
  **There is NO accum_root i32 in the port's tail position.**
- Trailer = accum_root_name string index, BS-version dependent:
  bs < 24: absent (2 files fit exactly without it);
  24 ≤ bs ≤ 28: i32 (talk_toplayerrhcasualh060: 64 = 'Bip01');
  bs > 28: **u16** (mtidle 84 = 'Bip01', smspine 13 = 'Bip01',
  sirelaxedc 0 = 'Bip01'). NOT nif.xml's count+Ref[] anim-note arrays
  (mtidle's u16 would demand 84 refs in 0 remaining bytes).
- The "~152 failures" figure is SUPERSEDED: it came from a truncated
  probe log. In 15/15 examined Meshes KFs @4 ≠ @8 and the port model
  overruns — the true failing population is plausibly ~all 2,740
  Meshes KFs (plus DLC BSAs). The fixed animprobe run (below) gives
  the real census. Note the probe's seqfail diagnostic prints
  numcb = raw[4..8] = the @4 field, i.e. the wrong count.
- Parser fix spec (fo3_nif blocks/animation.rs, NOT yet written —
  lands with the build window so it is compile-verified immediately):
  NiControllerSequence::read takes bs_version (already available via
  header context? — check how other readers get it; NiControllerSequence
  ::read currently takes only the reader, so thread bs_version through
  file.rs dispatch like other version-dependent readers, or read the
  trailer by remaining-length: trailer = remaining bytes after manager
  ∈ {0, 4, 2} → accum as i32/u16/absent; remaining-length is the
  robust discriminator and needs no signature change).
  ControlledBlock::read: read A, B, C, priority, node, E, F, G in
  stream order; map interpolator = B, node_name = node,
  controller_type = F, property_type = E, controller_id = G,
  keep A and C as named fields (controller_candidate / unknown_c).
  Head: read field @4 into array_grow_by slot (or a new field),
  count from @8. Tail: read Q after the blocks (store as field),
  drop the accum i32 from the tail position, read trailer per above
  into accum_root_name_index (widen u16 → i32).
  Consumers (animation.rs apply_pose / sample_bone_transform,
  sequence.rs) use cb.interpolator + cb.node_name_index — field
  meanings stay, so no consumer change is expected.

## Commands owed (run in the build window, in order)

1. `cargo check -p fo3_render -p fo3_viewer` in A:\Project\openfo3-p12-anim
   (first compile of the synced evaluation code; fix errors).
2. Write the NiControllerSequence/ControlledBlock parser fix per the
   spec above; `cargo check -p fo3_nif`.
3. Build the harness (A:\Project\openfo3-re\tools\diff-harness-p12anim,
   `cargo build --release`) and run:
   - `diff-harness.exe animprobe <Data dir>` — new seqfail census
     (expect ~0 failures; also gives per-BSA segmented census for the
     5 DLC Main BSAs and the path-flag tally for the 42 path
     interpolators, open items 4 and 7).
   - `diff-harness.exe anim <Data dir>` — the full-corpus animation
     differential (open item 3).
   - `diff-harness.exe nif <Data dir>` — re-run the block census with
     the fixed sequence parser (NiControllerSequence must now be
     typed-exact across the corpus).
4. Legacy 20.0.0.4 decision (open item 5) after the anim run prints
   their block inventories.
5. `cargo test --workspace` on the clone; logical commits on
   port/p12-animation (evaluation / traversal+lighting / parser fix /
   harness). No push.

### Named seams so far
- Tread delta-accumulation (stateless α-blend instead; the stateful
  controller does not occur in FO3 data).
- Path bank factor 4/π inferred from formula continuity at κ=κmax
  (constant DAT_01097304 is an FNV address, not resolvable to FO3).
- FP-arms separate-FOV pass belongs to the PLAYERCAM lane, not here.

## KF parser fix WRITTEN (2026-12-04 ~17:25 JST, coding-only lane)

Owner ordered remaining implementation done in parallel; build slots (2
project-wide) were busy, so this was a CODING-ONLY pass: no cargo /
compiler / Ghidra run anywhere. The fix is in the clone working tree,
UNCOMMITTED and COMPILER-UNVERIFIED.

### Written — `crates/fo3_nif/src/blocks/animation.rs` (clone A:\Project\openfo3-p12-anim)
Implemented exactly per the proven spec in the "152-KF investigation"
section above:
- `ControlledBlock`: stream order now [A][B][C][priority u8][node_name]
  [E][F][G] (29 B). Fields: `controller_candidate` (A; spec name),
  `interpolator` (B, proven Ref), `unknown_c` (C; spec name), `priority`,
  `node_name_index` (@13), `property_type_index` (E),
  `controller_type_index` (F), `controller_id_index` (G).
  Removed phantom fields `controller` and `interpolator_id_index`.
- `NiControllerSequence::read`: head = name, `unknown_at_4` (@4 stored
  as its own field, semantics recorded UNRESOLVED — not the count),
  count read as i32 from @8 with a house-style sanity guard
  (< 0 or > 65,536 → InvalidData). After the blocks: Q stored as
  `unknown_ref_after_blocks`. Tail = the 7 proven fields only
  (weight..manager); the accum i32 in the old tail position is gone.
  Trailer: accum root name read by REMAINING LENGTH via read_to_end on
  the per-block cursor (0 B → -1, 2 B → u16 widened to i32,
  4 B → i32, anything else → InvalidData). No signature change.
  Removed phantom fields `array_grow_by` and `anim_note_arrays`.
- Doc comments on both structs now record the proven layout, the
  nif.xml disagreement (data wins), and the unresolved @4 semantics.
- Byte budget: 12 (head) + 29·ncb + 4 (Q) + 28 (tail) + {0,2,4}
  (trailer) — matches the byte-exact fits from the investigation.

### Also updated — test fixture in `crates/fo3_render/src/animation.rs`
The ONLY struct-literal construction of NiControllerSequence /
ControlledBlock outside the parser (test `test_apply_pose_from_transform
_interpolator`, ~line 1112) was updated mechanically to the new fields:
`unknown_at_4: 4` (ncb=1 → observed @4 range ncb+3..+7),
`controller_candidate: 1` (cb0's proven A), `unknown_c: -1`,
`unknown_ref_after_blocks: -1`; removed `controller`,
`interpolator_id_index`, `array_grow_by`, `anim_note_arrays`.
Production consumers were re-verified: they read only `cb.interpolator`
and `cb.node_name_index` (animation.rs from_controller_sequence /
apply_pose) — meanings unchanged, no consumer edit needed.

### Transfer / verification of the edit itself
- Edited on VM copies, CRLF preserved byte-exact, scp'd in (options
  inline + quoted), SHA-256 verified PC ↔ VM:
  fo3_nif animation.rs `18c56f27…`, fo3_render animation.rs `e2da7106…`.
- PC `git status`: exactly the 5 previously synced evaluation files +
  fo3_nif/src/blocks/animation.rs modified; the fo3_nif `git diff`
  spot-check matches the reviewed VM diff hunk for hunk.
- Static checks: brace/paren/bracket balance 0/0/0 on both files; no
  remaining references to the removed fields anywhere in the clone.

### Commands owed (build window, in order — supersedes step 2 of the earlier list)
1. `cargo check -p fo3_nif` in A:\Project\openfo3-p12-anim (first
   compile of the parser fix; fix errors), then
   `cargo check -p fo3_render -p fo3_viewer` (synced evaluation code +
   the updated fixture).
2. Build the harness (A:\Project\openfo3-re\tools\diff-harness-p12anim,
   `cargo build --release`) and run:
   - `diff-harness.exe animprobe <Data dir>` — TRUE seqfail census
     with the fixed parser (expect ~0 failures; the "~152" figure is
     superseded — plausibly ~2,740 Meshes KFs were failing). Also
     yields the per-BSA segmented census (5 DLC Main BSAs) and the
     path-flag tally for the 42 path interpolators.
   - `diff-harness.exe anim <Data dir>` — full-corpus animation
     differential.
   - `diff-harness.exe nif <Data dir>` — block census re-run;
     NiControllerSequence must now be typed-exact across the corpus.
3. Legacy 20.0.0.4 decision after the anim run prints their block
   inventories.
4. `cargo test --workspace` on the clone; logical commits on
   port/p12-animation (evaluation / traversal+lighting / parser fix /
   harness). No push.

## HEAVY-MODE VERIFICATION (2026-12-04 ~17:40 JST, finisher lane)

Build slot 2 of 2 (PLAYERCAM is the other). CARGO_BUILD_JOBS=6, windowless.

- Clone state verified on resume: branch port/p12-animation @ a1fdc17,
  exactly the 6 expected modified files (5 evaluation + fo3_nif
  blocks/animation.rs), nothing else.
- **Step 1 DONE — both checks PASS, zero compile errors:**
  - `cargo check -p fo3_nif` — PASS (0.80 s; only a pre-existing
    unused-dependency manifest warning). The KF parser fix compiles
    exactly as written on the proven layout; no layout change needed.
  - `cargo check -p fo3_render -p fo3_viewer` — PASS (30.7 s). The
    synced evaluation implementation + updated fixture compile as-is.
    Warnings only (pre-existing dead-code/unused across the tree; the
    new animation.rs import block at ~1338 has 4 unused names in
    non-test builds — cosmetic, left alone: the names are used by the
    in-module test code paths).
- Next: harness build + animprobe / anim / nif runs.

## HEAVY-MODE VERIFICATION part 2 (2026-12-04 ~17:45 JST) — ⚠ PARSER LAYOUT STOP

### Harness build: fixed (harness-side only)
The synced harness main.rs (anim/extractone modes, written VM-side,
never compiled) used a non-existent fo3_bsa API (`iter_files()` /
`extract(file)`) and `NifFile::read(&bytes[..])`. Adapted those two
modes to the real APIs — the exact idiom the working modes in the same
file already use: `list_files()` → cloned names → `extract_file(&str)`
(archive bound `mut`), and `NifFile::read(&mut Cursor)`. 7 surgical
replacements, SHA-256 verified PC↔VM (22fbf21a…). Harness then builds
clean (release, 6.85 s). No layout content touched.

### animprobe (full corpus, log p12anim-animprobe.log)
- files parsed 20,738 (= 20,744 − 6 legacy, skipped by version sniff).
- **sequence-parse-failure files: 4,540; WARN "trailer length
  unexpected" × 4,561.** The new parser FAILS on the overwhelming
  majority of NiControllerSequence blocks — remainders are all
  ≡ 2 (mod 29), i.e. the parser stops k controlled blocks early.
- segmented shapes: total 1,374, with skin_instance **0** (all BSAs —
  the DLC census is now complete: no BSSegmentedTriShape in FO3 data
  carries a NiSkinInstance; rigid is the original behaviour).
- legacy files: exactly the known 6.

### ⛔ STOP — the "proven layout" is WRONG; arbitrated TRUE layout below
Per the finisher brief (layout change ⇒ stop and report), NO parser
rewrite was attempted. Evidence, three independent sources agreeing:

1. **f3_decomp (canon cross-check)**: NiControllerSequence::SaveToStream
   (FUN_00a33bf0, nicontrollersequence.cpp:155–186) writes, in order:
   name; **m_uiNumControlledBlocks (4 B)**; **m_uiNumIDTags (4 B)**;
   per block: SaveLinkID(interpolator), SaveLinkID(controller),
   **m_ucArrayItemID (1 B)**, SerializeString(AVObjectName),
   SerializeString(PropertyType), SerializeString(CtlrType),
   SerializeString(CtlrID), SerializeString(InterpolatorID);
   then weight, textKeys link, cycle, frequency, firstKeyTime,
   lastKeyTime, ownerManager link, accumulationRootName string,
   **m_usNumAnimNotes (2 B)**, then that many BSAnimNotes links.
2. **nif.xml** NiControllerSequence/NiSequence: tail = the same fields;
   BSVER>28 ⇒ "Num Anim Note Arrays" ushort + refs (BSVER 24–28 ⇒ a
   single Anim Notes Ref; BSVER<24 ⇒ absent) — this matches the
   investigation's trailer observations exactly.
3. **First-hand byte decodes** (this lane; scripts + files in
   ~/workspace/openfallout3/p12-2-verify/): gatehouse.nif seqs ×4,
   sirelaxedc.kf, 2hadeath-dlc03.kf. With count=@4 the budget
   12 + 29·count + 28 + 4 + 2 fits EXACTLY in all 6, and every field
   is sane: weight 1.0, textKeys → NiTextKeyExtraData block, cycle
   0/2, frequency 1.0, start 0.0, stop 3.0/15.0/19.2 (the sequences'
   real lengths), manager → NiControllerManager block or −1,
   accum → strings[0] = 'Bip01' / 'MegatonGateHouse01'; @8 = 1
   (NumIDTags) in all 6. ControlledBlock fields under the true
   offsets resolve perfectly (e.g. sirelaxedc nodes 'Bip01',
   'Bip01 Pelvis', 'Bip01 L Thigh'… via the string index at @9;
   gatehouse cb2 propertyType 'NiMaterialProperty', ctlrType
   'NiMaterialColorController', ctlrID 'SELF_ILLUM').

**TRUE LAYOUT (arbitrated):**
- Head: [name i32][NumControlledBlocks i32 @4][NumIDTags i32 @8].
- ControlledBlock (29 B): [interpolator Ref @0][controller Ref @4]
  [arrayItemID u8 @8 — the blend priority byte][nodeName string @9]
  [propertyType string @13][ctlrType string @17][ctlrID string @21]
  [interpolatorID string @25].
- After blocks: the 7 tail fields (weight, textKeys, cycle,
  frequency, start, stop, manager), accumRootName string i32,
  numAnimNotes u16 (BSVER>28) + that many BSAnimNotes Refs.
  There is NO Q i32 after the blocks.

**What the investigation got wrong** (its raw trailer observations
were right; the head reading was not): count is @4, not @8 (@8 is
NumIDTags); nodeName is @9, not @13 (@13 is propertyType); the byte
at @8 is arrayItemID, and "priority at @12" read the high byte of
the nodeName index; the "Q = −1" and "accum not in tail" claims do
not hold. The implemented fix (count @8, Q, remaining-length
trailer) therefore under-reads almost every sequence: census above.
Note the pre-fix (a1fdc17) parser was the classic layout — much
closer to the truth; its ~152 UnexpectedEof failures still need an
explanation from the corrective lane (check it field-by-field
against the arbitrated layout, incl. the anim-notes tail it lacked).

### anim differential (log p12anim-anim.log) — current (broken-parser) state
- KF files evaluated 3,567; whole-file parse failures 5 = exactly
  the 5 legacy 20.0.0.4 KFs. Sequences evaluated: **5** (everything
  else degrades to Unknown) → channels 0, skinning check 0 meshes.
  The pose differential is therefore NOT yet meaningful.
- NIF-side evaluation works on real data: vis controllers 2,849,
  fully evaluated 2,844, switching 288; morph controllers 42,
  applied ok 42/42, relative_targets tally {true: 42}; path
  interpolators 42, finite 42/42, flags tally {0x0001:1, 0x0003:3,
  0x0010:12, 0x0012:6, 0x0030:1, 0x0032:18, 0x0072:1} (Bank-bit
  arbitration still owed by the corrective lane); non-finite 0,
  bad quat 0 (trivially — no sequences evaluated).
- segmented census (anim mode): 1,374 total, 0 skinned (agrees
  with animprobe).

### nif census re-run (log p12anim-nif-fixed.log)
- files walked 20,744; blocks walked 767,114.
- Phase-10c typed blocks: **exact 54,635, not exact 0** — all 10
  a1fdc17 parser types remain typed-exact over the full corpus.
- NiControllerSequence: **4,995 total, 4,995 still-unknown** under
  the current parser (before/after: the pre-fix parser degraded
  ~152; the investigation's "~2,740 failing" estimate is also
  superseded — the true block population is 4,995).

### Legacy 20.0.0.4 (step ③) — decision NOT taken
The harness cannot inventory these files (the header rejects
20.0.0.4 before any block is read), so the block inventory the
decision was to rest on does not exist yet. Files confirmed (6):
triggers\collisionboxstatic.nif + 5 _male idle KFs. A
version-tolerant header read is needed to inventory them — part of
the corrective work, not attempted here.

### Commits: NONE (held)
The parser-fix change set must not land (wrong layout). The
evaluation commit is entangled with it: the fo3_render fixture edit
references the wrong parser's field names, so evaluation cannot be
committed separately without touching the parser files. Working
tree left exactly as found (6 modified files), documented here.

### Owed (corrective lane, in order)
1. Rewrite NiControllerSequence/ControlledBlock to the arbitrated
   layout above (consumers read cb.interpolator + cb.node_name_index
   — under the true layout interpolator is @0 and nodeName @9; the
   current code's field SOURCES change meaning, check every use).
   Decide the field set for NumIDTags / anim-notes (parse-and-store
   vs parse-and-skip) from the decomp struct (IDTags are per-block
   string sets — the 5 SerializeString fields ARE the ID tag data).
2. Re-run animprobe (expect seqfail ≈ 0), anim (real pose
   differential + skinning motion), nif (NiControllerSequence
   still-unknown → 0).
3. Explain the pre-fix parser's ~152 UnexpectedEof failures
   against the arbitrated layout.
4. Legacy 20.0.0.4 inventory via a version-tolerant read; then the
   scoped-reader vs bounded-seam decision.
5. cargo test --workspace green; themed commits (parsers a1fdc17
   already in; evaluation / parser correction / harness separate).

### Step ④ cargo test --workspace (finisher, 2026-12-04 evening)

- **Run 1 (log p12anim-cargotest.log): 247 passed / 1 FAILED /
  0 ignored** (17 suites reported before cargo's fail-fast stop).
  The one failure exposed a REAL BUG in the EVALUATION code (not the
  parser): `animation::p12_tests::euler_xyz_engine_formula`
  (fo3_render animation.rs).
- Root cause, arbitrated against f3_decomp
  `niquaternion.cpp SetFromEulerAngles` (@fnv 0x00a6e1f0),
  `niquaternion_decls.h` member order, and the 0x00a6e190 debug
  print's (w,x,y,z) order: **Gamebryo NiQuaternion stores components
  (w, x, y, z)** — the formula's four expressions in written order
  are w, x, y, z (pure-axis check: expression 1 always carries the
  cos(θ/2) term; expressions 2/3/4 carry the axis sines). The port's
  `quat_from_euler_xyz` passed them to glam `from_xyzw` in written
  order, rotating every component one slot (identity Euler produced
  q=(x=1, w=0) instead of (w=1)). Everywhere else in the same file,
  stored quaternions are converted `from_xyzw(q[1], q[2], q[3], q[0])`
  with the comment 「制御点は (w,x,y,z) 順」 — this function was the
  outlier. The test's cases 2–3 had been written to match the buggy
  slots (π about X expected in q.y); case 1 (identity → w=1) encoded
  the true convention and failed.
- **FIX APPLIED** (evaluation scope; the KF parser layout is NOT
  touched): expressions remapped into (x, y, z, w) argument order;
  test cases 2–3 corrected to the arbitrated expectations (π about X
  → q.x = −1; π about Y → q.y = +1); doc comment now records the
  (w,x,y,z) storage order. File SHA-256 verified after upload.
  Scoped re-run: `euler_xyz_engine_formula ... ok`.
- **Run 2 with `--no-fail-fast` (log p12anim-cargotest2.log):
  41 suites, 336 passed / 0 failed / 1 ignored — FULLY GREEN.**
  (Run 1's 17 suites / 248 tests were indeed truncated by fail-fast;
  the fo3_render lib suite is now 50 passed incl. the euler test.)
  FINISHER DONE. Net outcome: checks green, harness green, tests
  green — but the KF parser fix is REFUTED (arbitrated layout above)
  and uncommitted by design; the corrective lane's owed list stands,
  plus one addition: land the euler-quaternion fix (already in the
  working tree) with the evaluation commit.
- The euler fix rides in the same working tree (now 6 modified files
  incl. this animation.rs change) for the corrective lane to land
  with the evaluation commit. Still NO commits from this finisher.

## CORRECTIVE LANE (2026-12-04 ~18:10 JST) — parser rewrite to the arbitrated layout

Build slot: 1 of 2 (Integration-6 finisher is the other).
CARGO_BUILD_JOBS=6, windowless.

- Step ① IN PROGRESS: NiControllerSequence/ControlledBlock rewritten
  to the arbitrated layout in the clone working tree (UNCOMMITTED):
  - ControlledBlock: [interpolator @0][controller @4][array_item_id
    u8 @8][node_name @9][property_type @13][controller_type @17]
    [controller_id @21][interpolator_id @25]. The @8 byte is named
    `array_item_id` (f3_decomp m_ucArrayItemID; nif.xml calls the
    same byte "Priority" — recorded in the doc comment).
  - NiControllerSequence: head [name][count @4][num_id_tags @8]
    (@8 named `num_id_tags` per the decomp struct; nif.xml calls the
    slot "Array Grow By" — same bytes, recorded). Field set decided
    from the decomp struct + nif.xml vercond: tail = 7 fields +
    accum_root i32, then anim notes by BS version: bs>28 → u16
    count + Ref array (`anim_notes: Vec<i32>`), 24..=28 → single
    Ref stored as a 1-element vec, bs<24 → empty vec.
  - Version threading: `NiControllerSequence::read(reader,
    bs_version)`; the single dispatch site (file.rs:425) now passes
    `header.bs_header.bs_version`. No other callers exist.
  - Consumer audit: production consumers read only `cb.interpolator`
    (@0) and `cb.node_name_index` (@9) — both keep name, position
    and meaning under the true layout; no consumer edit needed.
    The fo3_render test fixture (only struct-literal construction
    outside the parser) updated to the new field set.
  - Files uploaded + SHA-256 verified PC↔VM: fo3_nif
    blocks/animation.rs dfd2f73b…, fo3_nif file.rs 0531d3b1…,
    fo3_render animation.rs c1db9952….
- Step ① DONE — `cargo check -p fo3_nif` PASS, `cargo check
  -p fo3_render -p fo3_viewer` PASS (warnings only, all pre-existing).

### Step ② DONE — harness re-runs (logs p12anim-animprobe2.log / p12anim-anim2.log / p12anim-nif3.log)
- **animprobe: sequence-parse-failure files 4,540 → 0.** All
  20,738 files parse; sequence interpolator tallies now real
  (NiTransform 104,293 / BSplineCompTransform 73,930 controlled
  blocks). Segmented census unchanged: 1,374 total, skin_instance 0.
- **anim differential (now meaningful): sequences evaluated
  5 → 3,603** over 3,567 KF files (parse failures = exactly the 5
  legacy KFs). Non-finite override components 0; bad quat lengths
  84 of 171,586 channels (recorded as observed; no non-finite
  output). Skinning: 3 meshes checked, 1 with vertex motion
  (max displacement 3.14). Vis 2,849 (2,844 fully evaluated, 288
  switching); morph 42/42 ok, relative_targets {true: 42}; path
  42/42 finite, flags tally {0x0001:1, 0x0003:3, 0x0010:12,
  0x0012:6, 0x0030:1, 0x0032:18, 0x0072:1} (step ⑤ arbitration).
  Continuity maxima are dominated by camera/teleport KFs as
  before (max translation step 7,435; 34,797 large steps).
- **nif census: NiControllerSequence total 4,995, exact 4,995,
  short 0, err 0; still-unknown 4,995 → 0.** (The harness's
  strict_parse had NO NiControllerSequence arm, so the old
  "still-unknown" column could never move — an arm was added,
  threading the file's bs_version through strict_parse; harness
  main.rs now eb5239e7….) Phase-10c typed-exact total rose
  54,635 → 59,630 (= +4,995), not-exact 0. Files walked 20,744,
  blocks 767,114.

### Step ③ DONE — the pre-fix parser's ~152 UnexpectedEof failures, explained
Field-by-field, the pre-fix (a1fdc17) parser is byte-identical to
the arbitrated layout everywhere EXCEPT the anim-notes tail:
head consumes the same 12 bytes (@8 read as "array_grow_by" =
NumIDTags slot), ControlledBlock is the same 29 bytes ("priority"
= the array_item_id byte), the 7-field tail + accum i32 are the
same. The one divergence: **the pre-fix read the anim notes
UNCONDITIONALLY as u16 count + count×i32 refs (the BSVER>28 form)**.
Proven on extracted files (probe: p12-2-corrective/probe_prefix_fail.py):
- `_male\2hadeath.kf` and `_male\2hrdeath.kf` are **BSVER 21**:
  the block ends exactly at accum_root_name (0 bytes remain), so
  the unconditional u16 read hits EOF → UnexpectedEof. These are
  the headline files of the 152.
- BSVER 24–28 files carry a single i32 Ref instead: the pre-fix
  read its low u16 as a count — ref −1 → count 65,535 → EOF;
  ref k ≥ 1 → needs 2+4k bytes with only 4 present → EOF;
  ref 0 → silent 2-byte shortfall (block "parses"; only the
  strict census would flag it short).
- BSVER > 28 files (the bulk: bs 32/34 — mtidle, sirelaxedc,
  2hadeath-dlc03 all decode with count=0 and fit exactly) parsed
  fine under the pre-fix read.
So the ~152 failures are exactly the BSVER ≤ 28 sequence
population (older-exported humanoid idle/death/talk KFs), and the
corrected parser's version-conditional tail is the fix — proven
by the 4,995/4,995 byte-exact census, which covers every BSVER
band present in the corpus.

### Step ④ DONE — legacy 20.0.0.4 inventory + decision: BOUNDED SEAM
Version-tolerant header read (probe:
p12-2-corrective/legacy_inventory.py over extractone pulls of all
6 files; headers parse cleanly with no Max-Filepath field).
All 6 are file_version 20.0.0.4, **BSVER 11**, user 10/11:
- collisionboxstatic.nif (13 blocks): NiNode ×3, NiTriStrips,
  NiTriStripsData, NiMaterialProperty, BSXFlags,
  NiStringExtraData ×3, bhkBoxShape, bhkCollisionObject,
  bhkRigidBodyT.
- eatidle.kf (95): NiControllerSequence, NiStringPalette,
  NiTextKeyExtraData, NiTransformInterpolator ×57,
  NiTransformData ×17, NiBSplineCompTransformInterpolator ×16,
  NiBSplineData, NiBSplineBasisData.
- pistolvariant01.kf (142): sequence + palette + textkeys,
  NiTransformInterpolator ×73, NiTransformData ×66.
- talk_handsatside_moving.kf / moving2.kf (80 each): sequence +
  palette + textkeys, NiBSplineCompTransformInterpolator ×59,
  NiTransformInterpolator ×14, NiTransformData, NiBSplineData,
  NiBSplineBasisData ×2.
- talk_handsatside_still2.kf (82): same family
  (BSplineComp ×57, Transform ×16, Data ×3, Basis ×2).
DECISION — bounded seam (files stay rejected at the header, the
current behaviour), on this evidence: (1) every KF carries a
NiStringPalette — at 20.0.0.4 the ControlledBlock is the
10.2–20.1 palette form ([interp][controller][palette Ref]
[5 × StringOffset] = 32 B, not 29 B) and sequence strings are
SizedStrings, so the drift is structural, not a header tweak;
(2) 20.0.0.4 has NO block-size table (added 20.2.0.5), so a
reader walks blocks purely sequentially — one misread desyncs
the file with no resync; (3) the NIF's geometry/physics types
are likewise in pre-20.2 forms. A scoped reader would be a
parallel version-branched reader family for 8–17 block types.
Cost/benefit: 6 of 20,744 files (5 minor _male idle variants +
1 static trigger collision box; 5 of 3,572 KFs) — recorded as a
measured residue, not silently dropped: the animprobe/anim runs
enumerate them by name on every pass.

### Step ⑥ DONE — full suite green + themed commits. LANE COMPLETE
- `cargo test --workspace --no-fail-fast` (log
  p12anim-cargotest3.log): **41 suites, 336 passed / 0 failed /
  1 ignored** — matches the finisher's Run 2 baseline (the euler
  fix included in both).
- Commits on port/p12-animation (local only, NO push):
  - `86eb7dc` Phase 12-B: rewrite NiControllerSequence to the
    arbitrated layout (fo3_nif blocks/animation.rs + file.rs).
  - `e7762ca` Phase 12-B: interpolator evaluation family +
    NiQuaternion storage-order fix (fo3_render animation.rs —
    evaluation implementation, the finisher's euler fix, the
    sequence fixture, the Bank arbitration note).
  - `ea0cc95` Phase 12-B: BSSegmentedTriShape skinning route +
    NiAmbientLight fold (traversal.rs, lighting.rs, viewer
    init.rs/update.rs).
  Working tree clean. The harness copy
  (A:\Project\openfo3-re\tools\diff-harness-p12anim) is not a git
  repo — its changes (anim/animprobe modes, strict_parse
  NiControllerSequence arm) live on disk there, SHA-256 eb5239e7….
- Remaining named seams (unchanged, recorded): tread
  delta-accumulation (controller absent from FO3 data), legacy
  20.0.0.4 bounded seam (step ④), path bank factor inert
  (step ⑤), FP-arms separate-FOV pass (PLAYERCAM lane).

### Step ⑤ DONE — path Bank-flag-bit arbitration
Bank = **bit 3 (0x0008)**, two agreeing sources: nif.xml
PathFlags (bit0 CVDataNeedsUpdate, bit1 CurveTypeOpen, bit2
AllowFlip, bit3 Bank, bit4 ConstantVelocity, bit5 Follow, bit6
Flip) and f3_decomp NiPathInterpolator Update (@fnv 0x00a3de50),
where the bank block is gated by `GetBit(8)` and uses the
unresolvable constant DAT_01097304 as bankFactor (the same
constant the port flagged). The port already gates on
FLAG_BANK = 0x08 — correct. Population: **0 of 42**
NiPathInterpolator blocks set 0x0008 (tally above), so the bank
branch and its inferred 4/π factor NEVER execute on real data —
the named seam is inert; the arbitration + population are now
recorded in the sample_path_transform doc comment. (Noted,
unchanged: the port applies bank only inside its Follow branch
while the original applies it to the composed transform either
way — unobservable while the Bank population is 0.)
