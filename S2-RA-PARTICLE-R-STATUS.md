# S2-RA-PARTICLE-R — scoped VM re-audit of PARTICLE-FIX1 (w27, commit b25527e)

Lane: VM re-audit (NEW PROTOCOL). Fidelity only; no builds/tests run.
Port read read-only from A:\Project\openfo3-s2-w27 @ b25527e via
ssh-pc.sh (HEAD verified: b25527ec35ccb468bfe198ce70d5f1e1b0a00b35,
tree clean; fix diff b05de92..b25527e = 3 files, 80 insertions /
16 deletions, matching the FIX1 status). Canon: f3_decomp primary
(nipsysemitterctlr.cpp / nipsysmeshemitter.cpp /
nipsysvolumeemitter.cpp), ledger-G072 traces as check. Scope: ONLY
the 4 elements changed by PARTICLE-FIX1; the rest of the original
S2-RA-PARTICLE re-audit stands unchanged.

## VERDICT: PASS — all 4 elements element-exact

### 1. 00aaa050 NiPSysEmitterCtlr::LoadBinary — PASS
Canon (decomp nipsysemitterctlr.cpp:9-13): body is exactly
`NiPSysModifierCtlr::LoadBinary(stream); stream.ResetStreamState();`
— nothing else. Port: NiPSysEmitterCtlr::read now delegates to
load_binary, which is exactly load_binary_base followed by
reset_stream_state() and nothing else. load_binary_base reads the
same field set in the same stream order as the pre-fix read (whose
field sequence the original audit had already verified for the FO3
layout): NiSingleInterpController part, modifier_name_index (u32),
visibility_interpolator reference (i32) — no extra, no missing
fields. The reset is modelled as a no-op (the plain byte reader
carries no per-stream state; canon's reset likewise consumes no
stream bytes), stated in the code comment at the step — the same
modelling standard other lanes apply to stream-state resets.

### 2. 00abd380 NiPSysMeshEmitter IsEquivalent — PASS (both sides)
Canon (decomp nipsysmeshemitter.cpp:1751-1775): base Equals ->
equal mesh count -> per item: presence mismatch fails, both-present
requires the sub-object compare (vCompare) -> m_74 -> m_78 ->
negation of the inverted axis compare. The base Equals for this
class is the volume-emitter compare (decomp
nipsysvolumeemitter.cpp:218-234): NiPSysEmitter::Equals + the
emitter-object presence compare at +0x54 (the mesh class layout
carries the emitter-object slot at 0x54, consistent).
- fo3_nif NiPSysMeshEmitter::is_equal: element order is exactly
  core equality (the NiPSysEmitter::Equals element set verified in
  the original audit) -> emitter-object presence (supplied as
  parameters, both-null-or-both-present) -> equal mesh count ->
  per mesh: presence match (link -1 = absent, i.e. link >= 0 is
  present) and, only when both present, the caller-supplied
  resolved sub-object equality predicate -> initial_velocity_type
  (m_74) -> emission_type (m_78) -> emission axis equality (the
  negation of canon's inverted Point3 compare). The raw i32
  index-vector compare is gone.
- fo3_render MeshEmitter::is_equal: base gate -> emitter-object
  presence (Option is_some on both sides) -> equal slot count ->
  per-slot MeshGeometryData::is_equal -> velocity type -> emission
  type -> axis equality. MeshGeometryData::is_equal compares the
  geometry-data arrays the model carries: vertices + normals +
  triangles (the original audit's named gap — normals absent — is
  closed; the remaining MeshGeometryData fields are type-test
  flags, world transform, skin wrapper and stream-flags
  scaffolding, not geometry data). Per-item presence on this side
  is structural: slots hold geometry by value, so both sides are
  always present — as disclosed in the FIX1 status.

### 3. 00abf500 NiPSysCylinderEmitter IsEqual — PASS
Canon: FUN_00c31b80 (volume-emitter compare = NiPSysEmitter::Equals
then emitter-object presence at +0x54, presence only) && radius
(+0x58) && height (+0x5c). Port fo3_nif
NiPSysCylinderEmitter::is_equal is now core.is_equal ->
(emitter_object >= 0) presence equality on both sides (link -1 =
absent) -> radius -> height: the presence compare sits in canon's
position, immediately after the core equality and before
radius/height. Core field set unchanged (already verified).

### 4. 00abb930 blend-interpolator factory — PASS
Canon (decomp nipsysemitterctlr.cpp:640-660): the factory receives
bManagerControlled but passes only (bAccumulateAnimations,
fWeightThreshold, ucArraySize) to both variant constructors, so a
factory-made blend's manager-controlled flag is the base default
(false); variants are 0 -> float blend, 1 -> bool blend, anything
else returns null. Port create_blend_interpolator still receives
manager_controlled (canon signature) but discards it
(`let _ = manager_controlled;`) and constructs BOTH variants with
manager_controlled = false; variant dispatch 0/1/other->None is
unchanged. BlendInterpolator::new itself still stores the flag it
is given (verified at its constructor), so direct construction is
unaffected — the factory behaviour now matches canon exactly,
including for a caller passing true.

## Naming rule
PASS. The fix diff b05de92..b25527e (181 lines) greps zero for
FUN_ / DAT_ / Cls_ / GlobalObjectO2, in both the full diff and its
added lines alone.

## Bottom line
All 4 previously mismatching elements (00aaa050, 00abd380,
00abf500, 00abb930) are now element-exact. Combined with the
original S2-RA-PARTICLE audit (the other 9 divergent rows PASS,
13 spot-checked missing rows PASS, subject to its recorded
unproven/modelled list), the PARTICLE rows are eligible to flip on
this element PASS plus the coordinator's VM cargo check / PC batch
build for the w27 stack (b05de92 + b25527e). No builds/tests in
this lane (new protocol).
Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle-r/.
