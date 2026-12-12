# S2-RA-HKPWORLD-R re-audit status (NEW PROTOCOL, VM lane — no builds/tests)

Lane: S2-RA-HKPWORLD-R (scoped element re-audit only; never fixes code, runs NO builds/tests).
Target: commit **1f0d843** on A:\Project\openfo3-s2-w18 (branch port/s2-w18), stacked on 99f6254 —
the HKPWORLD-FIX1 fix stack for the 2 element mismatches + 11 compile errors named by
S2-V-HKPWORLD (see S2-V-HKPWORLD-STATUS.md / S2-W2-HKPWORLD-FIX1-STATUS.md).
Method: PC read-only via ssh-pc.sh — `git log`/`git show 1f0d843` (diff = exactly the 4 claimed
hunks, 2 files, +9/−4; worktree HEAD = 1f0d843c80900eb9711351aa51ac1e6e4f63da55) and the full
HEAD copies of world_core.rs (2798 lines) / rapier/world.rs (558 lines) pulled to scratch and
read in context. Canon: ledger-G294 traces (audit/chunks/ledger-G294.tsv) for 00c67aa0 and
00906d80, cross-checked against the fix lane's direct f3_decomp readings recorded in
S2-W2-HKPWORLD-FIX1-STATUS.md. Scratch: step2-scratch-ra-hkpworld-r/ (fix-diff.txt,
world_core.rs.txt, rapier_world.rs.txt).

## Verdict: PASS (scoped) — all 3 scoped items element-exact; no mismatching element

### 1. FlushEntries 00c67aa0 — capped-count tail window — PASS

Canon (ledger-G294 trace, element order): `IF count>0; IF count>=3000 count=3000;
num = min(count, DAT_011afe7c); start = count − num; sink RemoveEntities(&entries[start], num);
FOR i in [start, capped) clearFlag20 + removeReference + entries[i]=0; count = start.`
Fixed port `GamebryoPendingAdds::flush_removals` (world_core.rs, HEAD):
- `count = len; if count >= 3000 { count = 3000; pending_removals.truncate(count); }` —
  truncation to the cap happens FIRST, before any window arithmetic, exactly as canon.
  Entries beyond index 3000 are dropped by the truncate and can never be flushed or retained.
- `take = count.min(removal_available_count)` = canon `num = min(capped, budget)`;
  `start = count − take` — computed from the CAPPED count, not the full length (the pre-fix bug).
- `drain(start..)` on the truncated list flushes exactly entries[start..capped]; the flag-clear
  loop (`flags &= !WRAPPER_FLAG_PENDING`, i.e. clearFlag20 / 0x20) runs over exactly the flushed
  set = canon's [start, capped) loop; after the drain the remaining list length is `start`,
  matching canon's `m_iNumberOfEntries = start`.
- Worked cases: len 4000 / unlimited budget → truncate 3000, take 3000, start 0, flush all 3000,
  remainder 0 (canon identical; pre-fix port wrongly flushed the last 3000 and kept the first
  1000). len 4000 / budget 2 → start 2998, flush entries[2998..3000], remainder 2998 (canon
  identical). No underflow possible: take = min(count, budget) ≤ count.
- Unchanged at len ≤ 3000: when len < 3000 the truncate branch is not entered and count = len,
  so start = len − take is arithmetically the pre-fix formula; at len = 3000 truncate(3000) is a
  no-op and count = len again. The existing unit test (len 3 / budget 2 → flush [6,7], remainder
  1, flag kept on the remainder entry) exercises this range and its expectations still hold by
  construction. The sibling `process_pending_adds` was NOT touched by the fix diff (confirmed).

### 2. RemoveEntities 00906d80 — batch-path deallocation — PASS

Canon (ledger-G294 trace): the second per-entity loop runs the registry/island removal helpers,
frees agents (agents=0, agentCount=0), then `IF(e2->memSizeAndFlags == 0)
e2->deallocateInternalArrays()`, then the final per-entity call — the deallocation is INSIDE the
per-entity loop, gated on memSizeAndFlags == 0.
Fixed port `WorldCore::remove_entities_direct` (world_core.rs, HEAD): the per-entity loop now
reads `if let Some(record) = self.remove_entity_from_registries(*entity) { if
record.memory_size_and_flags == 0 { self.deallocation_callback_count += 1; } }` — the record is
the one returned by that entity's own registry/island removal, the check is per-entity inside
the loop (not before/after the batch), and the condition is exactly `== 0`. This is the same
condition, recording target (`deallocation_callback_count`) and per-entity position as the
port's single-entity path (`remove_entity_direct`: registries removal, then the identical
`memory_size_and_flags == 0` check on the returned record) and consistent with the phantom
batch path (`remove_phantoms_direct`: same field, same `== 0` gate, same counter). The
not-present case (None record → no increment) follows the same Option-guarded modelling the
already-audited single path uses. Surrounding batch elements unchanged by the diff (len<1
early-out, type-7 queueing, shape-gated handle count in its own preceding loop, lock−− +
unlock-execute) — all PASS in the original audit and untouched here.

### 3. Compile fixes — no semantic change — PASS

a. ListenerKind Hash derive (world_core.rs:539): the derive line gains only `Hash` alongside
   the pre-existing `Clone, Copy, PartialEq, Eq, Debug`. ListenerKind is a fieldless enum of
   13 unit variants used as the `HashMap<ListenerKind, Vec<…>>` key at world_core.rs:822;
   a derived Hash on a fieldless enum hashes the discriminant only — no variant, ordering,
   value or behaviour change; it supplies exactly the Hash bound the 10× E0599 required.
b. Unit<Quaternion> pass-through (rapier/world.rs:172, SetEntityPosition reflection arm):
   `*rb.position().rotation` → `rb.position().rotation`. `rb.position()` is the rigid body's
   isometry; its `rotation` field is a unit quaternion (Copy), and
   `nalgebra::Isometry3::from_parts(Translation3, …)` expects exactly that unit type (the
   neighbouring `set_rigid_body_transform` passes a `UnitQuaternion` to the same constructor).
   Dropping the deref passes the existing rotation component unchanged — no conversion,
   renormalization or new rotation value is introduced — while the translation is still built
   solely from `position[0..3]` and `rb.set_position(iso, true)` is unchanged. Rotation is
   preserved exactly; position-only semantics kept, matching the canon 0090ce30 element the
   original audit already confirmed.

### Naming check on the fix diff

Added lines of 1f0d843 use only pre-existing port names (`memory_size_and_flags`,
`deallocation_callback_count`, `truncate`, `rotation`, `Hash`) — grep of all added lines for
FUN_/DAT_/Cls_/param_/unk_/GlobalObject patterns = ZERO decompiler identifiers.

## Scope / disposition

- This re-audit covers ONLY the 3 scoped items above; the rest of the original
  S2-V-HKPWORLD re-audit stands as recorded.
- NO builds/tests were run in this lane (NEW PROTOCOL: VM re-audit lanes run none). The
  scoped element verdict is PASS; the hkpworld rows' final flip still requires the scoped
  PC build/test pass for fo3_physics on the 1f0d843 stack (the 11 compile errors are
  addressed by construction per item 3, but compile/test success is not claimed here —
  it was not exercised by this lane).
