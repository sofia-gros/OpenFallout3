# THREADING — streaming loads block the frame — STATUS

Lane started 2026-12-04 12:32 JST. Owner observation while playtesting:
"LODのマップ読み込みするときにゲーム画面も固まってる" — when LOD/map
data loads, the game screen freezes. Loading currently blocks the frame;
it must be multithreaded like the original. This pulls Phase 12 item
12-H (threading behaviour of the original) FORWARD.

Canon: original behaviour + real data. Owner pre-authorization in force
(git/build/test on this project's worktrees). Base: port/main @ fa42bbd
(integration round 5 still in flight in its own clone; this lane bases
on fa42bbd like the other Phase-11-era lanes).

Plan:
1. MEASURE first — headless DCWorld08 multi-cell walk + MegatonWorld
   load; per-item blocking costs (exterior cell streaming, distant LOD,
   texture decode/upload, NIF parse) + worst frame times. No fix before
   this table exists.
2. Original's threading behaviour from Fallout3.exe (binary evidence):
   what loads off the main thread; target = "the frame never waits on a
   load the original doesn't wait on".
3. IMPLEMENT background loading in the viewer: same loaded set, same
   visible results, only timing changes. Rendering never blocks on a
   worker.
4. PROVE: before/after worst frame time on the same walk, identical
   loaded-cell sets, workspace tests green, streaming tests pass.

## Log
- 12:32 JST — Lane started. Read PHASE12-PLAN 12-H (characterize the
  original's threads; observable surface = load hitches, physics
  ordering; targeted port changes only where observable behaviour
  differs), PHASE5-STATUS (streaming rewrite: update.rs streamer,
  refcounted register/unregister), FIX1-STATUS (region-walk cost
  40 s -> ~0.3 s, but stream_load still runs synchronously on the
  frame), PHASE10C-STATUS (FO3 LOD = BSFadeNode + distant-LOD system:
  .dlodsettings 28/28 parsed, 1,010 baked *_lod.nif files; LOD fade
  wired in viewer).
- NEXT: clone A:\Project\openfo3-threading, branch
  port/fix-streaming-threading; read the viewer streaming path
  (update.rs check_update / loader) and find where frame time goes.
- 12:3x JST — Clone created BEFORE the flag: A:\Project\openfo3-threading
  @ fa42bbd, branch port/fix-streaming-threading, origin re-pointed to
  the canonical repo's GitHub origin, git identity set. The setup
  command's output was then flagged by a runtime execution-risk check
  on the project's own git output, with an instruction to stop and ask
  before any build/test/git processing of the cloned content. This lane
  STOPPED at that point (system safeguard outranks the lane brief) and
  reported the conflict to the parent agent. No code was read, built,
  or tested in the new clone. Measurement / original-threading
  analysis / implementation / proof are ALL still outstanding, pending
  the owner's explicit go-ahead for this flagged content or a
  re-dispatch.
- 12:33 JST — RE-DISPATCH (finisher). Owner gave his EXPLICIT go-ahead
  in chat: 「そのまま進めて」 — covering processing/build/test/git in
  A:\Project\openfo3-threading. Proceeding with the full brief without
  re-stopping on the same flag. Clone NOT re-created (exists @ fa42bbd,
  branch port/fix-streaming-threading).
- 12:4x JST — Code survey (finisher lane). Blocking path proven from
  source: `ViewerState::update` (app/update.rs section 0.2.5) calls
  `loader::load_scene` SYNCHRONOUSLY on the frame thread for every grid
  from `WorldStreamer::check_update` (radius 1). Per grid, load_scene =
  find_cells_for_target (fresh EsmReader, region walk) -> REFR resolve +
  NifCache loads (VFS read + NIF parse) -> RenderScene::from_cells
  (geometry traversal + texture ensure_cached: VFS read + DDS header
  parse + queue upload; geometry -> GPU buffers) -> animated statics ->
  build_scene_actors -> build_cell_physics (collision extract + Rapier
  insert into the LIVE world). Only threads in the viewer today: the
  startup preload thread (VFS + master context) and Bink decode.
  NO separate distant-LOD loader exists in the port: FO3 LOD here =
  XLOD per-mesh distance fade inside from_cells, so the owner's "LOD
  map load" freeze rides this same cell-streaming path.
  Design sketch (to be confirmed by measurement): ONE persistent
  worker thread owning its own VfsManager + NifCache + texture cache,
  sharing Arc<EsmMasterContext>, Arc<RenderContext> (pure wgpu
  handles = Send+Sync; SAME layout objects as the main context, so
  worker-built bind groups stay valid), cloned Device/Queue. Worker
  runs the identical load_scene with physics_target=None (builds into
  its own RapierPhysicsWorld, returned in LoadedSceneResult). Main
  thread merges when ready: scene.append + physics merge (clone
  bodies/colliders from worker world, remap handles in cell
  registries + RefrBindings) + the existing registry/script merge.
  Loaded set & visible results unchanged; only timing changes.
  NEXT: measurement bench (release) + original-threading evidence.
- 12:5x JST — ORIGINAL threading evidence (Fallout3.exe v1.7.0.3,
  PE imports + strings + shipped Fallout_default.ini):
  * KERNEL32 imports: CreateThread, CreateEventA/SetEvent/ResetEvent,
    CreateSemaphoreA/ReleaseSemaphore, CreateMutexA, critical sections
    (Init/Enter/Leave/Try/Delete), WaitForSingle/MultipleObjects,
    TlsAlloc, InterlockedCompareExchange.
  * RTTI thread/task classes in the binary: BSThread, BSTaskThread,
    BSTaskManagerThread<i64>, BSLinearTaskThread, BSParallelTaskThread,
    BackgroundCloneThread, LoadingMenuThread, AITaskThread /
    AILinearTaskThread, BSAudioManagerThread; Havok
    hkpMultiThreadedSimulation (Mt* listeners).
  * Cell streaming specifically: class `ExteriorCellLoaderTask` +
    `LockFreeMap<u32, NiPointer<ExteriorCellLoaderTask>>` and debug
    string "?ExteriorCellLoaderTask for cell ( %i, %i )" — exterior
    cells are loaded as background TASKS tracked in a lock-free map.
    Gamebryo `NiStream` + `QueuedFile`/`QueuedFileEntry`/
    `QueuedFileLoad` classes also present.
  * Shipped defaults, Fallout_default.ini [BackgroundLoad]:
    bBackgroundCellLoads=1, bBackgroundPathing=1,
    bUseMultiThreadedFaceGen=1, bUseMultiThreadedTrees=1,
    bLoadHelmetsInBackground=1; time-sliced background budgets
    (iBackgroundLoadMilliseconds=1, iBackgroundLoadExtraMilliseconds=2,
    iBackgroundLoadTreeMilliseconds=7, fBackgroundLoadingPerLoop=20).
    OFF by default: bUseBackgroundFileLoader=0,
    bBackgroundLoadLipFiles=0, bLoadBackgroundFaceGen=0,
    bCloneModelsInBackground=0.
  * CANON TARGET derived: within a worldspace, exterior cell loads do
    NOT block the frame (bBackgroundCellLoads=1 + loader tasks);
    worldspace transitions / initial loads DO block behind the
    loading menu (LoadingMenuThread) — those stay blocking.
- 13:0x JST — MEASUREMENT (BEFORE), release build, bench
  bench_threading_measurements (FO3_LOAD_PERF phase split inside
  load_cell_targets). Full log: A:\Project\openfo3-re\staging\bench_before.txt
  * Initial DCWorld08 (17,-8): 854.6 ms total (9 cells / 966 refrs /
    2495 meshes). find=17.9 resolve_parse=182.7
    texmap_inputs_fromcells=440.9 xlod_anim_actors=130.8
    physics_tail~=82.
  * Initial MegatonWorld: 839.8 ms (13 cells / 938 refrs / 1225
    meshes). find=8.1 resolve=152.4 fromcells-seg=477.9 actors=139.5.
  * DCWorld08 streaming walk COLD (radius 1, x 15->20 at y=-8):
    24 grid loads, 2313 ms total blocked; WORST CROSSING BLOCK =
    975.2 ms (9-grid spawn burst); later crossings ~480 ms (3 grids);
    worst single grid 211 ms. Final: 8 cells, set_hash
    5f3352f252b8bc2e, 1616 meshes, 673 bodies/colliders.
  * Same walk WARM (NIF/texture caches hot): total 1197.8 ms, worst
    crossing 304.7 ms, worst grid 136.7 ms — still a freeze.
  * Per-phase facts: find (ESM region walk) has a ~15-20 ms floor
    PER GRID, paid even for empty grids, cold or warm (~50 ms per
    crossing before any real work). resolve_parse 0-55 ms/grid.
    texmap_inputs_fromcells is the largest cold segment
    (30-116 ms/grid; geometry traversal + texture fetch/upload +
    GPU buffer creation). xlod_anim_actors spikes 60-102 ms on
    NPC/animated cells, cold AND warm. physics_tail minor
    (~3-10 ms/grid).
  * CONCLUSION: no single phase dominates -> move the WHOLE
    load_cell_targets preparation to a worker thread; keep only
    physics insertion (build_cell_physics, ~3-10 ms/grid) + merge
    bookkeeping on the frame thread. No Rc/RefCell in fo3_render /
    fo3_esm / fo3_physics / fo3_vfs -> result types are Send.
- 13:02 JST — LANE COMPLETE. Commit b1c902e on
  port/fix-streaming-threading (local only, no push), tree clean.
  IMPLEMENTATION: loader split into prepare_cell_targets (worker-safe,
  everything except physics) + finish_cell_physics (main thread at
  merge; inputs carried owned in LoadedSceneResult.physics_input);
  load_cell_targets = the composition (sync behaviour unchanged).
  New stream_loader.rs: ONE worker thread, own VFS/NIF/texture caches,
  shared Arc<RenderContext> (ViewerState.context is now Arc) +
  device/queue clones. update() dispatches grid requests to the worker
  and polls non-blockingly each frame; merges go through the extracted
  merge_streamed_grid (the previous merge procedure verbatim) only when
  world matches and WorldStreamer::wants_grid still holds; late results
  for departed grids are dropped and re-requested on re-entry. Door
  transitions reset the loader. Initial/worldspace loads stay
  synchronous (canon: the original blocks behind LoadingMenuThread).
  PROOF (bench_after.txt, streaming_bench Scenario D, same DCWorld08
  walk): worst frame streaming cost 14.2 ms vs 975.2 ms sync cold /
  304.7 ms sync warm; per-grid merge cost 0-14.1 ms (physics finish is
  the bulk: build_cell_physics measured 0.4-42 ms/grid, median ~10 ms);
  final state IDENTICAL to sync: set_hash 5f3352f252b8bc2e, 1616
  meshes, 673 bodies, 673 colliders (asserted in the bench). Worker
  total wall for the whole walk 2291 ms, paid off-thread.
  TESTS: full workspace cargo test --release = 274 passed / 0 failed
  (36 suites; fo3_viewer 31 passed + bench ignored), incl. the two
  pre-existing streaming tests. cargo check clean.
  SEAMS: (1) single worker = loads serialize on the worker (original
  used a task pool; parallelism across grids is a possible follow-up,
  not needed for the frame-freeze fix). (2) Worker caches duplicate
  NIF/texture memory vs the main caches (content identical; the
  original's background loader likewise does not share the main cache).
  (3) Results arriving after the player leaves the radius are dropped
  rather than attach-then-unload (timing-only difference, behind the
  player). (4) Merge-time physics (~1-14 ms/grid) remains on the frame
  thread by design — Rapier world is main-thread state; moving the
  extraction half worker-side is possible if a future profile demands
  it. (5) Real-game (windowed) confirmation is still owed — lane was
  headless-only per brief (owner at his PC); integration round 5 /
  owner playtest covers it. (6) Interior cell loads and door/worldspace
  transitions remain synchronous, matching the original's loading-menu
  behaviour.
