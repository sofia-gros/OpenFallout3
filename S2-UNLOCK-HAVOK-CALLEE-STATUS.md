# S2-UNLOCK-HAVOK-CALLEE — STATUS

Lane: S2-UNLOCK-HAVOK-CALLEE (VM implementation only; NO PC work).
Clone: ~/workspace/openfallout3/step2-scratch-unlock-havok-callee/work
(local clone of vm-drafts/BASE @ da77641), branch `unlock-havok-callee`,
identity sofia-gros <sofiagros4@gmail.com>. Local commits only (BASE has no origin).
Cargo: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR in step2-scratch-unlock-havok-callee/, toolchain
~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin.

## Execution-risk notice (recorded per brief)
- 2026-12-06: an execution-risk flag was raised on the `git clone --local`
  result for the VM-local clone of the project's own vm-drafts/BASE. The
  owner's standing pre-authorization (brief; owner go-ahead 2026-12-06
  11:48 JST) covers git/build/test on this project's worktrees; work
  continues under it. (Same notice/pattern as the B002 lane.)

## TARGET SET (fixed 2026-12-06 from HOLD-UNLOCK census + B002/B005 draft STATUS hold tables, BEFORE coding)

Root cause (census cause #3, Havok subset, ≈45 rows): held caller rows in
B002/B005 are thin wrappers/callers whose own traces are known, but the
shared Havok core callees they call have no faithful model. This lane models
the callees whose canon bodies are fully present in f3_decomp (staging
units, F3-addressed, community-match verified), then implements the caller
rows that those callees — and only those — were blocking.

### Callee families to model (canon source located for every body)

F1. AABB sweep / uint32 conversion utilities (staging f3blk_00960000_o2_2.cpp,
    f3blk_00920000_od.cpp):
    - swept-transform approximation at time t (rotation quaternion lerp +
      normalize, translation lerp, centre-of-mass shift subtraction)
    - offset-AABB input initialisation (inverse end transform, start
      transform, delta-angle banding: <= pi/8 single transform with
      1/cos-approx translation w; <= pi/4 half-step transform; else
      1.0824f-weighted multi-transform fan; invDeltaTime == 0 -> 0 transforms)
    - offset-AABB sweep (centre/half-size, end-inverse arm, start + fan
      transforms, delta-angle radius cap, union with input box)
    - AABB -> uint32 conversion with clipping (offset add, scale multiply,
      clip to [0, MaxVal], fast float->int truncation) + the with-clip helper
    NOTE: the clip ceiling constant (a named 4-float global in canon) is
    bound by address only in canon; its VALUE is not in the decompiled
    text. It is taken as a named model parameter, NOT invented. (Same
    treatment the B005 lane used for the hkReal-max collector constant.)

F2. List-shape child management (staging f3iso_0097dab0_o2.cpp,
    f3blk_00960000_o2.cpp @0097adb0 / @0097aae0):
    - child-array reserve (capacity = flags & 0x3fffffff; grow to
      max(requested, 2*capacity) when short) — array reallocation itself is
      allocator substrate, modelled as capacity semantics
    - child-array fill from shape list (grow to max(count, 2*capacity);
      per non-null shape: store shape, filter (0 when no filter array),
      reference increment gated on the shape's enabled flag, entry count
      field = total count, entry zero field = 0; null shapes leave the
      entry untouched; then bounds recompute)
    - combined-bounds recompute (per-child local bounds via the shape
      bounds seam at identity transform / zero tolerance; componentwise
      merge with the canon NOT-less / NOT-greater comparisons — NaN
      behaviour differs from a plain min/max and is preserved;
      half extents = (max-min) * 0.5 in double, centre = (min+max) * 0.5
      in double)

### Caller rows this unlocks (target)

| ledger:line | VA | row | unlocked by |
|---|---|---|---|
| ledger-G034.tsv:37 | 0097dab0 | list-shape constructor (reserve 4, fill, recompute, 8 child ids = -1) | F2 (all three callees) |
| ledger-G034.tsv:47 | 009ce380 | agent3 AABB fill over container child shapes | F1 (init/sweep/convert) + child-shape & child-bounds seams |
| ledger-G034.tsv:20 | 0090de30 | shape-phantom AABB (single call: shape bounds at phantom transform, tolerance * 0.5) | shape-bounds seam (the row's own trace is the single call) |

### Caller rows in the Havok-callee cluster NOT targeted (stay held, reasons)

- G034:19 (00907d50 world get-penetrations): own trace known and its
  callees are the shape-bounds seam + broadphase query + collision filter
  + dispatcher function table — implementable against seams in this lane
  IF time permits after the core set; otherwise stays held (dispatcher /
  broadphase are separate subsystems, not core callees modelled here).
- G034:48 (009cfcf0 collection-collection agent3): trace itself is
  abbreviated in the ledger (query/sweep/narrowphase phases summarised);
  needs ledger-trace repair + BV-tree query callees — stays held.
- G034:56 (00a7e7f0 GJK simplex state machine): support-fetch/commit
  helper bodies (00a7e0c0 / 00a7e220 / 00a7e6e0) and the barycentric
  helper (00970190) plus the fallback-direction constant (DAT_010f3380,
  address-bound only) are NOT yet extracted; the state machine's field
  layout is decompiler stand-in fields. Stays held this lane unless the
  helpers extract cleanly.
- G034:57 (00a7f7b0 GJK/EPA driver): depends on G034:56 plus winged-edge
  callees (00a7fc60 / 00a7e290 / 00a7e460 / 00a99740) — stays held.
- B005 Havok-callee holds (G179:21, G194:11, G198:6, G213:2, G252:2,
  G302:44, G317:3, G325:3, G290:10, G300:3, G309:2, G312:14, G313:2):
  their blocking callees are DIFFERENT families (agent-1n machine
  validator/merge, TOI solver, manifold process, simplex motion report,
  union-find/island helpers, MOPP builder, motor quaternion/inertia) —
  none is unlocked by F1/F2. They stay held with their B005 reasons;
  this lane does not claim them. (Census's "≈45" is the whole Havok
  cluster across both bundles; F1/F2 is the AABB/list-shape slice of it.)

## Progress log
- 2026-12-06 12:1x JST: target set fixed (above). Clone created @ da77641.
- 2026-12-06 12:2x JST: F1+F2 callee models and the 3 caller rows written
  (crates/fo3_physics/src/havok_unlock_aabb_util.rs,
  havok_unlock_list_shape.rs, havok_unlock_agent3_aabb.rs,
  havok_unlock_tests.rs; registered in lib.rs). Scoped test run in flight.
- Modelling notes: transform inverse + quaternion->rotation are header
  inlines reduced out of the canon staging packets; modelled by their
  mathematical definitions (noted in the module doc). The uint32 clip
  ceiling stays a named parameter (canon binds it by address only).
  The fast float->int conversion follows the canon note (fld/fistp pair)
  = round-to-nearest-even.

## RESULT (2026-12-06, lane DONE)

### Callees modelled (2 families, all bodies element-level from canon)
- F1 AABB sweep / uint32 conversion (havok_unlock_aabb_util.rs, 389 lines):
  swept-transform approximation at time t; offset-AABB input
  initialisation (all three delta-angle bands incl. the 1.0824 fan);
  offset-AABB sweep; AABB->uint32 conversion with clipping (+ with-clip
  helper). Clip ceiling = named parameter (canon address-bound only).
- F2 List-shape child management (havok_unlock_list_shape.rs, 178 lines):
  child-array reserve; child-array fill (growth rule, per-shape
  filter/reference/count/zero writes, null-shape skip); combined-bounds
  recompute (canon NOT-less/NOT-greater merge comparisons, double-precision
  0.5 scaling for half extents and centre).

### Caller rows unlocked: 3
| ledger:line | VA | implemented as |
|---|---|---|
| ledger-G034.tsv:37 | 0097dab0 | ListShape::new_list_shape |
| ledger-G034.tsv:47 | 009ce380 | agent3_fill_child_aabbs |
| ledger-G034.tsv:20 | 0090de30 | shape_phantom_bounds |

### Rows still held (unchanged reasons, see target-set section)
- G034:19 (get-penetrations): NOT implemented — its blockers are the
  broadphase query + collision filter + dispatcher table subsystems, not
  the F1/F2 callees. Stays held.
- G034:48 (collection-collection agent3): ledger trace abbreviated +
  BV-tree query callees. Stays held.
- G034:56 / G034:57 (GJK state machine / GJK-EPA driver): support
  helper bodies + address-bound fallback constant not extracted. Held.
- All B005 Havok-callee holds (G179:21, G194:11, G198:6, G213:2,
  G252:2, G290:10, G300:3, G302:44, G309:2, G312:14, G313:2, G317:3,
  G325:3): different callee families, NOT unlocked by F1/F2. Held with
  their B005 reasons. (Census "≈45" spans both bundles and many
  families; this lane closed the AABB/list-shape slice: 3 rows.)

### Commits (branch unlock-havok-callee, base da77641, local only)
- 2c9781c — F1 callees + agent3 fill & phantom bounds rows
- 13636fe — F2 callees + list-shape ctor row + unlock tests

### Tests / warnings
- Scoped: `cargo test -p fo3_physics --lib` under flock (CARGO_BUILD_JOBS=2,
  private target dir): **52 passed / 0 failed** (12 new unlock tests +
  40 pre-existing, no regressions). One test expectation was initially
  mis-hand-computed by this lane (sweep start-pose case) and corrected
  against the canon trace — the implementation matched canon.
- Warnings on touched files: **0** (`cargo check -p fo3_physics
  --all-targets`, grep havok_unlock = 0 hits).
- No decompiler identifiers in new code/comments (grep = 0 hits).
  All new files ≤400 lines, Japanese doc comments.
- Note: one STATUS write hit a transient "Disk quota exceeded" (os error
  122) at 12:3x JST; a retry seconds later succeeded (44G free on the
  filesystem). Recorded for transparency; no work lost.
