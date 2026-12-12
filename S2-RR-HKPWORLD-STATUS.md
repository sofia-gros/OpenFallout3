# S2-RR-HKPWORLD re-review status — per-row re-review after RULE VIOLATION #2

Lane: S2-RR-HKPWORLD (VM, read-only review — no builds, no tests, no code
changes, NO flips; the coordinator applies re-flips from the certified lists
below).

Scope: the 61 HKPWORLD rows flipped wholesale by S2-BATCH-5 (w18 @ 1f0d843,
crate fo3_physics) and reverted to pending by the coordinator under RULE
VIOLATION #2 (rule-guard 2026-12-05 01:19 JST). Canon file:
src/havok/physics/dynamics/world/hkpworld.cpp (ledger G294). These rows touch
physics/collision computation — NOT modernization layer; nothing reclassified.

Records read in full:
- STEP2-STATUS.md, RULE VIOLATION #2 entry (Per-file state) — guard finding
  (5): S2-W2-HKPWORLD's UNPROVEN/modelled notes 1–6 persisted through
  S2-V-HKPWORLD; the flipped set includes 00c6d3f0.
- S2-W2-HKPWORLD-STATUS.md (implementation @ 99f6254; UNPROVEN/modelled
  notes 1–6).
- S2-V-HKPWORLD-STATUS.md (independent element re-audit @ 99f6254: PASS on
  the individually audited items; 2 named element mismatches — 00c67aa0 tail
  window, 00906d80 batch-path deallocation; scoped build FAIL at that commit).
- S2-W2-HKPWORLD-FIX1-STATUS.md (fix commit 1f0d843: the 2 mismatches + 11
  compile errors fixed; canon re-verified against f3_decomp before editing).
- S2-RA-HKPWORLD-R-STATUS.md (scoped re-audit @ 1f0d843: PASS — all 3 scoped
  items element-exact; the rest of the S2-V-HKPWORLD re-audit stands).
- S2-BATCH-5-STATUS.md (build/test evidence at w18 @ 1f0d843 STANDS:
  `cargo check -p fo3_physics` exit 0; `cargo test -p fo3_physics` exit 0,
  14 passed / 0 failed / 0 ignored).

## The 61 flipped rows (enumerated from S2-BATCH-5 + S2-W2-HKPWORLD disposition + ledger G294)

3 divergent (009027a0, 00906d80, 0090ce30) + 52 missing-implemented + 3
data-divergent (ledger VA "-": DATA:hkpWorld layout + gravity field;
DATA:hkpWorld solver/deactivation settings fields; DATA:hkpWorld
pending-operation type codes) + 3 gap rows (00c67aa0, bhkWorld::StepSimulation
[ledger VA "-"], 00c6d3f0) = 61. Cross-check: ledger missing total 67 = 52
implemented + 11 not-implemented/forwarder (never flipped) + modelled
006f7750 (never flipped) + 3 gap rows. ✓

## Gate applied

A row re-flips ONLY if the independent re-audit record (S2-V-HKPWORLD, as
completed by S2-RA-HKPWORLD-R for the two fixed rows) proves EVERY element of
that row, AND the build/test evidence stands (it does — BATCH-5 @ 1f0d843).
Any row carrying an unproven / modelled / disclosed / not-element-proven item
stays pending with the item named. A row the re-audit record never audited
individually — covered only by the implementation lane's own disposition
claim and the verification lane's scope-level "PASS on the great majority"
summary — has no complete per-element proof and stays pending. When in doubt,
pending.

## (a) RE-FLIP list — 9 rows

Every element proven by the independent re-audit record; build/test PASS at
w18 @ 1f0d843 on record (S2-BATCH-5).

1. **009027a0** (divergent, addEntity) — S2-V-HKPWORLD element-exact PASS:
   lock-check queues the add and returns None; bounding-volume zeroing; UID =
   ++lastEntityUid; quality flags via the SetFlagBits formula with the world
   flag triple; block/lock juggling order; NotifyEntityAdded after
   registration; lock-- then unlock-execute.
2. **00906d80** (divergent, RemoveEntities) — S2-V-HKPWORLD PASS on all core
   elements (len<1 early-out before lock work; locked → type-7 op; shape-gated
   handle count; per-entity registry/island removal; lock-- + unlock-execute),
   and its one mismatch (per-entity memSizeAndFlags==0 deallocation missing in
   the batch path) is proven fixed element-exact by S2-RA-HKPWORLD-R item 2
   @ 1f0d843 (same condition, same counter, per-entity inside the loop).
3. **0090ce30** (divergent, set entity position) — S2-V-HKPWORLD element-exact
   PASS: position-only (rotation preserved by the Rapier reflection); locked →
   type 0x18 op carrying xyz only; set_entity_position is the canon path.
   (The compile fix in its reflection arm is proven semantics-free by
   S2-RA-HKPWORLD-R item 3b.)
4. **00902180** (missing, SetFlagBits formula) — S2-V-HKPWORLD verified
   separately, element-exact: (code%4)<(state%4) → ~a<<14 else a<<14 on word 1,
   code<state → ~b<<14 on word 2, merged over &0x3fff; the port's unit-test
   values check out.
5. **009021f0** (missing, SyncOverlap) — S2-V-HKPWORLD: "exact" — filter-gated
   add/remove with type-2 mirroring on BOTH the enabled and disabled branches.
6. **00c67aa0** (gap row, FlushEntries) — S2-V-HKPWORLD mismatch #1 (tail
   window from the wrong base when the removal list exceeds the 3000 cap),
   fixed by FIX1 and proven element-exact by S2-RA-HKPWORLD-R item 1 @
   1f0d843: truncate-to-cap first, start = capped − take, flushed set =
   [start, capped), remainder = start; worked cases len 4000 (unlimited
   budget and budget 2) match canon; len ≤ 3000 unchanged.
7. **DATA:hkpWorld layout + gravity field** (data-divergent, ledger VA "-") —
   S2-V-HKPWORLD: WorldSettings defaults verified FIELD BY FIELD against the
   canon world-info ctor body (f3_decomp @0x0090a9b0), incl. gravity
   (0,−9.8,0,0) and the port conversion (0,0,−700) = −9.8 / 0.014 with
   Y-up→Z-up mapping — correct.
8. **DATA:hkpWorld solver/deactivation settings fields** (data-divergent,
   ledger VA "-") — same field-by-field verification: solverTau 0.6,
   solverDamp 1.0, solverIterations 4, solverMicrosteps 1, collisionTolerance
   0.1, snap 0.524/0.698, toiPen 0.02, toiRotateNormal 0.2,
   deactivationReferenceDistance 0.01, solverDeactivationClass 20,
   minDesiredIslandSize 64, broadPhaseQuerySize 0x400, toiEventQueue 250,
   expectedMaxLinVel 200, expectedMinPsiDt 0.033333335,
   maximumConstraintViolation 3.40282e38, bounds ±500,
   contactPointGeneration 2, frameMarkerPsiSnap 0.0001 — all match the canon
   ctor.
9. **DATA:hkpWorld pending-operation type codes** (data-divergent, ledger VA
   "-") — S2-V-HKPWORLD pending-op queue audit: all 14 canon type codes
   present with canon payloads (2, 7, 8, 9, 0xb, 0xD, 0xE, 0xF, 0x10, 0x12,
   0x13, 0x16, 0x18, 20) plus the code-less add-entity/add-action ops;
   world/phantom lock-count split and the unlock-execution rule match the
   canon traces.

## (b) STAY-PENDING list — 52 rows

### B1. Named unproven / modelled items (9 rows)

1. **008d5fe0** (Gamebryo pending-add wrapper) — S2-W2-HKPWORLD UNPROVEN
   note 4: the non-batch path's callee classification (ledger classifies it as
   the world add-target process; the decomp helpers it shares with the removal
   path are noted, direction follows the ledger only). S2-V-HKPWORLD audits
   the batch path as canon-order exact but expressly discloses note 4 for the
   non-batch path.
2. **008d5db0** (ClearIndexedValues) — S2-V-HKPWORLD: "exact EXCEPT the
   per-element Gamebryo GC-object call" (external-unit object, same class as
   the modelled 006f7750; the verifier did not count it as a mismatch, but
   that element is not element-proven in the record). Under the gate, one
   unproven element keeps the row pending.
3. **00906090** (UpdatePhantom) — S2-W2-HKPWORLD UNPROVEN note 5: queued
   UpdatePhantom execution uses current overlap partners as AABB candidates
   (the broadphase query is substrate; the live path takes caller-supplied
   candidates). S2-V-HKPWORLD audits the direct path exact and expressly
   carries note 5 for the queued-execution candidate source.
4. **00943410** (data-block ctor) — S2-W2-HKPWORLD UNPROVEN note 1:
   SerializedWorldDataBlock.conditional_value typed u16 (canon field width
   not stated in the trace) and SwapBlock modelled as 4-byte word reversal.
   S2-V-HKPWORLD: notes 1–2 stand.
5. **0091c8f0** (ReadFromStream) — UNPROVEN notes 1–2: the SwapBlock
   4-byte-word-reversal model is unproven (note 1).
6. **0091caa0** (WriteToStream) — UNPROVEN notes 1–2: same SwapBlock model.
7. **0091cbc0** (hinge debug strings) — UNPROVEN note 2: the debug point
   strings use "(x, y, z)" formatting; the exact Gamebryo point-string format
   lives in another unit and is not proven. (The rad-to-deg constant
   57.2957763671875 and the 10 labels themselves are audited present.)
8. **00c6d3f0** (gap row, action entity reassignment) — UNPROVEN note 3: the
   trace's re-add call goes through the add-PHANTOM entry with an action
   pointer (decomp view merge); the port exposes only the composition
   (remove_action_immediate + add_action) — no single named port function
   mirrors the canon entry. (The rule-guard named this row explicitly.)
9. **bhkWorld::StepSimulation** (gap row, ledger VA "-") — UNPROVEN note 6:
   the ProcessConstraints call point has no port counterpart (constraint
   solving is the constraint units' surface); step() marks the position in
   the sequence only. S2-V-HKPWORLD audits the remaining observable order
   exact and expressly discloses note 6.

### B2. Not individually element-audited in the independent re-audit record (43 rows)

For each row below, S2-V-HKPWORLD / S2-RA-HKPWORLD-R contain NO per-row
element verdict — only the implementation lane's own disposition claim
(S2-W2-HKPWORLD) and the verification lane's scope-level summary ("re-audit
PASS on the great majority"), which names its audited items individually and
does not include these. No complete per-element proof by the independent
re-audit ⇒ stays pending (a fuller per-row re-audit can clear them later;
nothing here asserts a mismatch).

00401e20 (max_float), 00902740 (DispatchOp, type 0x16), 009028d0 (remove
action, type 0x0e), 00903290 (AddBodiesToSystem), 00903360 (CollectShapes),
009033c0 (system activation), 009033f0 (shape-set collection), 00903460
(InvokeOnAllOwners), 009034c0 (action collection), 00903550 (phantom
enumeration), 009037f0 (single-entity removal, type 2), 009038e0 (fixed-island
append), 00903980 (add phantom, type 0x0d), 00904470 (AddPhysicsSystem),
009062d0 (entity collision refresh, type 0x12), 00907120 (add action),
009072a0 (remove action immediate), 00907570 (phantom batch add, type 0x0f),
009078c0 (phantom batch remove, type 0x10), 00907f30 (world collision update,
type 20), 009082b0 (add constraint, type 8), 009083a0 (constraint create —
additionally: W2 records its allocation part as substrate), 009084b0
(DispatchOrQueue, type 0x0b), 009084e0 (add system contents), 00908630
(remove system contents), 009090b0 (RemoveListener), 00909210 / 00909410 /
00909470 (listener notify loops, 3/4/5 args), 00909330 (contact notify loop),
009094d0 (transformed point-pair notify), 00909520 (pose chain), 009649c0
(pose input setter), 009088e0 / 009088f0 / 00908900 / 00a705a0 / 00a73f40 /
00a73f60 / 00a73f70 (accept-flag writers), 009022d0 / 009022e0 (simulation
time getter), 00902320 (simulation parameter setter).

## (c) Counts

- Flipped set re-reviewed: **61**
- RE-FLIP (every element proven by the independent re-audit record; BATCH-5
  build/test PASS @ 1f0d843 stands): **9**
- STAY PENDING: **52** (9 with named unproven/modelled items + 43 not
  individually element-audited)
- 9 + 52 = 61 ✓. No flips performed by this lane; no totals changed.
