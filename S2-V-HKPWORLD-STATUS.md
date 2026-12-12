# S2-V-HKPWORLD verification status

Lane: S2-V-HKPWORLD (verification, Step C protocol — independent re-audit first, then scoped build+test; no code fixes).
Target: commit 99f6254 on A:\Project\openfo3-s2-w18 (branch port/s2-w18) — canon file
src/havok/physics/dynamics/world/hkpworld.cpp (ledger G294).
Sources: ledger G294 traces (step2-scratch-hkpworld/ledger-hkpworld.tsv), f3_decomp
hkpworld.cpp + world-info ctor @0x0090a9b0 (f3blk_00900000_o2.cpp), committed files pulled
from the PC worktree (world_core.rs SHA-256 ae3727bd… — byte-identical to the lane's scratch copy).

## Verdict: NOT flipped — re-audit PASS on the great majority, but scoped build FAIL + 2 named element mismatches

### Independent element re-audit

PASS (element-exact vs ledger traces + decomp bodies):
- 009027a0 addEntity: lock-check queues the add and returns None; bounding-volume zeroing
  (position Vec3::ZERO + extra_status [0,0]); UID = ++lastEntityUid; quality via
  compute_collidable_quality_flags with the world flag triple; block=false before UID,
  lock++/queues-blocked=true around island registration; NotifyEntityAdded after
  registration; lock-- then unlock-execute. SetFlagBits formula (00902180) verified
  separately: (code%4)<(state%4) → ~a<<14 else a<<14 on word 1, code<state → ~b<<14 on
  word 2, both merged over &0x3fff — port matches, and its unit test values check out.
- 00906d80 RemoveEntities (core elements): len<1 early-out before any lock work; locked →
  type-7 op; direct path lock++, shape-gated handle count (has_shape counted into
  last_removed_shape_handle_count), per-entity registry/island removal, lock-- +
  unlock-execute.
- 0090ce30 set entity position: position-only (record.position only; Rapier reflection
  preserves the existing rotation); locked → type 0x18 op carrying xyz only;
  RapierPhysicsWorld::set_entity_position is the canon path, the old
  set_rigid_body_transform remains only as a labelled animation helper.
- Pending-op queue: all 14 canon type codes present with canon payloads
  (2, 7, 8, 9, 0xb, 0xD, 0xE, 0xF, 0x10, 0x12, 0x13, 0x16, 0x18, 20) plus the add-entity /
  add-action ops (no code in this unit's table, correctly None). Critical-op lock counts
  are separate (world + phantom); phantom add/remove/batch queue on the SUM
  (lock+phantomLock, types 0xD/0xF/0x10), entity add/remove and UpdatePhantom (0x13) on
  the world count only — all matching the canon traces. Unlock-execution rule:
  lock==0 && !block → execute pending; handler queue executed only when
  pending_operation_queue_count == 1 — matches the StepSimulation decomp body
  (FUN_00c91120 / FUN_00c91140 under the same conditions).
- SyncOverlap (009021f0): filter-gated add/remove with type-2 mirroring on BOTH the
  enabled and disabled branches — exact. UpdatePhantom (00906090): lock=1 assignment,
  self-excluded candidate sweep via caller-supplied AABB candidates (broadphase query
  itself substrate), contact-processing branch, unlock-execute — exact, with the lane's
  unproven note 5 honestly stating the queued-execution candidate source.
- Gamebryo pending-add wrapper (008d5fe0): !physics-entity or flags&0x30 → success/no-op;
  batch path sets flag 0x20 BEFORE the >=3000 flush check, flush takes all pending, then
  push — canon order exact; non-batch returns Direct for the caller (lane unproven note 4
  disclosed). ClearIndexedValues (008d5db0): cap >=200 → 200, batch-add all, sub-object
  present → flags &= 0xef, absent → phantom-removal entry, list cleared — exact except the
  per-element Gamebryo GC-object call (external-unit object, same class as the modelled
  006f7750; not counted as a mismatch).
- Data rows: WorldSettings defaults verified FIELD BY FIELD against the canon ctor body
  in f3_decomp @0x0090a9b0 — gravity (0,−9.8,0,0), broadPhaseQuerySize 0x400,
  toiEventQueue 250, maximumConstraintViolation 3.40282e38, collisionTolerance 0.1,
  expectedMaxLinVel 200, expectedMinPsiDt 0.033333335, solverTau 0.6, solverDamp 1.0,
  solverIterations 4, solverMicrosteps 1, snap 0.524/0.698, toiPen 0.02, toiRotateNormal
  0.2, deactivationReferenceDistance 0.01, solverDeactivationClass 20, minDesiredIslandSize
  64, bounds ±500, contactPointGeneration 2, frameMarkerPsiSnap 0.0001, midphase sectors 4 /
  Toi task 1 / narrowphase Toi task 2, islands+single-thread-actions+activate-on-transform
  true. Gravity conversion (0,0,−700) = −9.8 / 0.014 with Y-up→Z-up axis mapping — correct.
  Hinge stream block (0x40×2, version gate 0x1d, default float 100.0) and debug strings
  (rad-to-deg 57.2957763671875) present as claimed (lane unproven notes 1–2 stand).
- Step ordering in RapierPhysicsWorld::step: process pending adds → execute pending ops
  (if unlocked) → pipeline step → flush removals — matches bhkWorld::StepSimulation's
  observable order (ProcessConstraints point has no port counterpart, lane unproven note 6,
  disclosed).
- Substrate judgements spot-checked (3): (1) broadphase pair diffing — canon
  removeObjectBatch + dispatcher pair cleanup is genuinely broadphase/dispatcher interior;
  the game-visible part (shape-gated handle count) is kept in the port layer. (2) Island
  union-find — connectivity solving is solver substrate (Rapier IslandManager); the
  game-visible island ledger (fixed-island append mode-7 branches, dirty marking,
  storage indices, 0xffff sentinel) is in the port layer. (3) StepSimulation job loop —
  multithread job loop + TLS rdtsc timer marks are threading substrate; op-queue order,
  lock counts and notifications are all implemented in world_core, NOT delegated. All
  three judgements HOLD.
- Not-implemented rows NOT claimed anywhere: 009029c0, 00908890, 0091c220, 009021e0,
  the tail-call forwarders (0073b010, 00902340/50/c0/d0), 00909a60, 0091a520 are listed
  as substrate/not-implemented in S2-W2-HKPWORLD-STATUS.md and have no port functions;
  006f7750 is disclosed as a modelled counter pair only.
- Naming: zero decompiler identifiers (FUN_/DAT_/Cls_) in world_core.rs and in the
  rapier/world.rs + lib.rs diff (the only grep hits in lib.rs are pre-existing test
  user_data constants in untouched code).

### Element mismatches (2)

1. **00c67aa0 FlushEntries — tail window computed from the wrong base when the removal
   list exceeds the cap.** Canon (ledger trace AND decomp body read directly):
   m_iNumberOfEntries is first truncated to 3000, then num = min(capped count,
   DAT_011afe7c), start = capped_count − num, entries[start..capped_count] are flushed
   (sink RemoveEntities + clearFlag20), remaining count = start; entries beyond index
   3000 are dropped by the truncation. Port flush_removals computes
   start = pending_removals.len() − take (full length, not the capped count), so for
   len > 3000 it flushes a different window and keeps a different remainder
   (e.g. len 4000, unlimited budget: canon leaves 0 and drops the tail silently; port
   flushes the last 3000 and leaves the first 1000). For len ≤ 3000 the two are
   identical, and the port's own unit test only exercises that range. The sibling
   process_pending_adds shares the pattern but its list cannot exceed 3000 through the
   wrapper (flush-before-push at >=3000), so it is canon-identical in all reachable
   states; only flush_removals is affected (queue_removal has no cap).
2. **00906d80 RemoveEntities — per-entity deallocation step missing in the batch path.**
   Canon's per-entity loop calls deallocateInternalArrays when memSizeAndFlags == 0.
   The port's single-entity removal and phantom batch removal both record this
   (deallocation_callback_count), but remove_entities_direct removes via
   remove_entity_from_registries, which never performs/records it.

### Scoped build+test (PC, windowless) — FAIL

Disk before build: A: 111.76 GB / C: 32.66 GB free (floor 30 GB each — OK).
CARGO_TARGET_DIR=A:\tmp\s2t-w18 (private), CARGO_BUILD_JOBS=6,
cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- cargo check -p fo3_physics: FAIL, exit 101 — 11 errors:
  1× E0308 at crates/fo3_physics/src/rapier/world.rs:177 (in this lane's new
  SetEntityPosition reflection arm: `*rb.position().rotation` yields Quaternion<f32>,
  Isometry3::from_parts expects Unit<Quaternion<f32>>);
  10× E0599 in world_core.rs listener registry (ListenerKind at world_core.rs:540
  lacks Hash/Eq derives required by the HashMap<ListenerKind, _> key).
- cargo test -p fo3_physics: FAIL, exit 101 — same compile errors, 0 tests ran.

### Disposition

Rows stay 関数があるが中身が違う / 関数がない未実装. A fix lane needs: (1) derive
Hash+Eq (and PartialEq) for ListenerKind; (2) fix the E0308 in the SetEntityPosition
reflection arm (pass the Unit quaternion, do not deref it); (3) compute the
FlushEntries tail window from the capped count (truncate the removal list to 3000
first, start = capped − take, remainder = start); (4) record the memSizeAndFlags==0
deallocation in remove_entities_direct's per-entity loop. Then an S2-V-HKPWORLD
re-run (re-audit scoped to the 2 rows + full build/test). S2-V-HKPWORLD done;
verification slot released.
