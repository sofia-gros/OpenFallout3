# S2-RA-PARTICLE — VM re-audit of S2-W2-PARTICLE (w27, commit b05de92)

Lane: VM re-audit (NEW PROTOCOL, owner 2026-12-05 00:39 JST). Fidelity
only; no code fixed, no builds/tests run. Port code read read-only from
A:\Project\openfo3-s2-w27 @ b05de92 via ssh-pc.sh (files copied to
step2-scratch-ra-particle/port/). Canon: ledger-G072.tsv traces +
f3_decomp sources (niparticlesystem.cpp / nipsysemitterctlr.cpp /
nipsysmeshemitter.cpp + collaborators nipsysemitter.cpp /
nipsysvolumeemitter.cpp / niblendfloatinterpolator.cpp); binary
~/workspace/openfallout3/playercam-work/Fallout3.exe used as arbiter
for constants (see below).

Scope (from S2-W2-PARTICLE-STATUS.md + ledger-G072):
- niparticlesystem.cpp: 2 divergent / 23 missing
- nipsysemitterctlr.cpp: 3 divergent / 34 missing / 2 modernization (out of scope, untouched)
- nipsysmeshemitter.cpp: 8 divergent / 21 missing

## VERDICT: FAIL — 4 named mismatching elements

### Mismatch 1 — 00aaa050 NiPSysEmitterCtlr::LoadBinary (divergent, nipsysemitterctlr.cpp)
Canon (ledger + decomp nipsysemitterctlr.cpp:9-12): body is exactly
`NiPSysModifierCtlr::LoadBinary(stream); stream.ResetStreamState();`.
The new code has NO counterpart: EmitterController in
particle_system.rs has save_binary / link_object / copy_member_data /
process_clone / register_streamables but no load_binary at all, and
the pre-existing fo3_nif NiPSysEmitterCtlr::read (unchanged by this
commit except the is_equal additions elsewhere in the file) reads
ctlr + modifier_name_index + visibility_interpolator inline with no
base-stream call and no ResetStreamState. The row's own ledger
difference text ("canon stream contains elements with no counterpart
in the port read … ResetStreamState / link-resolution step") therefore
still stands.

### Mismatch 2 — 00abd380 NiPSysMeshEmitter IsEquivalent (divergent, nipsysmeshemitter.cpp)
Canon: base Equals, equal mesh count, then PER-ITEM sub-object
IsEqual (a->vCompare(b)) for each emitter mesh, then m_74 / m_78,
then the emission-axis compare via the inverted Point3 compare.
Port fo3_nif NiPSysMeshEmitter::is_equal compares
`self.emitter_meshes == other.emitter_meshes` — raw i32 block indices,
exactly the divergence the ledger records ("port compares raw block
indices"). It also omits any emitter-object presence compare.
Port fo3_render MeshEmitter::is_equal is only a partial model of the
per-item compare: it compares per-geometry vertex_count, triangles
and vertices only (no normals, no geometry IsEqual elements), so it
does not close the row either.

### Mismatch 3 — 00abf500 NiPSysCylinderEmitter IsEqual (divergent, nipsysmeshemitter.cpp)
Canon (decomp nipsysmeshemitter.cpp @fnv 0x00c1f9e0): 
FUN_00c31b80(pkObject) && radius(+0x58) equal && height(+0x5c) equal,
where FUN_00c31b80 (nipsysvolumeemitter.cpp @fnv 0x00c31b80) =
NiPSysEmitter::Equals + an emitter-object PRESENCE compare
(both null or both non-null at +0x54; presence only, not identity).
Port fo3_nif NiPSysCylinderEmitter::is_equal = core.is_equal
(modifier + all emitter common fields — that part matches the
NiPSysEmitter::Equals element set verified in nipsysemitter.cpp
@fnv 0x00c226a0, incl. the inverted colour compare modelled as
equality) + radius + height, but it never compares emitter_object
presence: two cylinders differing only in emitter_object presence
compare equal in the port, not in canon.

### Mismatch 4 — 00abb930 blend-interpolator factory (missing row, nipsysemitterctlr.cpp)
Canon FUN_00c1bb20(usVariant, bAccumulate, bManagerControlled,
fWeightThreshold, ucArraySize): bManagerControlled is received but
NOT passed to either constructor — variant 0 ctor FUN_00a40520 and
variant 1 ctor ConstructBlendInterpolator both take only
(bAccumulate, fWeightThreshold, ucArraySize) (decomp
nipsysemitterctlr.cpp:640-660; niblendfloatinterpolator.cpp:126-130
confirms the 3-arg NiBlendInterpolator base ctor), so the produced
blend's manager-controlled flag is the base default (false).
Port create_blend_interpolator (particle_system.rs) takes
manager_controlled and stores it on the result — for a caller passing
true the port produces a manager-controlled blend where canon
produces a non-manager-controlled one.

## Divergent rows verified PASS (9 of 13)
- 00abb070 system update (niparticlesystem): rewind/accumulation
  reset, NEG_TIME first-time latch, deferred bound-update modifier
  (last vA0-true modifier runs after the pass, only if active),
  inactive modifiers skipped, finish code 7, first-particles ancestor
  flag 0x400000 walk — all element-exact vs trace.
- 00abb5b0 LoadModifiers: base hook, count via GetLinkID, per-modifier
  InsertSorted with attach + bound-update flag — exact.
- 00abc080 EmitParticlesInInterval: window guards, duration/start,
  u16 first/count arithmetic, per-interval cap applied, back-dated
  ages (duration − ++first/rate), unconditional UpdateEmitter call —
  exact (cap VALUE unproven, see below).
- 00abc2f0 emitter-controller update: rewind reset of scaled time,
  target/target-modifier guards, manager time assignment (value
  unproven, see below), stale-span reset with (flags & 6) == 0 gate,
  scaled-time early-out, both-interpolators-present gate, blend
  resolution for both slots (normalized weights, highest-weight index,
  0xFF sentinel), newTime = birthRateTime when either time set,
  manager fast path (scaledLastTime + Active-equivalent bool sample +
  interpolator identity record + return), posed-active path (posed
  rate: delta/rewind-to-0 handling + single interval; keyed rate:
  wrap segment at rateEnd with double midpoint sample
  (dDelta * 0.5 + oldTime) then the remaining segment), keyed-active
  interval walk (20-iteration cap, wrap handling, begin/end index
  searches, midpoint rate sampling, wrapped offset += hi−lo key time,
  EmitParticlesInInterval argument order) — all match the trace.
- 00abcc20 ComputeEmitterParticleTransform: inverse(emitter world)
  composed with geometry world, position through the composed
  transform, velocity switch with exactly cases 0/1/2 and no default
  action (decomp-confirmed), case 1 random-cube direction unitized
  then scaled by speed + speedVariation*(rand − 0.5), case 2 axis
  rotated, magnitude computed before unitize — exact.
- 00abd600 PickRandomVertex: index = rand % vertex count, position
  copy, velocity-mode-0 normal re-aim preserving magnitude (guarded
  by normals presence), then the emitter transform — exact.
- 00abd700 PickEmitterParticle (edge): triangle pick with 6-attempt
  degenerate retry + index wrap, rand%3 edge-endpoint remap, line
  path (seg = (vertexCount−1)*ratio, seg+1), midpoint position,
  averaged-normal velocity for mode 0, emission-type-4 edge
  interpolation, transform — exact.
- 00abe480 mesh-emitter Load: modelled shell with canon element
  order (base volume-emitter load call, stream-state reset, then
  velocity type u32, emission type u32, axis 3×f32) — matches the
  trace's element sequence (FUN_00c223b0 base + FUN_00a64670 reset +
  two u32 reads + axis load).
- 00abe5d0 EmitFromMesh (face): triangle pick + clamp + 6-attempt
  retry, centroid × 1/3, averaged-normal velocity for mode 0,
  emission-type-3 in-triangle placement
  edgeA + (scaleA * (edgeB * scaleB − edgeA) + v0) with
  scaleA = FUN_00c1ced0(rand/32767), line-type delegation to the edge
  sampler, transform — exact.
- 00abf100 update_emitter_sample dispatch: unit-random geometry
  index with ==count clamp and >=count reject, skin-partition ensure
  before dispatch, emission-type dispatch (1/3 face, 2/4 edge, else
  vertex; skinned variants when skin data present) — matches the
  trace's call matrix.

## Spot-checks of remaining (missing) rows — ≥8, all PASS
1. 00abb890 GetInterpControllerIndex: stricmp against the two
   controller-id strings → 0 / 1 / 0xFFFF — exact (string VALUES
   unproven, see below).
2. 00abb8e0 CreateInterpolatorByIndex: 0 → float interpolator(0.0),
   1 → bool interpolator(false), else none — exact.
3. 00abb9a0 BlendInterpolator::get_value_for_index: single-channel
   shortcut (flag + stored index → stored value at +0x20), else the
   channel array — exact.
4. 00abbb40 CopyMemberData (emitter ctlr): base copy, visibility
   interpolator cloned, zero-phase randomization gated on
   (dest flags & 0x6) == 0 && dest phase == 0.0 — exact except the
   phase-range constant (unproven, below).
5. 00abbc20 RegisterStreamables: base failure propagates false,
   then visibility interpolator registration — exact (modelled as
   counters).
6. 00abbe90 LinkObject: legacy branch gated on
   stream version < 0x0A010068, float keys stolen to slot 0 and bool
   keys to slot 1 with source count/type/presence cleared; current
   branch zero-phase randomization + visibility resolution — exact
   except the phase-range constant (unproven, below).
7. 00abcba0 FUN_00c1ced0 (port inverse_sqrt): bit hack 0x5f3759df,
   one Newton iteration with 0.5 / 1.5, returns number * y — exact
   vs decomp body (the port's function NAME says "inverse sqrt" but
   the returned value is canon's number * rsqrt(number)).
8. 00abce40 EnsureSkinPartition: geometry/skin guards, bones per
   partition = max(bone count, 4), 4 bones per vertex, returns true
   only when a partition was built (false when one already exists) —
   exact (construction itself via the supplied builder callback,
   modelled).
9. 00abcf00 SkinVertex (free form): combined transform
   root-bind * inverse root world * bone world * bone bind; scaled
   rotation for position, rotation-only for normal; weights at
   vert*4 + r; remap indexing bone_index_table[remap[count*vert + r]]
   vs direct bone_index_table[r] — verified line-by-line against the
   decomp body (nipsysmeshemitter.cpp:1059-1150), incl. the (1,0,0)
   normal fallback and unitized normal / raw position outputs.
10. 00abdaf0 GetRandomEmitterParticle: record index
    (int)(unit_random * count) clamped to count−1, vertex
    (vertexCount−1) * unit_random, extra-data-gated normal velocity —
    exact.
11. 00abdcb0 / 00abe110 skinned face/edge sampling: group/partition
    index picks with >= count−1 clamps, empty-sample fallback to the
    random-record path, strip vs triangle index forms, rand%3 edge
    remap — exact.
12. 00abb3d0 MultiBoundNode::insert_sorted: head on empty, before
    first greater key, else tail, then attach to the node — exact.
13. 00abf2a0 set_skin_geom / 00abf990 link_object (mesh emitter):
    geometry registration with parallel skin wrapper reserved to the
    bone count; link step = base link, count via GetLinkID,
    register each in order — exact as modelled (stream-flags |= 0x33
    is the port's model of the canon streamable-registration bits).

## Binary constant verification (auditor's own reads of Fallout3.exe)
Function VAs in the decomp are real .text addresses (spot-verified
at 0x00c1ced0). The decomp's DAT_ extern addresses for this unit do
NOT appear as operands in the on-disk exe (same known suffix
mismatch the NISTREAM-RDATA lane recorded), so values were verified
by usage + value scan:
- 32767.0 (RAND divisor): exactly one f64 32767.0 exists in .rdata
  (file offset 0x9C77C8, VA 0x00DC8DC8) and that address is
  code-referenced; every canon use is rand()/32767 or rand()*2/32767
  — port RAND_DIVISOR = 32767.0 ✓.
- −3.402823466e+38 (time sentinel): f32 bit pattern FF FF 7F FF
  present throughout .text as the immediate sentinel; port NEG_TIME
  = −f32::MAX ✓ (exact same bits).
- 0.5 / 1.5 (rsqrt + midpoint constants): f64 0.5 and 1.5 present in
  .rdata (e.g. file 0x9B67E8 / 0x9E5DD0); port uses 0.5 / 1.5 in the
  same positions (f32 literals in the rsqrt, f64 0.5 in the posed-rate
  midpoint path matching canon's double DAT_01011588) ✓.
- 1/3 (face centroid): port uses 1.0/3.0 f32 constant in the same
  position as canon DAT_01017718 ✓.

## Unproven / modelled items (NOT proven; carried from the lane, confirmed as modelled in the code)
- DAT_011ae75c per-interval emission cap VALUE: port uses
  u16::MAX placeholder (EmitterController::max_particles_per_interval).
- DAT_01017a40 phase-random range: port assumes 2π (TAU) in
  link_object and copy_member_data.
- DAT_01096324 manager time: port assumes 0.0 in the
  manager-controlled branch of update.
- Controller-ID strings DAT_011ae754 / DAT_011ae758: port uses
  "Birth Rate" / "Emitter Active" from Gamebryo convention; the
  binary memory image is not mappable from the on-disk exe sections.
- FUN_00a36250 scaled-time helper (update_scaled_time): reconstructed
  from call-site semantics (cycle 0 wrap / 1 ping-pong / else clamp
  with inactive-outside-range), no canon body in this unit.
- EmitterAccessor::SkinVertex partition variant shares the free
  SkinVertex accumulation (no separate trace); FUN_004a3760 3-arg
  form read as add-scaled.
- Base-class bodies in other canon files (modifier-ctlr load/copy/
  link, NiStream internals, geometry IsEqual, skin-partition
  construction) are modelled as named hooks/counters/builders; the
  ensure-partition trigger condition in update_emitter_sample is
  modelled as partition-absence (canon tests a skin-instance field).
- Random-source precision: a few index picks evaluate the unit
  random in f64 where the canon trace writes a float result
  (e.g. update_emitter_sample, mesh_reconstruction_sample) — values
  agree except possibly at exact index boundaries; recorded here as
  modelled, not counted as a mismatch.

## Naming rule
PASS. Full diff 2413b32..b05de92 (3,848 lines) grep for
FUN_ / DAT_ / Cls_ / GlobalObjectO2 = 0 matches; same grep over all
6 changed files at b05de92 = 0 matches (code and comments).

## Bottom line
Rows do NOT proceed: 4 elements above need a fix lane
(00aaa050 load_binary counterpart; 00abd380 per-item IsEqual;
00abf500 emitter-object presence; 00abb930 factory manager flag),
then a scoped S2-RA-PARTICLE re-run. The other 9 divergent rows and
all spot-checked missing rows are element-exact (subject to the
unproven/modelled list). No builds/tests in this lane (new protocol).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle/.
