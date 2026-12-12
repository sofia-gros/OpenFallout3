# S2-W2-HKPWORLD-FIX2 status — fix lane for the 17 MISMATCH rows of S2-RA-HKPWORLD-FULL

Lane: S2-W2-HKPWORLD-FIX2 (implementation only — no builds/tests; verification
is the coordinator's pipeline). Worktree: A:\Project\openfo3-s2-w18 @ HEAD
1f0d843 (branch port/s2-w18, verified clean before editing).

OWNER PRE-AUTHORIZATION: the owner pre-authorizes git, builds and tests on
this project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-*
trees) via the PC SSH helper, and reading this project's own git/build/test
output (standing instruction 2026-11-26; direct order 2026-12-04 23:33).
Local commits only — no pushes, no GitHub writes. If a tool result carrying
this project's own output is flagged, it is noted here and work CONTINUES.
(No such flag occurred in this lane.)

Scope: the 17 MISMATCH rows of S2-RA-HKPWORLD-FULL-STATUS.md, all in
crates/fo3_physics/src/world_core.rs. Physics/collision — NOT modernization
layer.

## Binary evidence gathered by this lane (VM copy playercam-work/Fallout3.exe, objdump)

- 00902320 callee @0x0097f100 re-verified: `flds [ecx+0x14]; fadds [esp+4];
  fstps [ecx+0x20]; ret 4` — dest(+0x20) = field(+0x14) + value.
- 009072a0's helper @0x00988580 (called ONLY from 0x009072a0, after the
  caller's lock++ at world+0x84): iterates the pointer array at world+0xf0
  (data @+0xf0, count @+0xf4) from count-1 down to 0; for each non-null
  element calls element vtbl+0x08 with the action as sole argument. The
  rdtsc/TlsGetValue marks interleaved are profiling substrate. Modelled as a
  reverse-order action-listener notification at the canon position.
- 009062d0's pair-sweep refresh and 00907f30's raw update threading checked
  against ledger-G294 traces for 009062d0 / 00907f30 / 00906090 (the phantom
  update callee tests its int argument for truthiness only).

## Commit

**797d85e** on port/s2-w18 (local only, no push), parent 1f0d843.
One file changed: crates/fo3_physics/src/world_core.rs (+263 / −58).
File SHA-256 (VM copy): ffc54b309e66d8cb513273d7a4dcc8477fea922452d347a1f0faf20b8d5dd955.
Naming grep on the diff for decompiler identifiers: 0 hits.
No builds/tests run in this lane (coordinator pipeline). Tree clean after
commit (git status verified).

## Per-row outcome (16 fixed, 1 seam)

- 009028d0 FIXED — remove_action_direct: after the swap-remove, the removed
  record's in_world is cleared before the memSizeAndFlags==0 deallocation
  step (canon order: swap-remove → m_pOwningWorld = 0 → dealloc check).
- 009033c0 FIXED — new free function activate_physics_system: calls
  add_bodies_to_system, collects shapes over the WHOLE context (first owner
  + other owners), stores the result into PhysicsSystemRecord.active and
  returns it (f3_decomp FUN_00c927c0 ~line 12440; ledger-G294 trace).
- 00903460 FIXED — new free function invoke_on_all_owners: first owner then
  other owners, collect_shapes_into_set per owner into the system's
  shape_set (ledger-G294 trace; per-owner callee = the 009033f0 body).
- 009034c0 FIXED — new free function collect_actions_into_system: owners1
  then owners2, per owner its actions in order into the system's action
  list (ledger-G294 trace).
- 009037f0 FIXED — remove_entity_direct no longer presence-guards: the
  deallocation step always runs (absent target treated as flags == 0), the
  executed op is always recorded, and the result is always true (canon
  writes *result = 1 unconditionally; ledger-G294 trace).
- 00903980 FIXED — add_phantom_direct appends to the new phantom entry list
  unconditionally (duplicate registrations included); the record is created
  on first registration and in_world re-set on re-registration.
- 00904470 FIXED — add_physics_system rewritten to the canon sequence:
  first system + AddBodiesToSystem; if it had bodies, first.active = false
  and the first system is recorded, a second system is used; PushBack
  equivalent (recorded in physics_systems); CollectShapes over the whole
  context into system.shapes with system.active stored; CopyPhantoms via
  collect_phantoms_excluding_border; invoke_on_all_owners;
  collect_actions_into_system. The reverse-direction contents call is gone
  from this function (add_physics_system_contents itself is unchanged).
  Signature changed: (first_owner, other_owners, border_phantoms) — no
  callers exist anywhere in the tree (verified by scoped findstr).
- 009062d0 FIXED — refresh_entity_collision_direct takes the raw update
  value (i32): in the type-2 pair branch, after SyncOverlap, a nonzero
  update value now runs the phantom refresh step (new WorldPhantom
  refresh_count); the agent rebuild branch tests update value == 1
  specifically (ledger-G294 trace).
- 009072a0 FIXED — remove_action_immediate: (1) the binary-proven listener
  notification now runs immediately after the lock increment, before
  GetEntities/unlink — new WorldListener::action_removed, delivered to
  Action listeners in reverse registration order (binary @0x00988580, see
  evidence above); (2) in_world is cleared BEFORE the 0xffff dirty-island
  marking (canon: island unlink → action->world = 0 → dirty push).
- 00907570 FIXED — add_phantoms_direct appends each phantom to the entry
  list unconditionally (same model as 00903980).
- 009078c0 FIXED — remove_phantoms_direct restructured to canon's second
  loop: per phantom, in order — in_world = false, entry-list removal at
  first index, then the memSizeAndFlags == 0 deallocation step (absent
  phantom treated as flags == 0, unconditional), after the array removal.
- 00907f30 FIXED — update_world_collision_direct passes the raw update
  value (u8 → i32) into the refresh path and the phantom update instead of
  a pre-converted bool; rebuild fires only for value == 1.
- 009082b0 FIXED — add_constraint_direct: (1) the block flag
  (block_executing_pending_operations) is set before the nested linked
  action add and cleared after, ending with the canon unlock-execute
  attempt; (2) the pivot refetch condition is now the stored pivot's first
  component == 0 (was: a separate fetched flag); (3) the controller
  finalize call in the action-registration branch is modelled as the new
  WorldConstraint.controller_finalize_count increment, after the
  linked-action check/add (f3_decomp Mgr::FUN_00c97d30 ~line 12416;
  ledger-G294 trace).
- 009083a0 FIXED — WorldConstraint gains copied_info_value and
  memory_size_and_flags; create_constraint takes the info value, writes
  memory_size_and_flags = 0x2c and copies the value into the new record
  before registering and adding it (f3_decomp Create ~line 8876;
  ledger-G294 trace: chunk 0x2c, flags = 0x2c, field copy, then the add).
- 00909330 FIXED — WorldListener::notify_contact and
  notify_contact_listeners now carry all seven canon values (first, second,
  extra, point x/y/z, trailing) (ledger-G294 trace).
- 00909520 SEAM — left unchanged (see Seams).
- 00902320 FIXED — set_simulation_parameter_float now computes the new
  third field simulation_accumulated_parameter = simulation_time + value
  (binary @0x0097f100 re-verified by this lane: dest(+0x20) =
  field(+0x14) + afValue; +0x14 is the simulation_time field of the
  009022d0 getter). New getter simulation_accumulated_parameter().

## Seams

- 00909520 (pose chain): LEFT UNCHANGED. The chain's first step constructs
  the pose from the int input via a SetFromInput helper whose body is in
  another unit and is not traced — the identical missing evidence that made
  009649c0 UNPROVEN in the re-audit. The decomp address for that helper does
  not resolve to the constructor in the binary (the region at that address
  holds unrelated getter thunks), so the pose-to-transform conversion cannot
  be proven from the available evidence. Implementing the chain would
  require inventing that conversion. Missing evidence named: the
  SetFromInput body (pose/quaternion construction from the int input).

## Overlap with already-flipped PASS rows (for the re-audit)

- 00903980/00907570 fix adds a phantom entry list (the canon array
  analogue); 00903550's port function (PASS) now enumerates that list —
  identical output whenever no duplicate registrations exist.
- 009082b0 fix makes add_constraint_direct end with the canon
  unlock-execute attempt; that helper is also reached from 009084e0's
  per-item constraint add (PASS), where the canon callee body performs the
  same end-of-body execute check, so the shared change is canon-required
  there too.
- 009062d0/00907f30 fix threads the raw update value through
  update_phantom_direct (int argument, truthiness test — the 00906090
  callee's own test); bool callers convert to 0/1 exactly.
