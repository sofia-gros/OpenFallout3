# S2-RA-PARTICLE-MODELLED — independent re-audit of the PARTICLE modelled-rows fix (3330688)

Lane: VM re-audit, scoped to the changed elements only. Worktree
PC A:\Project\openfo3-s2-w27 @ 3330688 (parent c4a23b3), diff taken
from the fix lane's verified tar pair (w27-c4a23b3.tar /
w27-3330688.tar) extracted under
step2-scratch-ra-particle-modelled/{parent,new}. Binary evidence:
my own objdump disassembly of Fallout3.exe (playercam-work) and my
own PE reader (step2-scratch-ra-particle-modelled/audit.py). No PC
builds/tests, no ledger flips. Completed 2026-12-05.

## Load-bearing findings — independently re-verified

1. **.data raw end = VA 0x0106c800: CONFIRMED.** My PE parse:
   .data VA 0xf46000, raw size 0x126800 → raw end 0x0106c800,
   virtual size 0x23579c. Addresses 0x108ec68/6c/70 lie inside the
   virtual range but beyond the raw data → zero-initialised BSS →
   the disputed translation constants are (0, 0, 0). ✓
2. **Rotation constant @0xf72574 = identity: CONFIRMED.** Nine
   file-backed f32s read by me: (1,0,0, 0,1,0, 0,0,1). (Minor:
   per the section headers this address sits in the file-backed
   .data range, not .rdata as the fix record says; the value is
   unaffected.)
3. **value_d4 source @0xdb7260 = −FLT_MAX: CONFIRMED.** f32 =
   −3.402823466e+38, bits 0xff7fffff. Port NEG_TIME = −f32::MAX
   (particle_system.rs:16) — the same value.
4. **Emission axis @0xf72598 = (1,0,0): CONFIRMED.** Three f32s
   (1.0, 0.0, 0.0). Port uses glam Vec3::X = (1,0,0).

## Per-row verdict table (10 rows, changed elements only)

| VA | Verdict | Evidence (my disassembly → port) |
|---|---|---|
| 00ababe0 | **PASS** | Binary: base call 0x833110; unconditional 13-dword copy this+0x68 → this+0xdc; flag byte +0xc4 gates (cmp issued before the copy, branch effective after it — rep movsl does not touch flags) the reset of the +0x68 block: translation ← dwords @0x108ec68/6c/70 = BSS (0,0,0), rotation ← 9 dwords @0xf72574 = identity, scale dword at +0x98 never written. Port update_world: base compose first, previous_world = world, then under `world_space` rotation = Mat3::IDENTITY, translation = Vec3::ZERO, scale untouched. Element-for-element. |
| 00abb800 | **PASS** | Factory: alloc 0x110, ctor 0xabb760: base call; byte +0xc4 = 1; +0xc8/+0xcc/+0xd0 = 0; float +0xd4 ← flds [0xdb7260] = −FLT_MAX; bytes +0xd8/+0xd9 = 0. Port MultiBoundNode::create: flag_c4 = true, value_d4 = NEG_TIME (−f32::MAX); the rest is the derived Default (empty bound list, false flag bytes) — matching the zero stores. |
| 00abb820 | **PASS** (changed element) | Binary: RemoveAll on this+0xc8 (call 0xabb340), then base destructor call 0x84b120, then conditional delete 0x110 under flags bit 0. Port destroy: bounds.remove_all() then the new base_destroy_calls increment — the added base element sits exactly where the binary's base call sits. The conditional delete remains ownership-modelled (unchanged element, not re-judged). |
| 00abbbd0 | **PASS** | Binary: base ProcessClone call 0xac65b0, then the +0x40 interpolator's virtual call (vtable +0x68) with the clone process, gated on non-null. Port: base counter first, then `interp.process_clone(process)` gated on Some — the call now routes through the interpolator's own operation, same order and gate. |
| 00abbc20 | **PASS** | Binary: base registration call 0x8d1810; false returns immediately (al = 0); then the +0x40 interpolator's virtual registration (vtable +0x54) gated on non-null; returns true. Port register_streamables: !base_ok → false, base counter, then `interp.register_streamables(&mut base_register_calls)` gated on Some, returns true. Gate, order and return all match. |
| 00abf020 | **PASS** (changed element) | Binary: array at +0x68 released (call 0x8875d0), array at +0x58 released, then base destructor call 0xac5e40, then conditional delete 0x88. Port destroy already cleared both arrays; the fix adds base_destroy_calls increment after both clears — the base element is present and positioned after both releases, before the (ownership-modelled, unchanged) delete. |
| 00abf2a0 | **PASS** (changed element) | Binary SetSkinGeom order: geometry registered into the +0x54 array (call 0xabee90), skin wrapper constructed and registered into the +0x64 array (call 0xabef50), and only then `orb $0x33, 0x38(%eax)` on the flags word of the object at geometry+0xb8. Port set_skin_geom now applies `stream_flags |= 0x33` LAST, after both array pushes, on the stored slot's geometry — the changed element (flags position) is proven. NOT re-judged (unchanged by this commit, out of scope): the flags-target model (Option<u32> field vs the canon flags object) and the pre-existing wrapper-push-before-slot-push order in the port. |
| 00abf480 | **PASS** | Factory: alloc 0x88, ctor 0xabf070: base call; both arrays constructed; +0x74/+0x78 = 0; axis at +0x7c/+0x80/+0x84 ← f32s @0xf72598/9c/a0 = (1,0,0). Port MeshEmitter::create now sets emission_axis = Vec3::X; the zero words match the derived Default (unchanged elements). |
| 00abce40 | **PASS** | Binary MakePartitions call (0x850050, thiscall on the constructed skin object) receives exactly 8 stack arguments in order: model-data pointer ([geometry+0xb8]), skin-data pointer, bones-per-partition (ebx), 4, then four zero dwords (pushes at abceae–abceb6). Port build_partition now receives (geometry, skin data, bones_per_partition, 4, 0, false, false, false) — the 0 plus three falses are the same four zero dwords. The widened stub in particles.rs passes the same set. Construction body remains the skinning layer's (unchanged). |
| 008b2590 | **PASS** (already-matching claim verified, whole body) | Binary body in full: base call 0x8a8490; vtable word store 0xe2d564; `movl $0, 0x34(%esi)`; return — nothing else is written. The claim holds: the only field write is m34 = 0, and EmitterController::default has controller_interpolator: None (particle_system.rs:1760). No edit was needed and none was made. |

## Naming rule

**PASS — 0 hits.** Grep for `FUN_|DAT_|Cls_|GlobalObjectO2` over
all three changed files at 3330688 (particle_system.rs,
particle_mesh_emitter.rs, particles.rs) and over the added lines
of the diff: zero matches, comments included.

## Flipped-rows untouched — CONFIRMED

The c4a23b3..3330688 diff touches exactly 3 files, 14 hunks, all
inside the 9 fixed rows' functions, plus: two additive struct
fields (base_destroy_calls on MultiBoundNode / MeshEmitter), two
additive Interpolator methods, and two pure signature widenings
of the build_partition callback type (MeshEmitter::
update_emitter_sample pass-through and the particles.rs stub) —
neither widening changes any statement, value or behaviour of the
row that owns that function. No element of any already-flipped
PARTICLE row was altered.

## Stopped rows — CONFIRMED untouched

None of the stopped rows' port functions (class_names /
mesh_emitter_class_names / volume_emitter_class_names,
is_target_modifier, init_mesh_emitter_class, clone_items) appears
anywhere in the diff; rows 008b4ff0, 00c1c2f0, 008b6c30, 008b7570,
00abbda0, 00acba70, 00855550, 00abf400 remain pending exactly as
the fix lane left them. The RTTI attribution conflict was not
adjudicated here — it remains a coordinator decision.

## Flip-ready count

**10 of 10 rows PASS** on their changed elements (9 fixed +
008b2590 verified already matching). All 10 are flip-ready,
subject to the coordinator's own gate. No ledger rows were
flipped by this lane; no PC build/test was run.
