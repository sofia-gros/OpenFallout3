# S2-NEXTWAVE-B038-FIN — STATUS: DONE (draft complete, local commit)

- Lane: S2-NEXTWAVE-B038-FIN (finisher for S2-NEXTWAVE-B038-DRAFT).
- Owner pre-authorization per brief; work continued through execution-risk notices on project output. PC use: NONE (VM only).
- Worktree: ~/workspace/openfallout3/vm-drafts/b038, branch nextwave-b038-draft, base da77641.
- Commit: 324f64c (local only, not pushed). 15 files, +3786 lines.
- Modules (all ≤400 lines, registered in lib.rs):
  - fo3_render: b038_lighting30.rs, b038_lighting30_effect.rs
  - fo3_gamebryo_core: b038_time_scale.rs, b038_vertex_streams.rs, b038_small_twins.rs, b038_actor_anim.rs, b038_ragdoll.rs, b038_anim_note.rs
  - fo3_physics: b038_havok_staging.rs, b038_havok_nodes.rs, b038_havok_solver.rs, b038_havok_agents.rs
- Tests: scoped cargo test (flock + CARGO_BUILD_JOBS=2 + private target dir in scratch, deleted after):
  - Full 3-crate run: 1163 passed / 0 failed (fo3_gamebryo_core 1031+1, fo3_physics 49+1+2, fo3_render 79+1, doc 0).
  - After fixing a test-placement defect in b038_havok_nodes.rs (2 tests had landed inside a function body and were silently untestable), fo3_physics re-run: 54 passed / 0 failed. Combined final: 1165 passed / 0 failed.
  - b038-module tests: 36 passed. Warnings in touched b038 files: 0 (pre-existing warnings in other files untouched).
  - Note: cargo is not on PATH in this VM shell; used the direct toolchain binary at ~/workspace/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (rustup shim has no default configured).

## Row table (79 drafted + 1 held)

Legend: 実装 = core computation landed in code; 部分 = core landed + named seams for external calls (vtable/device/world/stream/allocator etc.).

### G008 src/bsshader/lighting30shader.cpp (fo3_render) — 10
| ledger | verdict |
|---|---|
| G008:93 ApplyToGlobalRange | 部分 (112-element range walk; vtable apply = seam) |
| G008:355 ApplyLighting30Packet | 実装 |
| G008:358 UpdateTransformedPosition | 部分 (matrix transform = seam) |
| G008:359 UpdateShaderMatrices | 部分 (matrix build = seam) |
| G008:360 UpdatePositionOffset | 実装 |
| G008:363 UpdateFogPlanes | 実装 |
| G008:364 effect apply | 部分 (color/water/matrix/normalize = seams; branch+count logic landed) |
| G008:376 shadow fog | 部分 (fog fetch = input; copy/clamp logic landed) |
| G008:377 SetLighting | 部分 (branch selection landed; refcount swap inside seam side) |
| G008:379 ApplyLightSource | 実装 |

### G023 src/f3staging/f3blk_00860000_o2.cpp — 10
| ledger | verdict |
|---|---|
| G023:17 format info | 実装 |
| G023:40 time-scale advance | 実装 |
| G023:41 object init | 実装 |
| G023:42 set scale | 実装 |
| G023:43 step timer | 実装 (Sleep = seam) |
| G023:135 normalized u8→f32 | 実装 |
| G023:137 strided u16 | 実装 |
| G023:138 packed u16 | 実装 |
| G023:139 i8→i16 | 実装 |
| G023:140 u8→u16 | 実装 |

### G027 src/f3staging/f3blk_00940000_o2_2.cpp (fo3_physics) — 10
| ledger | verdict |
|---|---|
| G027:34 build bounds | 部分 (element count/build/calc = seams; min/max + stack alloc landed) |
| G027:48 payload init | 部分 (allocator/init = seams) |
| G027:77 geometry create | 部分 (all external calls = seams) |
| G027:78 picker | 部分 (shape pick/finalize = seams; reverse scan + nearest-hit landed) |
| G027:88 spring create | 実装 (world = record vectors) |
| G027:95 shape slot | 部分 (make/set/finish = seams) |
| G027:143 node copy | 部分 (field copies landed; handle/scale/finish = seams) |
| G027:217 task add | 実装 |
| G027:240 dispatch object | 実装 (order recorded) |
| G027:361 disable constraint | 実装 (check/pop/apply = seams, event order landed) |

### G029 src/f3staging/f3blk_009a0000_od.cpp (fo3_physics) — 10
| ledger | verdict |
|---|---|
| G029:2 triangle weld | 部分 (edge-id core landed; snap decision = seam; two-sided sector path seam-side) |
| G029:22 capsule AABB | 実装 (point transform = seam input) |
| G029:29 surface friction 1-plane | 実装 |
| G029:30 surface friction 2-plane | 実装 (sequential fallback reuses 1-plane) |
| G029:55 step motions delta | 部分 (step/clip/deactivation = seams; kind branching + thin-box momentum conversion landed) |
| G029:57 step motions accumulators | 部分 (same seams; per-kind accumulator intake landed) |
| G029:150 BV tree stream agent | 部分 (prepare/memory/sort/process = seams; control flow landed) |
| G029:167 BV tree partners | 部分 (child shape/process = seams; loop landed) |
| G029:186 height field agent | 部分 (sphere transform/collide = inputs; contact-point loop landed) |
| G029:204 list agent | 実装 (hit list + sentinel; process = seam call) |

### G042 src/f3twins/small_*.cpp (fo3_gamebryo_core) — 20
| ledger | verdict |
|---|---|
| G042:69 save4 | 部分 (base/write = seams) |
| G042:126 twin equals | 実装 (field eq = seam) |
| G042:128 save2 A | 部分 (base/write/tail = seams) |
| G042:129 save2 B | 部分 (same shape) |
| G042:161/162/163 flag dispatchers | 実装 (handler = seam) |
| G042:273 code ranges | 実装 |
| G042:287 composite init | 部分 (lookup/init/body = seams) |
| G042:290 ctor with table | 部分 (sub-init = seam) |
| G042:291 build keyed | 部分 (setters/measure = seams; always returns false) |
| G042:292 scroll down | 実装 |
| G042:293 scroll up | 実装 |
| G042:294 float scroll | 実装 |
| G042:299 simple ctor | 実装 |
| G042:300 field copy | 実装 (base copy = seam) |
| G042:301 type chain | 実装 (first/next = seams) |
| G042:302 conditional update | 実装 (probe/measure = seams) |
| G042:322 array scan-remove | 実装 |
| G042:333 triple pair ctor | 実装 |

### G043 src/fallout/ai/actor_o2_nood_variant.cpp — 9 drafted + 1 HELD
| ledger | verdict |
|---|---|
| G043:20 QS transform | 実装 (quat-from-matrix/normalize = seams) |
| G043:22 particle table | 部分 (resolve/resource/material/index = seams; build + all-or-release logic landed) |
| G043:29 blend controller | 部分 (pose/mapping/slerp = seams; elapsed branch + joint loop landed) |
| G043:33 scene owner init | 部分 (share/collision/skeleton/skin/mapper = seams; flow landed) |
| G043:34 node wrapper ctor | 部分 (defaults landed; pair search/scene init/restore = seams) |
| G043:53 controller enable | 部分 (body switch = seam; velocity save + selection loop landed) |
| G043:54 ragdoll update | 部分 (mode switch core landed as event-ordered branches; processors = seams) |
| G043:55 render node add | 部分 (register/root build recorded as events; frame conversion reuses G043:20 shape) |
| G043:57 inverse position vector | 実装 (SIMD shuffle math on [f32;4]; rcp via Newton-corrected reciprocal) |
| G043:56 | HELD (per brief: recorded only, not drafted) |

### G060 src/gamebryo2.2/corelibs/nianimation/bsanimnote.cpp — 10
| ledger | verdict |
|---|---|
| G060:221 Matches | 実装 |
| G060:222 RegisterStreamables | 実装 (children = trait seams; short-circuit landed) |
| G060:223 set from timed text | 実装 |
| G060:224 fade node create | 実装 (allocator = seam) |
| G060:226 LinkObjects | 実装 (loaded-object fetch = seam; refcount++ landed) |
| G060:227 ReadBinaryFields | 部分 (group read = seam; field reads via source seam) |
| G060:228 LoadBinary A44 | 部分 (base = seam) |
| G060:229 child node LoadBinary | 部分 (base/reset = seams; count + alloc flag landed) |
| G060:230 SaveBinary notes | 実装 (base/count/link-id = seams) |
| G060:231 GetViewerStrings | 実装 (base = seam; Time/Type strings landed) |

## Caveats for verification phase
- Draft-first mode: no PASS self-certification. External systems are named seams, per the partial-landing rule.
- Unknown constants from globals (unit scale factors, dedicated color constants, timer names) are passed as parameters, not invented.
- G029:55 switch fall-through (default→character→keyframed) followed the trace text; the thin-box/other kinds not named in the trace use the step-only path.
- G008:93 range length 112 derived from the trace's address bounds (0x1200ec0..0x1201080, i32 elements).
