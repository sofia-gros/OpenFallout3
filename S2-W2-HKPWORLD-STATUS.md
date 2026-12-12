# S2-W2-HKPWORLD lane status

Worktree: A:\Project\openfo3-s2-w18 (branch port/s2-w18) @ 2413b32, clean at start.
Machine: VM (editing/static only) + PC file transfer via ssh-pc.sh / scp (inline quoted options). NO builds/tests in this lane.
Canon file: src/havok/physics/dynamics/world/hkpworld.cpp — ledger audit/chunks/ledger-G294.tsv
(hkpworld.cpp rows: 3 divergent + 64 missing + 9 modernization + 3 data-divergent + 3 gap rows
00c67aa0 / bhkWorld::StepSimulation / 00c6d3f0; assignment header counts 3 divergent / 66 missing).

## Canon sources read
- Ledger G294 element traces for all 92 hkpworld.cpp rows (scratch: step2-scratch-hkpworld/ledger-hkpworld.tsv).
- f3_decomp src/havok/physics/dynamics/world/hkpworld.cpp: addEntity view (lock/queue/UID/SetFlagBits
  order), unlockAndAttemptToExecutePendingOperations, ExecutePendingOperations (queue flush entry),
  fixed-island append body + its descriptive comment, bhkWorld::StepSimulation body.
- f3_decomp src/f3staging/f3blk_00900000_o2.cpp world-info ctor (@f3 0x0090a9b0): gravity
  (0,-9.8,0,0) Y-up m/s^2 and ALL solver/deactivation/island defaults (solverTau 0.6, solverDamp 1.0,
  solverIterations 4, solverMicrosteps 1, collisionTolerance 0.1, snap 0.524/0.698, toiPen 0.02,
  deactivationReferenceDistance 0.01, solverDeactivationClass 20, minDesiredIslandSize 64,
  broadPhaseQuerySize 0x400, toiEventQueue 250, expectedMaxLinVel 200, expectedMinPsiDt 0.033333335,
  world bounds +/-500, contactPointGeneration 2, frameMarkerPsiSnap 0.0001, maxConstraintViolation FLT_MAX).
  => port gravity (0,0,-700) IS the canon-derived conversion (9.8 / 0.014 m-per-unit, Y-up -> Z-up);
  the -980 in fo3_viewer is the outlier (viewer/SLOPE-lane side, NOT edited here).

## Scope decision (assignment: gameplay-visible surface only)
IMPLEMENT (new fo3_physics::world_core layer + wiring in rapier/world.rs):
pending-op queue with canon type codes 2,7,8,9,0xb,0xD,0xe,0xf,0x10,0x12,0x13,0x16,0x18,20 + add-entity op;
critical-op lock counts (world + phantom) and unlock-execution rule; add/remove entity & batch semantics
(UID assignment, SetFlagBits quality flags, listener notify, swap-remove); position-only set-position
(op 0x18 when locked); phantom add/remove/batch/update + overlap sync (filter-gated, type-2 mirror);
listener registries with lock-protected swap-remove and notify loops; physics-system add/remove bulk-vs-
per-entry dispatch; Gamebryo pending-add wrapper (batch depth, flag bits 0x30/0x20, flush threshold 3000)
+ FlushEntries (cap 3000, tail-window sink removal, flag-0x20 clear); fixed-island append; shape-set
collection (unwrap >= 0x17, exclude 0x16); hinge constraint stream read/write + debug-string append
(rad-to-deg 57.2957763671875); world settings data (Cinfo defaults); step ordering (flush pending adds ->
execute pending ops -> simulate -> flush removals).
SUBSTRATE on re-read (evidence in final report, not silently skipped): solver/broadphase/dispatcher
interior mechanics inside the implemented entries (agent pair diffing, constraint-block sweep stride 512,
island union-find internals), multithread job loop of StepSimulation, TLS rdtsc timer marks, refcounting.

## Work log
- 23:44 read brief template + RULES; located ledger G294; extracted 92 hkpworld.cpp rows.
- 23:50 read all ledger traces; read port fo3_physics (world.rs/lib.rs/mod.rs) from w18.
- 23:55 verified Cinfo ctor defaults + queue-flush/fixed-island bodies in f3_decomp.
- 00:0x drafted world_core.rs (~2,800 lines incl. 10 unit tests), wired rapier/world.rs
  (core field, executed-op reflection, step ordering, set_entity_position), lib.rs exports.
- COMMITTED on w18 (branch port/s2-w18): 99f6254. NO builds/tests run (coordinator queue).

## Row disposition (hkpworld.cpp, ledger G294)
IMPLEMENTED (gameplay-visible surface), by VA:
- 3 divergent fixed: 009027a0 addEntity (lock-check + queued add returning None, bounding-volume
  zeroing fields, UID ++lastEntityUid, SetFlagBits(m_2c5/m_2c6/m_2c7 analogues), lock/block
  juggling, NotifyEntityAdded, unlock-execute), 00906d80 RemoveEntities (len<1 early return,
  queued type 7, shape-gated handle count, per-entity registry/island removal, unlock-execute),
  0090ce30 set entity position (position-only; queued type 0x18 carrying xyz only when locked;
  new RapierPhysicsWorld::set_entity_position; the old set_rigid_body_transform remains as a
  port-only animation helper and is NOT the canon path).
- Missing implemented: 00401e20 max_float; 008d5db0 ClearIndexedValues (cap 200, mask 0xef,
  0x0e-entry fallback); 008d5fe0 Gamebryo add wrapper (batch depth, flags 0x30/0x20, flush 3000);
  00902180 SetFlagBits formula; 009021f0 SyncOverlap; 00902740 DispatchOp (type 0x16);
  009028d0 remove action (type 0x0e, swap-remove, memSizeAndFlags==0 dealloc callback);
  00903290 AddBodiesToSystem; 00903360 CollectShapes; 009033c0 system activation;
  009033f0 shape-set collection; 00903460 InvokeOnAllOwners; 009034c0 action collection;
  00903550 phantom enumeration excl. 6 border phantoms; 009037f0 single-entity removal (type 2,
  memSizeAndFlags==0 dealloc callback); 009038e0 fixed-island append (mode byte 7 branches);
  00903980 add phantom (type 0x0d); 00904470 AddPhysicsSystem; 00906090 UpdatePhantom (type 0x13);
  009062d0 entity collision refresh (type 0x12, filter+quality gating, agent reset (flags&~2)|1);
  00907120 add action (island registration + cross-island collision re-enable + FireActionAdded);
  009072a0 remove action immediate (dirty-island marking, 0xffff sentinel);
  00907570 phantom batch add (type 0x0f); 009078c0 phantom batch remove (type 0x10);
  00907f30 world collision update (type 20; mode 0 entity+phantom sweep, mode!=0 constraint
  sweep with island flag (flags&~2)|1 and back-pop removal); 009082b0 add constraint (type 8,
  type-12 pivot fetch, linked-action registration); 009083a0 constraint create (allocation part
  substrate, add part implemented); 009084b0 DispatchOrQueue (type 0x0b);
  009084e0 add system contents; 00908630 remove system contents; 009090b0 RemoveListener
  (swap-remove); 00909210/00909410/00909470 listener notify loops (3/4/5 args);
  00909330 contact notify loop; 009094d0 transformed point-pair notify; 00909520 pose chain
  (via set_pose_from_input + point-pair notify); 009649c0 pose input setter;
  009088e0/009088f0/00908900/00a705a0/00a73f40/00a73f60/00a73f70 accept-flag writers (*out = 1);
  009022d0/009022e0 simulation time getter; 00902320 simulation parameter setter;
  00943410 data-block ctor (SerializedWorldDataBlock::default, first field zeroed);
  0091c8f0 ReadFromStream / 0091caa0 WriteToStream (0x40 blocks x2, endian condition,
  version gate 0x1d, default float 100.0); 0091cbc0 hinge debug strings (all 10 labels,
  rad-to-deg 57.2957763671875, Motor Active/Inactive);
  00c67aa0 FlushEntries (cap 3000, tail window, flag 0x20 clear);
  bhkWorld::StepSimulation ordering (pending adds -> ProcessConstraints point -> pending-op
  execution -> simulation -> FlushEntries) realised in RapierPhysicsWorld::step;
  00c6d3f0 action entity reassignment (remove action via world + re-add via phantom-entry
  equivalent — realised as remove_action_immediate + add_action composition in core API;
  see unproven note 3).
- Data rows: hkpWorld layout + gravity (settings/gravity now carried by WorldCore; gravity
  default verified from the world-info ctor, decomp f3blk_00900000_o2.cpp @0x0090a9b0:
  (0,-9.8,0,0)); solver/deactivation settings fields (all defaults from the same ctor);
  pending-op type-code table (pending_op_type module, 14 codes).
SUBSTRATE on re-read (evidence; not silently skipped):
- 9 rows already modernization in the ledger (thunks x4, watchdog accessors x2, refcount
  release, scalar-deleting destructor, empty stub) — untouched, per assignment.
- Interior mechanics inside implemented entries: broadphase pair enumeration/diffing,
  dispatcher pair cleanup, agent rebuild/solve calls, constraint-block sweep internals
  (stride 512 memory layout), island union-find connectivity, multithread job loop and
  TLS rdtsc timer marks in StepSimulation, hkArray growth, refcount add/remove calls —
  solver/broadphase/threading substrate; Rapier pipeline performs this role.
- 009029c0 (single null-store into an array slot) and 00908890 (this+8 accessor): pure
  container/accessor substrate, no game-visible computation; the observable array
  operations they serve are implemented in the listener/entity registries.
- 0091c220 (Gamebryo ref-object factory): creates a refcounted Gamebryo object under a
  critical section; object-lifetime substrate, no physics behaviour; no port analogue
  exists by design.
- 006f7750 (conditional virtual call slot 387 with argument 2 on an optional inner
  object): modelled as register_reset_target/notify_simulation_reset counter pair;
  the callee is a Gamebryo-side object outside this file's surface.
- 0073b010, 00902340, 00902350, 009023c0, 009023d0: single tail-call forwarders into
  the simulation object (a different canon file's class; the StepSimulation loop that
  consumes two of them is substrate per above). Not separately implemented; the port's
  pipeline step subsumes the target behaviour.
- 009021e0: single constant store (70) into a Gamebryo wrapper object's first field —
  a wrapper class tag with no computation and no port-side concept; not implemented.
- 00909a60: builds a position from two int arguments via one outside-unit helper and
  applies it scaled via another; neither callee is identifiable from this chunk's
  traces, so no faithful body can be written from the available evidence. Not
  implemented (named precisely here, not skipped silently).
- 0091a520: reverse-order visit over an owner element list with an accumulated int
  result; the element list belongs to a Gamebryo owner class outside this file's
  port surface. Not implemented (named precisely here).
UNPROVEN / modelled (verification lane should scrutinise):
1. SerializedWorldDataBlock.conditional_value typed u16 (canon field width not stated in
   the trace) and SwapBlock modelled as 4-byte word reversal.
2. Hinge debug point strings use "(x, y, z)" formatting; the exact Gamebryo point-string
   format lives in another unit.
3. 00c6d3f0: the trace's re-add call goes through the add-PHANTOM entry with an action
   pointer (decomp view merge); the port exposes the composition (remove via world,
   reassign entity list, add_action) but no single named port function mirrors it.
4. Wrapper 008d5fe0 non-batch path: ledger classifies the callee as the world add-target
   process; the decomp helpers it shares with the removal path are noted — direction
   follows the ledger (assignment spec).
5. Queued UpdatePhantom execution uses current overlap partners as AABB candidates
   (broadphase query is substrate; the live path takes caller-supplied candidates).
6. StepSimulation's ProcessConstraints call point has no port counterpart yet
   (constraint solving is the constraint units' surface); step() marks the position
   in the sequence only.
