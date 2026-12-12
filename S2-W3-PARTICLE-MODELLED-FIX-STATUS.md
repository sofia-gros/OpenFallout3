# S2-W3-PARTICLE-MODELLED-FIX — the 18 modelled-only PARTICLE rows (w27)

Lane: S2-W3-PARTICLE-MODELLED-FIX. Worktree A:\Project\openfo3-s2-w27
@ c4a23b36fd78a3d8266e0e55714417f84bb3011b (branch port/s2-w27, clean
at lane start; PARTICLE-IMPL 4c3e105 + FIX2 6efbd16 + BLEND c4a23b3
already in). Spec: S2-RA-PARTICLE-FULL-STATUS.md. No ledger flips.
No PC build/test; VM cargo check only.

## Improvement #10 — the 18 rows with CURRENT ledger verdicts

Checked 2026-12-05 against audit/chunks/ledger-G072.tsv. Every one
of the 18 still carries the unflipped verdict 関数がない未実装
(missing) — none has been flipped or reclassified since the RA
record, so all 18 stay in scope.

| # | VA | Canon file | RA classification | Ledger verdict now |
|---|---|---|---|---|
| 1 | 008b4ff0 | niparticlesystem.cpp | UNPROVEN (RTTI name-array accessor) | 関数がない未実装 |
| 2 | 00ababe0 | niparticlesystem.cpp | UNPROVEN (world-transform update) | 関数がない未実装 |
| 3 | 00abb800 | niparticlesystem.cpp | UNPROVEN (CreateObject factory) | 関数がない未実装 |
| 4 | 00abb820 | niparticlesystem.cpp | UNPROVEN (scalar-deleting dtor) | 関数がない未実装 |
| 5 | 008b2590 | nipsysemitterctlr.cpp | UNPROVEN (base ctor, slot null) | 関数がない未実装 |
| 6 | 00abbbd0 | nipsysemitterctlr.cpp | UNPROVEN (ProcessClone counter) | 関数がない未実装 |
| 7 | 00abbc20 | nipsysemitterctlr.cpp | UNPROVEN (RegisterStreamables counter) | 関数がない未実装 |
| 8 | 00abbda0 | nipsysemitterctlr.cpp | UNPROVEN (IsTargetModifier, class-id param) | 関数がない未実装 |
| 9 | 00acba70 | nipsysemitterctlr.cpp | UNPROVEN (IsTargetModifier PS variant) | 関数がない未実装 |
| 10 | 00c1c2f0 | nipsysemitterctlr.cpp | UNPROVEN (RTTI name-array accessor) | 関数がない未実装 |
| 11 | 00855550 | nipsysmeshemitter.cpp | UNPROVEN (static-init shell, counter) | 関数がない未実装 |
| 12 | 008b6c30 | nipsysmeshemitter.cpp | UNPROVEN (RTTI/global accessor) | 関数がない未実装 |
| 13 | 008b7570 | nipsysmeshemitter.cpp | UNPROVEN (RTTI/global accessor) | 関数がない未実装 |
| 14 | 00abf020 | nipsysmeshemitter.cpp | UNPROVEN (scalar-deleting dtor) | 関数がない未実装 |
| 15 | 00abf2a0 | nipsysmeshemitter.cpp | UNPROVEN (SetSkinGeom order/model) | 関数がない未実装 |
| 16 | 00abf400 | nipsysmeshemitter.cpp | UNPROVEN (CloneItems map substitution) | 関数がない未実装 |
| 17 | 00abf480 | nipsysmeshemitter.cpp | UNPROVEN (CreateObject factory) | 関数がない未実装 |
| 18 | 00abce40 | nipsysmeshemitter.cpp | UNPROVEN (EnsureSkinPartition callback) | 関数がない未実装 |

Out of scope per brief (untouched): 008cd640, 008d0810, 00abbcc0,
and the compute_scaled_time simplified-model row.

## Per-row work

Binary method: Fallout3.exe (playercam-work) read directly — PE
section mapping, objdump disassembly of the real functions, and
file-backed value reads. Two facts established first: (1) the
.data section's raw data ends at VA 0x0106c800, so every .data
address above that is zero-initialised BSS at runtime (its file
bytes are meaningless); (2) my own reader re-verified the RA
settlements (u16 cap at 0x01066f5c = 15; pointers at
0x01066f54/58 → "BirthRate"/"EmitterActive"). The decomp DAT_
labels do NOT convert by a single offset (DAT_011f426c's real
address is 0x108ec68, found only in the disassembly), so every
settlement below rests on the disassembly of the real function,
not on converted labels.

### Fixed (9 rows)

- **00ababe0 (world-transform update)** — real body at 0xababe0:
  base call; then a 13-dword copy this+0x68 → this+0xdc (previous
  = current); the flag byte at +0xc4 is tested AFTER the copy, and
  when set, the current block's translation is stored from the
  three dwords at 0x108ec68/6c/70 and its rotation from the
  9-dword constant at 0xf72574. Binary values: the rotation
  constant at 0xf72574 is exactly the identity matrix
  (1,0,0,0,1,0,0,0,1, file-backed .rdata); the translation
  dwords sit in BSS (above 0x0106c800) and are therefore 0.0 —
  translation (0,0,0). Scale is not written. Port fix in
  WorldTransformState::update_world: base step (parent compose,
  the base call's own effect) first, previous_world = world
  second, then — under a renamed `world_space` parameter carrying
  the +0xc4 flag — rotation = identity and translation = zero,
  scale untouched. The old port order (previous = old world,
  root-only local reset) is gone.
- **00abb800 (CreateObject factory)** — real factory at 0xabb800:
  alloc 0x110, ctor at 0xabb760. Ctor body (binary): base call;
  byte +0xc4 = 1; list head/count at +0xc8/+0xcc/+0xd0 = 0;
  float +0xd4 = the f32 at 0x00db7260 = −3.402823466e+38
  (−FLT_MAX); bytes +0xd8/+0xd9 = 0. Port fix in
  MultiBoundNode::create: flag_c4 = true, value_d4 = NEG_TIME
  (the port's −f32::MAX constant); the rest already matched the
  default (empty list, zero bytes).
- **00abb820 (scalar-deleting destructor)** — real body at
  0xabb820: list RemoveAll at +0xc8, base destructor call, then
  conditional delete (0x110) under flags bit 0; returns this.
  Port fix in MultiBoundNode::destroy: bounds.remove_all() then
  a new base_destroy_calls counter increment (same pattern the
  PARTICLE-IMPL chain used for the emitter-controller destroy).
- **00abbbd0 (ProcessClone)** — real body at 0xabbbd0: base call,
  then the +0x40 interpolator's own clone-processing virtual
  call when present. Port fix: Interpolator gains its own
  process_clone operation on the clone process, and
  EmitterController::process_clone now calls it for the
  visibility interpolator instead of incrementing the shared
  counter in its place.
- **00abbc20 (RegisterStreamables)** — real body at 0xabbc20:
  base registration call, false propagates; then the +0x40
  interpolator's own registration virtual call when present;
  returns true. Port fix mirrors the clone fix:
  Interpolator::register_streamables records on the shared
  registration counter, called from
  EmitterController::register_streamables.
- **00abf020 (mesh-emitter scalar-deleting destructor)** — real
  body at 0xabf020: the +0x68 array is released first (skin
  wrappers), then the +0x58 array (geometry slots), then the
  base destructor call, then conditional delete (0x88). The
  port already cleared in that order; fix adds the missing base
  element: MeshEmitter::destroy now ends with a new
  base_destroy_calls counter increment.
- **00abf2a0 (SetSkinGeom)** — canon order (ledger trace of the
  real body): geometry-slot registration, skin-wrapper
  construction and registration, and only then the geometry's
  stream-flags word |= 0x33. Port set_skin_geom set the bits
  FIRST. Fix: the 0x33 assignment now runs last, applied to the
  stored slot's geometry. (The flags target remains the port's
  per-geometry Option<u32> model of the flags object.)
- **00abf480 (mesh-emitter CreateObject factory)** — real factory
  at 0xabf480: alloc 0x88, ctor at 0xabf070. Ctor body (binary):
  base call; both arrays constructed empty; words +0x74/+0x78 =
  0; the emission axis at +0x7c..+0x88 is stored from the three
  f32 at 0x00f72598 = (1.0, 0.0, 0.0). Port fix in
  MeshEmitter::create: emission_axis = Vec3::X (was the default
  zero vector). The arrays' capacity words are Vec-modelled and
  carry no port element.
- **00abce40 (EnsureSkinPartition)** — trigger/return elements
  were already exact; the construction call itself now carries
  every canon argument. The port's build_partition callback
  receives (geometry, skin data, bones-per-partition, 4, 0,
  false, false, false) — the full argument set of the canon
  MakePartitions call — instead of only the first four values.
  The matching stub in particles.rs was updated to the widened
  signature. (The construction body remains the skinning
  layer's; no port code builds partitions.)

### Verified already matching (1 row)

- **008b2590 (base ctor)** — real body at 0x8b2590: base call,
  class-table word store, then `movl $0, 0x34(%esi)` — the
  controller-interpolator slot starts null, and nothing else is
  written. EmitterController::default already has
  controller_interpolator: None. No edit.

### Still modelled — STOP per the brief (8 rows)

- **008b4ff0, 00c1c2f0, 008b6c30, 008b7570 (RTTI accessors)** —
  the real accessors are 6-byte `mov eax, imm32; ret` stubs:
  0x8b4ff0 → 0x01091f78, 0x8b6c30 → 0x01091f98, 0x8b7570 →
  0x01092688 (0xc1c2f0 in the binary is a larger unrelated
  function; the ledger itself flags that VA as a coverage-gaps
  marker). All three returned objects live in BSS (above
  0x0106c800): they are runtime-constructed two-word
  {name, base} objects built by static-initialiser thunks
  (common ctor at 0x7bb010). DISCREPANCY: the constructing
  thunks name those objects "NiGeomMorpherController"
  (0x1091f78, base 0x1091ef4), "NiKeyBasedInterpolator"
  (0x1091f98, base 0x1092a00) and "NiColorInterpolator"
  (0x1092688, base 0x1091f98) — none of which matches the
  class the ledger attributes the accessor to (NiParticleSystem
  / NiPSysMeshEmitter / NiPSysVolumeEmitter). The name-list
  content therefore does not survive a binary check, so the
  port's single-name class_names() lists stand unchanged
  rather than being replaced by a guess.
- **00abbda0, 00acba70 (IsTargetModifier, both variants)** — the
  RTTI chain walk compares against the object at 0x01091f98
  (the ledger's g_01202500). Its settled identity is exactly
  what the accessor discrepancy above leaves open: the binary
  constructs that object under the name "NiKeyBasedInterpolator",
  which cannot be the emitter class these checks canonically
  test for. STOP: the port's caller-supplied class-id parameter
  stands unchanged.
- **00855550 (static-init shell)** — the real body is a single
  tail jump to the base registration function at 0x831b00. The
  port's counter model (init_mesh_emitter_class) represents
  exactly that one call; there is no value or further element
  in the binary to settle. No edit.
- **00abf400 (CloneItems)** — canon: the output is the clone
  map's lookup of this; per geometry, the map's clone is
  registered when the lookup succeeds, the original otherwise.
  The port's CloneProcess maps ids to ids and cannot yield the
  mapped geometry object, so the mapped-vs-original identity
  element is not representable; in value terms both branches
  register a copy of the source geometry, so no observable
  value differs. No edit rather than a guessed restructure.

## Files changed

- crates/fo3_render/src/particle_system.rs (00ababe0, 00abb800,
  00abb820, 00abbbd0, 00abbc20)
- crates/fo3_render/src/particle_mesh_emitter.rs (00abf480,
  00abf020, 00abf2a0, 00abce40)
- crates/fo3_render/src/particles.rs (00abce40 stub signature)

No flipped row's proven element was touched: the edits are
confined to the modelled elements of the rows above (the
interpolator clone/register additions only reroute the same
counter increments through the interpolator's own operations;
copy/clone paths that consume create() overwrite the factory
fields in full).

## Verification

- Commit: **3330688** on port/s2-w27 (parent c4a23b3), local
  only, no push. 3 files changed, 76 insertions, 33 deletions.
- Committed-blob verification: `git show HEAD:<path>` SHA-256
  equals the edited working files (LF-normalised) for all three
  files — particle_system.rs 4d2d4e8a…, particle_mesh_emitter.rs
  fc256416…, particles.rs 643000d8….
- VM cargo check: PC git archive of 3330688 (tar SHA-256
  31449fd2… verified identical on both sides) extracted to
  step2-scratch-particle-modelled-fix/check; under
  `flock -w 1800 ~/workspace/.cargo-build.lock`,
  CARGO_BUILD_JOBS=2, toolchain cargo/rustc 1.99.1:
  `cargo check -p fo3_render` **finished successfully** (59 s);
  the only warnings are pre-existing ones elsewhere in the
  crate — none in the particle files, no errors. fo3_render is
  the only crate touched, so it is the only crate checked.
- No PC build/test was run. No ledger rows were flipped.

## Bottom line

18 rows dispositioned: **9 fixed** from binary-settled values
(00ababe0, 00abb800, 00abb820, 00abbbd0, 00abbc20, 00abf020,
00abf2a0, 00abf480, 00abce40), **1 verified already matching**
(008b2590), **8 still modelled** with the discrepancy named
(008b4ff0, 00c1c2f0, 008b6c30, 008b7570 — the RTTI-object
identity conflict; 00abbda0, 00acba70 — the same conflict via
the compared class-id object; 00855550 — single tail-jump call,
nothing further to settle; 00abf400 — clone-map object identity
not representable in the id-only clone process). The 8
still-modelled rows need a coordinator decision on the RTTI
attribution conflict before any further work: the binary
constructs the returned objects under different class names
than the ledger's per-file attribution, and this lane did not
substitute a guess.
