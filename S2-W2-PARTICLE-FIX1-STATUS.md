# S2-W2-PARTICLE-FIX1 — fix lane for the 4 S2-RA-PARTICLE mismatches

- Worktree A:\Project\openfo3-s2-w27, stacked on b05de92.
- Commit: **b25527e** (local only, no push). Diff vs b05de92: exactly
  3 files, 80 insertions / 16 deletions (fo3_nif blocks/particles.rs
  58/7, fo3_render particle_mesh_emitter.rs 17/7, fo3_render
  particle_system.rs 5/2). Tree clean after commit.
- Canon verified FIRST per item (f3_decomp primary; ledger-G072 as
  check): emitterctlr LoadBinary body at nipsysemitterctlr.cpp
  (@fnv 0x00c1bdf0) = base LoadBinary + ResetStreamState only;
  factory @fnv 0x00c1bb20 (same file, lines 640-660) passes only
  (accumulate, weightThreshold, arraySize) to both variant ctors;
  mesh IsEquivalent @fnv 0x00c1d6b0 (nipsysmeshemitter.cpp:1751-1775)
  and cylinder @fnv 0x00c1f9e0 + volume-emitter compare @fnv
  0x00c31b80 (nipsysvolumeemitter.cpp:218-234, emitter object at
  +0x54, presence only).
- No builds/tests in this lane (pipeline: scoped VM re-audit ->
  VM cargo check -> PC batch). Naming grep over the 3 changed files:
  zero FUN_/DAT_/Cls_/GlobalObjectO2.
- Note: first commit attempt (6c414c9) carried a whole-file CRLF
  flip of particles.rs (the b05de92 blob is LF; the scp'd CRLF copy
  was stored unconverted). Fixed by converting to LF and amending;
  final commit is b25527e with the small diff above.

## Per-item disposition

1. **00aaa050 EmitterCtlr LoadBinary — FIXED (fo3_nif).**
   NiPSysEmitterCtlr::read now delegates to a load_binary step that
   performs the base (modifier-controller) load via load_binary_base
   (single-interpolator controller part, target modifier name,
   visibility interpolator reference — the same field set/order as
   before, no extra/missing fields) and then calls
   reset_stream_state(). The byte reader carries no per-stream
   state, so the reset consumes no bytes and clears nothing; that
   modelling fact is stated in the code comment at the step.

2. **00abd380 mesh-emitter IsEquivalent — FIXED (both sides).**
   - fo3_nif NiPSysMeshEmitter::is_equal: raw i32 index-vector
     compare removed. New element order = core (base) equality ->
     emitter-object presence (new parameters, both-null-or-both-
     present) -> equal mesh count -> per mesh: presence match
     (link -1 = absent) and, when both present, the resolved
     sub-object equality supplied by the caller through the
     `mesh_is_equal` predicate (the block stores only links, so
     resolution is the caller's; no in-tree callers existed) ->
     initial_velocity_type (m_74) -> emission_type (m_78) ->
     emission axis (canon inverted Point3 compare = equality as
     its negation).
   - fo3_render MeshEmitter::is_equal: added the emitter-object
     presence compare (Option slot on both sides) after the base
     gate, and the per-item compare now uses the new
     MeshGeometryData::is_equal (vertices + normals + triangles —
     the geometry-data arrays the model carries) instead of
     vertex-count/triangles/vertices only. Velocity/emission types
     and the axis equality were already present and are kept.
     Render geometry slots hold geometry by value, so per-item
     presence is structural on this side (recorded here for the
     re-audit).

3. **00abf500 cylinder IsEqual — FIXED (fo3_nif).**
   NiPSysCylinderEmitter::is_equal now compares emitter-object
   presence ((emitter_object >= 0) on both sides; link -1 = absent)
   immediately after the core equality and before radius/height,
   matching the canon order (volume-emitter compare, then +0x58
   radius, +0x5c height). Radius/height and the core field set were
   already matching and are unchanged.

4. **00abb930 blend-interpolator factory — FIXED (fo3_render).**
   create_blend_interpolator still receives manager_controlled
   (canon signature) but no longer passes it on: both variants are
   constructed with manager_controlled = false, so a factory-made
   blend is never manager-controlled. BlendInterpolator::new itself
   is untouched (direct construction can still set the flag).

## Ready for
Scoped S2-RA-PARTICLE re-run over the 4 rows, then the coordinator's
VM cargo check / PC batch for the w27 stack (b05de92 + b25527e).
Scratch: ~/workspace/openfallout3/step2-scratch-particle-fix1/.
