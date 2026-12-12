# S2-W2-ANIMCTL status
Started 2026-12-04 23:44 JST. Worktree A:\Project\openfo3-s2-w21 (port/s2-w21 @ 2413b32).

COMPLETE 2026-12-05 — local commit 7df12b1 (3 files, +2880), tree clean, no push.
- crates/fo3_render/src/geom_morpher.rs (new): nigeommorphercontroller.cpp
  divergent 1 (UpdateMorphWeights: canon skip-on-failed-interpolator-update,
  +/-0.001 blend threshold, region-data mode, scaled-time evaluation,
  visible-only dirty flag) + missing 35 (target index by handle/C-string,
  SetTarget, interpolator get/set/create, key time range, geometry bound,
  IsEqual, CopyMemberData/CreateClone, save/link/load stream paths,
  GetMorphVertices, morph update request apply, color interpolator key
  accessors x5, 5-point quadrature integration, RTTI derived-from walk,
  class object getter, zero-init pair, offset field accessor, dtor forms).
- crates/fo3_render/src/controller_manager.rs (new): nicontrollermanager.cpp
  divergent 1 (NiControllerManager::Update: flag bit 3 gate, playing-set
  swap-remove on inactive) + missing 35 (ctor/factory, attach sequence,
  temp blend sequence, clone/process-clone, link x2, IsEqual, register-all,
  post-load fixup, transition helper + blend-to, transition-destination
  update, sequence-set save, registry find-by-binding-id, object palette
  ctor/dtor/set-scene, string map + control-point hash table ops, runtime
  function-table one-time init, class name/RTTI/class object getters,
  release-registered-object, dtor forms). 3 modernization rows untouched
  (out of scope by rule).
- lib.rs: registered both modules.
Constants from the binary (Fallout3.exe 1.7.0.3 on PC, pattern search):
quadrature points [0.04691008, 0.2307653, 0.5, 0.7692347, 0.9530899],
weights [0.1184634, 0.2393143, 0.2844445, 0.2393143, 0.1184634];
morph blend epsilon pair +0.001 / -0.001.
Unproven (flagged for verification lane): default color value (modeled
0,0,0,0), key-time-range sentinels (modeled +/-f32::MAX), morph setter
forced time (modeled 0.0), palette ctor argument split (scene, hash size),
interpolator-internal Update/key-range bodies (trait seam; concrete
interpolators belong to the interpolator canon files), bounding-sphere
algorithm body (bound canon file), vertex stream build body (geometry
data canon file), temp blend sequence blend body (sequence canon file).
No builds/tests run (coordinator verification queue).
