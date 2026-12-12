# S2-RA-HKPWORLD-FIX2 status — SCOPED independent element re-audit of the 17 HKPWORLD rows targeted by FIX2

Lane: S2-RA-HKPWORLD-FIX2 (VM, read-only audit — no builds, no tests, no
flips, no code changes).
Target: port @ **797d85e** on A:\Project\openfo3-s2-w18 (branch port/s2-w18,
parent 1f0d843), file crates/fo3_physics/src/world_core.rs pulled read-only
via the SSH helper (`git show 797d85e:...`); VM copy SHA-256 =
**ffc54b309e66d8cb513273d7a4dcc8477fea922452d347a1f0faf20b8d5dd955**,
identical to the fix lane's recorded hash — the audited bytes are the
committed bytes. Scratch: step2-scratch-ra-hkpworld-fix2/ (world_core.rs,
fix.diff).
Canon: ledger-G294 element traces (audit/chunks/ledger-G294.tsv),
f3_decomp hkpworld.cpp bodies, and the BINARY (VM copy
playercam-work/Fallout3.exe, objdump) — this lane re-verified the fix's two
binary claims itself (below). Physics/collision — NOT modernization layer.

## Verdict counts (all 17 rows audited individually, no sampling)

- **PASS (element-proven): 16**
- **MISMATCH: 0**
- **UNPROVEN: 1** (00909520 — the fix lane's seam, confirmed unchanged)
- 16 + 0 + 1 = 17 ✓

## Binary claims re-verified by this lane (objdump, VM Fallout3.exe)

- **00902320 callee @0x0097f100 CONFIRMED**: `flds [ecx+0x14]; fadds
  [esp+4]; fstps [ecx+0x20]; ret 4` — dest(+0x20) = field(+0x14) + value.
  Caller @0x00902320 loads the float arg, passes the object at this+0x08,
  calls 0x0097f100. The fix's `simulation_accumulated_parameter =
  simulation_time + value` (world_core.rs:1552) plus its new getter match
  element-for-element (+0x14 is the 009022d0 getter's field).
- **009072a0 helper @0x00988580 CONFIRMED**: ebx = world + 0xf0 (array data
  @+0xf0, count @+0xf4); edi = count − 1; loop runs DOWN to 0; null elements
  are skipped; each non-null element is called through vtbl+0x08 with the
  action as sole argument; rdtsc/TlsGetValue marks interleaved are profiling
  substrate; tail-jmps to the shared leave helper @0x00988440. Corroboration
  that the +0xf0 array is the port's Action-listener list: FireActionAdded
  @0x009884d0 (called at the end of add-action @0x00907120) iterates the
  SAME +0xf0 array in reverse calling vtbl+0x04 (the added callback), and
  f3staging's verified body for 0x00988580 names slot +0x08
  `actionRemovedCallback`. The fix's `notify_action_removed` (reverse
  registration order, ListenerKind::Action, sole action argument, called
  immediately after the lock increment) matches every element.

## Per-row verdict table

| VA | Verdict | Evidence |
|---|---|---|
| 009028d0 (remove action, type 0x0e) | PASS | remove_action_direct (world_core.rs:2131): swap-remove → removed.in_world = false → memSizeAndFlags==0 deallocation step → lock-- + unlock-execute. Canon order (ledger trace; predecessor finding) exactly restored. |
| 009033c0 (system activation) | PASS | New activate_physics_system (line 301): add_bodies_to_system, then collect_shapes_from_elements over the WHOLE context (first owner's records first, then other owners), result stored into PhysicsSystemRecord.active and returned — ledger trace verbatim (`active = CollectShapes(world, system); system->active = active; RET active`). |
| 00903460 (InvokeOnAllOwners) | PASS | New invoke_on_all_owners (line 322): first owner then other owners, collect_shapes_into_set per owner into system.shape_set — the per-owner callee is the already-PASS 009033f0 body; order exact. |
| 009034c0 (action collection) | PASS | New collect_actions_into_system (line 335): owners1 then owners2, per owner its actions in order appended to system.actions — ledger trace verbatim. |
| 009037f0 (single-entity removal, type 2) | PASS | remove_entity_direct (line 1384): presence guard gone — absent target treated as flags == 0 so the deallocation step always runs, the executed op is always recorded, result always true (canon writes *result = 1 unconditionally). |
| 00903980 (add phantom, type 0x0d) | PASS | add_phantom_direct (line 1600): record created on first registration, in_world re-set on re-registration (canon's m_pOwningWorld = this), and the phantom entry list is appended UNCONDITIONALLY — duplicate registrations included, as canon appends to m_kPhantoms. |
| 00904470 (AddPhysicsSystem) | PASS | add_physics_system (line 2337) now follows the ledger sequence exactly: AddBodiesToSystem into first; if it had bodies, first.active = false and first is PushBack-recorded (physics_systems), a second system is used; PushBack(system); CollectShapes over the whole context into system.shapes with system.active stored; CopyPhantoms via collect_phantoms_excluding_border into system.phantoms; invoke_on_all_owners; collect_actions_into_system. The reverse-direction add_physics_system_contents call is gone from this function (that function itself is unchanged). |
| 009062d0 (entity collision refresh, type 0x12) | PASS | refresh_entity_collision_direct (line 1885) takes the raw update value (i32): in the type-2 pair branch, after sync_phantom_overlap, a nonzero update value increments the partner phantom's refresh_count (canon's phantom->refresh() call); the agent rebuild branch tests update value == 1 specifically. Both previously-named differing elements restored. |
| 009072a0 (remove action immediate) | PASS | remove_action_immediate (line 2164): (1) binary-proven listener notification (see above) runs immediately after the lock increment, before entity/island unlink; (2) in_world is now cleared BEFORE the 0xffff dirty-island marking — canon order (island unlink → action->world = 0 → dirty push) restored. |
| 00907570 (phantom batch add, type 0x0f) | PASS | add_phantoms_direct (line 1635): each phantom appended to the entry list unconditionally, in_world re-set on re-registration — same model as 00903980, canon-exact. |
| 009078c0 (phantom batch remove, type 0x10) | PASS | remove_phantoms_direct (line 1694) restructured to canon's second loop, per phantom in order: in_world = false → entry-list removal at first index → record removal → memSizeAndFlags == 0 deallocation step, with an absent phantom treated as flags == 0 (unconditional). Canon's first loop is broadphase substrate per the predecessor audit. |
| 00907f30 (world collision update, type 20) | PASS | update_world_collision_direct (line 1961) threads the raw update value (u8 → i32) into refresh_entity_collision_direct and update_phantom_direct instead of a pre-converted bool; rebuild fires only for value == 1 inside the refresh path, the mode!=0 solve branch still tests update == 1. |
| 009082b0 (add constraint, type 8) | PASS | add_constraint_direct (line 2237): (1) block_executing_pending_operations set before the nested linked-action add and cleared after, ending with attempt_execute_pending_operations (the canon unlock-execute attempt; attempt_execute itself checks the block flag, so the nested add cannot fire mid-add); (2) pivot refetch condition is now the stored pivot's first component == 0; (3) controller_finalize_count increment sits inside the action-registration branch, after the linked-action check/add — the canon T40() position (Mgr::FUN_00c97d30; ledger trace). |
| 009083a0 (constraint create) | PASS | create_constraint (line 2288): memory_size_and_flags = 0x2c written and copied_info_value = the info value copied into the new WorldConstraint record BEFORE register + add — ledger trace order (chunk 0x2c, flags = 0x2c, p->unk08[7] = a3->m_08, then the add call). |
| 00909330 (contact notify loop) | PASS | WorldListener::notify_contact and notify_contact_listeners (line 2633) now carry all seven canon values in canon order (first, second, extra, point x/y/z, trailing). |
| 00902320 (simulation parameter setter) | PASS | set_simulation_parameter_float (line 1552): simulation_accumulated_parameter = simulation_time + value — binary-verified above (@0x0097f100: dest +0x20 = field +0x14 + afValue); the destination is now a field distinct from both getters' fields and from the DispatchOp parameter storage. |
| 00909520 (pose chain) | UNPROVEN | SEAM CONFIRMED: the fix diff contains zero "pose" hunks — set_pose_from_input (line 1576) is byte-identical to the parent (identity store of the raw i32), and no pose→transform chain was added. Disposition correct: the chain's first step (pose construction from the int input via the SetFromInput helper) is unprovable from the available evidence — the same missing evidence that keeps 009649c0 UNPROVEN — so implementing the chain would require inventing the conversion. Row stays pending. |

## The 3 flagged overlaps — explicit judgements

- **(a) 00903550 enumeration reads the new phantom entry list —
  CONFIRMED-SAFE.** Canon 00903550 iterates world->m_kPhantoms, which is
  precisely the array the canon add functions append to unconditionally;
  the port's phantom_entries list is that array's analogue (appended on
  every add, first-index removal in the batch remove, record-removal
  paired). Absent duplicate registrations the entry list mirrors the
  record array in order, so 00903550's output is identical; WITH duplicates
  canon would emit the duplicates too, and the port now does the same —
  the change makes the flipped row MORE canon-faithful, not less.
  ADVISORY (not a regression on 00903550, no verdict changed): the fix
  also added a `phantom_entries.retain(...)` to the single-phantom
  remove_phantom_direct, which drops ALL duplicate entries where canon's
  removeAt(indexOf) drops one. That function is not one of the 17 scoped
  rows and does not affect any scoped verdict, but a future audit of the
  single-remove row will flag it in the duplicate scenario; recommend the
  coordinator note it for a one-line follow-up fix (remove first matching
  entry only).
- **(b) add_constraint_direct's end-of-body execute attempt reaching
  009084e0's per-item add — CONFIRMED-SAFE.** Ledger trace for 009084e0
  shows its per-item constraint add CALLs FUN_00c97d30 — the very body of
  009082b0, whose own end is m_8c = 0 followed by the unlock-execute
  attempt. The shared port change is therefore canon-required on the
  009084e0 path as well; no regression on the flipped row.
- **(c) update_phantom_direct now takes the raw int — CONFIRMED-SAFE.**
  The callee's own body (00906090, ledger trace) tests its int argument
  for truthiness only (`IF(abProcessContacts)` before the contact
  processing step); the port now tests `process_contacts != 0` at the
  identical position. Bool callers (the public update_phantom entry and
  the pending-op executor) convert with `as i32`, i.e. exactly 0/1, so
  their behaviour is bit-identical to before. The executed-op record
  stores `process_contacts != 0`, preserving the previous ledger shape.

## Naming grep

Grep of the full fix diff AND of the whole audited world_core.rs @ 797d85e
for `FUN_|DAT_|Cls_|param_|unk_|GlobalObject`: **0 hits** — no decompiler
identifiers.

## Flip scope

Exactly **16 rows** are flip-eligible on this audit, pending the
coordinator's PC build/test batch at 797d85e (the VM compile pre-check
S2-CK-HKPWORLD-FIX2 is already CHECK-PASS at this HEAD; this lane ran no
builds/tests and performed no flips):

009028d0, 009033c0, 00903460, 009034c0, 009037f0, 00903980, 00904470,
009062d0, 009072a0, 00907570, 009078c0, 00907f30, 009082b0, 009083a0,
00909330, 00902320

**NOT flipped**: 00909520 stays pending (UNPROVEN seam — SetFromInput body
still missing evidence).
