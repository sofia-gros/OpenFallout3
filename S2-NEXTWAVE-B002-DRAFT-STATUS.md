# S2-NEXTWAVE-B002-DRAFT — STATUS

Lane: S2-NEXTWAVE-B002-DRAFT (VM-only, owner gaming — PC banned).
Bundle B002: 80 work rows over 80 canon files (1 row each), smallest-first queue
(source: step2-scratch-nextwave-prep/queue.tsv + SPEC.md Appendix).
Row identity verified by re-running the prep lane's own queue construction
(build_queue.py logic): exactly 80 queue rows for the 80 files (rows.json in scratch).
All 80 target function bodies extracted from f3_decomp canon (bodies/ in scratch);
helper bodies extracted where file-local (009e93b0, 00817310, 009792a0, 009243a0).

## Execution-risk notice (recorded per brief)
- 2026-12-06: an execution-risk flag was raised on the `git clone --local` result for the
  VM-local clone of the project's own vm-drafts/BASE. The owner's standing pre-authorization
  (brief) covers git/build/test on this project's worktrees; work continues under it.

## Environment
- Clone: ~/workspace/openfallout3/step2-scratch-nextwave-b002/work (local clone of vm-drafts/BASE @ da77641)
- Branch: nextwave-b002-draft; git identity sofia-gros / sofiagros4@gmail.com
- Cargo: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch.

## Classification (from ledger trace + canon body, per row)
IMPLEMENT = computation fully proven by trace+canon (helpers file-local where used);
seams (trait parameters) are used only where the function's own computation is a dispatch
or a stream/reader walk and every callee is a named subsystem entry point.
HOLD = named reason below. Canon identifiers live only in this STATUS / scratch records.

### IMPLEMENT (25)
| VA | canon file | port home | note |
|---|---|---|---|
| 00983070 | f3iso_00983070_o2.cpp | fo3_physics | pair priority comparator, pure |
| 008d2b00 | f3blk_008c0000_od.cpp | fo3_physics | QsTransform apply: scale, rotate, translate |
| 008d3290 | f3blk_008c0000_o2_2.cpp | fo3_physics | quaternion multiply |
| 009604c0 | f3blk_00960000_od_2.cpp | — | MOVED TO HOLD: rotation-matrix -> quaternion conversion callee body is not present anywhere in canon (searched all staging units + ledgers) |
| 00a6b1f0 | f3blk_00a60000_o2_3.cpp | fo3_physics | display-plane corner points, pure math |
| 009e97e0 | f3blk_009e0000_od_4.cpp | fo3_physics | OBB volume via file-local helper 009e93b0 |
| 00a559f0 | f3iso_00a559f0_od.cpp | fo3_physics | triangle vertex welding, pure |
| 009a24d0 | f3iso_009a24d0_od.cpp | fo3_physics | closest point on segment, pure |
| 00979390 | f3iso_00979390_o2.cpp | fo3_physics | vector-array epsilon equality; helper 009792a0 = \|a-b\|<=0.001 all components (body in f3blk_00960000_od.cpp) |
| 00a55490 | f3blk_00a40000_o2_4.cpp | fo3_physics | KDOP extents from collision spheres |
| 00986650 | f3iso_00986650_o2.cpp | fo3_physics | constraint-instance field init; priority = min of entity priorities |
| 0098b4c0 | f3iso_0098b4c0_o2.cpp | fo3_physics | entity field init (all values literal in canon init list) |
| 00931ad0 | f3iso_00931ad0_o2.cpp | fo3_physics | CdBody field init; broadphase handle owner = self |
| 00a54650 | f3blk_00a40000_o2_2.cpp | fo3_physics | stand-in parameter block init; float constants read from the binary itself: 0.5 / 0.2 (bits 0x3e4ccccd) / 0.05 (bits 0x3d4ccccd) |
| 007c4480 | f3iso_007c4480_o2.cpp | fo3_gamebryo_core | stand-in spawned-object init: base(value), field 0x04 = 0x3d, fields 0x140/0x144 = 0 |
| 00880240 | f3blk_00880000_o2.cpp | fo3_gamebryo_core | vertex component conversion (u16 -> u8, memset pad) |
| 00817a50 | f3blk_00800000_o2_2.cpp | fo3_gamebryo_core | point/box squared distance via file-local core 00817310 |
| 00833470 | f3iso_00833470_o2.cpp | fo3_gamebryo_core | dynamic-effect stream load: version gate + head-prepend list build (stream seam) |
| 006f70e0 | f3iso_006f70e0_o2.cpp | fo3_combat | actor talking check: flag, else process talking callback |
| 006f73e0 | f3blk_006e0000_o2_4.cpp | fo3_combat | form flag predicate: gate bit 12, per-index bits of field 0x22 |
| 006d1c50 | f3blk_006c0000_o2_7.cpp | fo3_save | SaveGlobalData type dispatch (handler seam), log string on unknown |
| 006d1320 | f3blk_006c0000_o2_5.cpp | fo3_save | FinishLoadGlobalData type dispatch (handler seam) |
| 006d2250 | f3blk_006c0000_o2_4.cpp | fo3_save | RevertGlobalData type dispatch (handler seam) |
| 004a3cc0 | f3iso_004a3cc0_od.cpp | fo3_esm | object chunk-load dispatch over TESFile seam (handler seam) |
| 0051ed10 | f3iso_0051ed10_o2.cpp | fo3_script | script command: print "Bye.", set quit-requested, return true |
| 00baea20 | f3blk_00ba0000_o2_3.cpp | fo3_render | lighting-info token parser (reader seam), malformed -> error |

### HOLD (55) — named reasons
| VA | reason |
|---|---|
| 00962850 | EXPECTED HOLD (SPEC §7.5): scalar deleting destructor; core destructor of the ragdoll instance class is itself unimplemented |
| 00683980 | menu button handler: dozens of unmodelled menu/tile/setting callees |
| 006875c0 | stats-menu value update: unmodelled tile/player-value callees throughout |
| 0068ec30 | menu record-tile builder: unmodelled tile factory/accessor callees |
| 00640b80 | menu option-list filler: unmodelled tile callees + list append |
| 00bee440 | UI tile animation tick: unmodelled tile/property callees, tick source is the OS tick count |
| 00403230 | variadic forwarder into an unmodelled CRT-style varargs core; C varargs forwarding has no faithful port form |
| 00548740 | single call into the global heap manager's sized-deallocate entry, which is itself unmodelled; nothing else in the body |
| 0076dbf0 | owner unidentified (stand-in); body is one unmodelled handle-release callee |
| 006d3130 | decoded-record copy: two unmodelled resolver callees carry the record identity fields |
| 006d3530 | global-data value reader: per-type size table values not in canon; five unmodelled raw->value conversion callees |
| 00555620 | NPC saved-record check: three unmodelled TESFile callees + unproven global compare value |
| 0090de30 | shape-phantom AABB: body is a single call to the shape's own unmodelled getAabb |
| 008ea270 | motion apply: unmodelled frame-rotation helper and proxy callees |
| 0091ba60 | ragdoll constraint-data init: bridge-atom initializer callee unmodelled |
| 00a6f510 | body is a placement construction via the bridge-atom constructor, itself unmodelled |
| 0097dab0 | list-shape init: child-reserve/add/finalize callees unmodelled |
| 009214d0 | character-proxy integrate: body is a single call to the unmodelled core integrate |
| 00bd2d40 | audio play-with-callback: body is a single call to the unmodelled audio-play core |
| 00bd2e40 | audio play-at-position: body is a single call to the unmodelled audio-play core |
| 00925920 | frame transform compose: unmodelled translation/rotation provider callees + rotation conversion callee |
| 00723d70 | factory switch constructing five unidentified, unmodelled classes |
| 007ab5e0 | factory switch constructing thirteen unidentified, unmodelled task classes |
| 004f9a10 | saver factory constructing eight unidentified stand-in layout classes |
| 008fb4e0 | resource object factory: resource-info lookup and constructed class both unmodelled |
| 008f9170 | owner unidentified (stand-in); body runs two vtable callees (slots 35/47) |
| 006fafc0 | owner unidentified (stand-in); state-query callees unmodelled |
| 007edb10 | owner unidentified (stand-in); list purge over unmodelled item callees and globals |
| 00772370 | owner unidentified (stand-in); form-collection counting over unmodelled entry lists |
| 008e91c0 | host/proxy entity reassignment: every callee unmodelled |
| 009154b0 | blend-controller setup: start/end range tables (32 entries x2) not in canon; controller callees unmodelled |
| 00955ac0 | pose constraint propagation: pre-pass callee and flag storage layout unproven |
| 0095af90 | constraint enable: monitor-stream + unmodelled modifier-apply callee + runtime reset via unmodelled runtime-info callee |
| 0096bca0 | character-controller step: owner stand-in, shape/flag/step callees unmodelled |
| 0097a150 | constraint-instance clone: construction + data-clone callees unmodelled |
| 00998850 | paged atom allocator: thread-memory allocator and array-grow callees unmodelled |
| 00907d50 | world get-penetrations: broadphase query + dispatcher function-pointer callees unmodelled |
| 00918e70 | ray caster: world ray-cast callee unmodelled (both passes) |
| 00994580 | axis-sweep node removal: owner stand-in; sort/remove helper callees unmodelled |
| 00996cf0 | axis-sweep re-sort: owner stand-in; thread-memory allocator + quicksort callee unmodelled |
| 00996140 | 3-axis-sweep construction: shift/reserve/append/convert helper callees unmodelled |
| 009ce380 | agent3 AABB fill: shape-container child-shape and AABB conversion callees unmodelled |
| 009cfcf0 | collection-collection agent process: dispatcher/shape callees unmodelled throughout |
| 009fccc0 | constraint-atom solver query: whole atom interpreter; per-atom solver callees unmodelled |
| 00a02bf0 | ragdoll desired-pose propagation: work scale assigned from a runtime-initialized global whose value the binary file does not carry (BSS); not element-provable |
| 00a256c0 | job-queue dynamics-job spawner: job construction/spawn callees unmodelled throughout |
| 00a7e7f0 | GJK simplex state machine: shape support-mapping callees are the computation and are unmodelled |
| 00a7f7b0 | GJK/EPA multi-shape driver: util/winged-edge callees unmodelled throughout |
| 008ecb40 | aim-controller update: position-source callee unmodelled; most field roles unproven |
| 007e3780 | heading computation: actor/path callees unmodelled throughout |
| 00ad1250 | particle-system data pool add: pool Add callee semantics unmodelled |
| 00b9be60 | complete zlib inflate state machine (24K canon body): faithful element-level draft needs its own dedicated lane; not faked here |
| 00bbc5b0 | frond guide LOD build: guide-random stream and guide-order comparator callees unmodelled (their values decide the output) |

## Result (2026-12-06, lane DONE)
- **Implemented: 25 rows. Held: 55 rows** (each with a named reason above; includes the
  expected hold 00962850 and 009604c0, moved to hold because the rotation->quaternion
  conversion callee's body exists nowhere in canon).
- Commits on branch nextwave-b002-draft (VM clone of vm-drafts/BASE @ da77641):
  - 6aafb38 — fo3_physics: Havok vector math, geometry utils, state init (13 rows)
  - b86bd2c — fo3_gamebryo_core: vertex conversion, box distance, dynamic-effect load, spawned object (4 rows)
  - fd6c39c — fo3_combat: actor talking + form-flag predicates (2 rows)
  - 8175f72 — fo3_save: global-data save/finish-load/revert dispatchers (3 rows)
  - 3083358 — fo3_esm: object chunk-load dispatcher (1 row)
  - 2d3b2c4 — fo3_script quit command + fo3_render lighting-info parser (2 rows)
- Tests (VM, flock + CARGO_BUILD_JOBS=2, private target dir, scoped to touched crates):
  38 new tests, all passing. Full lib suites of the six touched crates:
  fo3_physics 57, fo3_gamebryo_core 1022, plus fo3_combat/fo3_save/fo3_esm/fo3_script/fo3_render
  in a combined run of 1673 passed / 0 failed.
  Two test expectations were initially mis-hand-computed by this lane (segment closest
  point branch order; box-distance permuted case) and corrected against the canon
  formulas — the implementations matched canon in both cases; the corrected tests carry
  the hand-derived literals.
- Warnings: zero warnings attributable to the new/touched files (cargo check over all
  seven touched crates, greped by file name). Pre-existing warnings in fo3_esm (2) and
  elsewhere are untouched baseline.
- No decompiler identifiers in new code/comments (grep over all 12 new files: 0 hits).
- House rules in work/AGENTS.md (Japanese doc comments, 400-line file limit) are
  followed for all new files.
- Scratch (rows.json, extracted canon bodies, helper bodies, queue extraction script):
  ~/workspace/openfallout3/step2-scratch-nextwave-b002/
