# S2-W2-HKPWORLD-FIX1 lane status

Lane: S2-W2-HKPWORLD-FIX1 (fix lane for the 2 element mismatches + 11 compile errors
named by S2-V-HKPWORLD).
Worktree: A:\Project\openfo3-s2-w18 (branch port/s2-w18), stacked on 99f6254.
Commit: **1f0d843** (local only, no push). Worktree clean after commit.
Files changed (2 files, 9 insertions / 4 deletions):
crates/fo3_physics/src/world_core.rs, crates/fo3_physics/src/rapier/world.rs.
NO builds/tests in this lane (per brief; the S2-V-HKPWORLD re-run verifies).

## Canon verification before editing (f3_decomp PRIMARY, ledger-G294 as check)

- 00c67aa0 FlushEntries — decomp body read directly (hkpworld.cpp, FUN_00c67aa0_Class):
  `if (m_iNumberOfEntries >= 3000) m_iNumberOfEntries = 3000;` FIRST, then
  `count = m_iNumberOfEntries; num = min(count, DAT_011afe7c); start = count - num;`
  sink RemoveEntities(&entries[start], num); flag-0x20 clear loop over [start, capped);
  `m_iNumberOfEntries = start`. Ledger-G294 trace for 00c67aa0 matches this order
  element-for-element. Verifier's reading CONFIRMED.
- 00906d80 RemoveEntities — decomp body read directly (hkpworld.cpp, namespace
  f3m_00906d80, community match): the per-entity loop runs the registry/island removal
  helpers, frees the entity's agents (agents=0, agentCount=0), then
  `if (e2->memSizeAndFlags == 0) e2->deallocateInternalArrays();`, then the final
  per-entity call. The ledger trace for the single-entity sibling 009037f0 shows the
  identical step (`IF(target->m_04 == 0) CALL target->vf14()` after the agent free).
  Verifier's reading CONFIRMED: the deallocation belongs inside the per-entity loop,
  gated on memSizeAndFlags == 0.
- ListenerKind — read in the port: a fieldless enum of 13 unit variants (kind tag for
  the listener registry), used as the key of HashMap<ListenerKind, Vec<...>> at
  world_core.rs:822. Adding Hash to its derives cannot change any behaviour.
- rapier/world.rs SetEntityPosition arm — `rb.position()` returns the rigid body's
  isometry; its rotation field is a unit quaternion (Copy). The deref produced the raw
  quaternion, which isometry construction does not accept (E0308). Taking the field
  without the deref passes the unit quaternion unchanged, so the existing rotation is
  preserved exactly — the position-only semantics the verifier confirmed.

## Per-item disposition

1. **FlushEntries tail window (00c67aa0) — FIXED.** In
   `GamebryoPendingAdds::flush_removals` (world_core.rs): the capped branch now also
   truncates the removal list to the capped count (3000), and the window start is
   computed from the capped count (`start = count - take`) instead of the full list
   length. For len > 3000 the entries beyond the cap are now dropped and the flushed
   window / remainder match canon; for len <= 3000 behaviour is unchanged (the
   existing unit test `flush_removals_takes_tail_window_and_clears_flag` exercises
   len 3 / budget 2 and its expectations still hold by construction: count 3,
   take 2, start 1, flush [6,7], remainder 1). The sibling `process_pending_adds`
   was NOT touched (verifier: canon-identical in all reachable states).
2. **RemoveEntities batch deallocation (00906d80) — FIXED.** In
   `WorldCore::remove_entities_direct` (world_core.rs): the per-entity loop now
   captures the record returned by the registry removal and, when
   `record.memory_size_and_flags == 0`, increments `deallocation_callback_count` —
   the same condition and recording the single-entity path (`remove_entity_direct`)
   and the phantom batch path already use, placed per-entity inside the loop as in
   canon's sequence.
3. **Compile errors (11) — FIXED.**
   a. 10x E0599: `ListenerKind` derive line gains `Hash`
      (`#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]`). No semantic change:
      fieldless kind tag, derive only adds the HashMap-key capability.
   b. 1x E0308 (rapier/world.rs, SetEntityPosition reflection arm):
      `let rotation = *rb.position().rotation;` -> `let rotation = rb.position().rotation;`
      — passes the unit quaternion to the isometry construction; rotation preserved
      exactly, only the position is replaced.

Nothing else changed: on-PC `git diff` before commit showed exactly these 4 hunks
(2 files, +9/-4). No decompiler identifiers in added lines (added lines use only
existing port names: memory_size_and_flags, deallocation_callback_count, truncate).

## Compile-risk note (no build run in this lane)

All four changes mirror patterns already compiling elsewhere in the same files:
the dealloc check is copied from `remove_entity_direct` on the same return type;
`Vec::truncate` and the capped-count arithmetic cannot underflow
(take = min(count, budget) <= count); `Hash` on a fieldless enum always derives;
the unit-quaternion field is Copy, so the non-deref read is a plain copy into the
isometry constructor that expects exactly that type. Residual risk assessed as
minimal; the S2-V-HKPWORLD re-run (re-audit scoped to the 2 rows + full build/test
of fo3_physics) is the verifying step.
