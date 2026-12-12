# S2-NEXTWAVE-B015-DRAFT — STATUS

Lane: draft-only (no RA, no PASS self-certification). Verification is a later phase.
Started: 2026-12-06 13:16 JST. Machine: agent VM only (clone --local, scoped tests under flock).

## Setup (done)
- Scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b015/ (extract_rows.py reuses the
  prep lane's build_queue.py exclusion logic verbatim; rows.json = exactly the 80 queue rows
  of bundle B015 over 20 canon files; traces.txt = ledger element traces for all 80).
- Work clone: ~/workspace/openfallout3/vm-drafts/b015 (git clone --local from vm-drafts/BASE),
  branch nextwave-b015-draft, git identity sofia-gros <sofiagros4@gmail.com> set.
- GEN-CLEAR exclusion check: typefamily.tsv GEN-CLEAR rows overlapping B015 = 0
  (checked both by ledger:line and by VA). No rows excluded on that ground.
- Held rows inside the bundle (queue.tsv held_rows): f025_0.cpp 4, small_11060551_29.cpp 1,
  actor_o2...rtm_variant.cpp 1 — these stay in scope as drafts; "held" is recorded per row.

## Plan
New b015_* modules per target crate (fo3_physics for the Havok block, fo3_gamebryo_core for
the rest), descriptive names + Japanese doc comments, no original identifiers in code/comments.
Partial landings only as "core computation landed + named seams for the rest".
Rows whose trace carries only a declaration (no body) are held with reasons, never stubbed.

## Progress
- [x] extraction (80 rows), GEN-CLEAR check (0), clone + branch
- [ ] modules written
- [ ] scoped cargo tests (flock, CARGO_BUILD_JOBS=2, private target dir, removed after)
- [ ] local commit(s)

## Update 13:31 JST
- Modules written (all ≤400 lines): fo3_physics: b015_havok_raycast, b015_axis_sweep,
  b015_contact_track, b015_listener_dispatch. fo3_gamebryo_core: b015_global_cells,
  b015_forwarders, b015_alloc_layout, b015_pass_list, b015_field_copy, b015_emitter,
  b015_main_misc, b015_load_object, b015_animation_interp, b015_controller_update,
  b015_actor_skeleton, b015_globals_init. Registered in both lib.rs files.
- Scoped cargo test running under flock (cold target dir in scratch).

## Final (2026-12-06)
- Tests: scoped `cargo test -p fo3_physics -p fo3_gamebryo_core b015` under flock,
  CARGO_BUILD_JOBS=2, private target dir in scratch (deleted after the run).
  Result: 48 passed / 0 failed (fo3_gamebryo_core 40, fo3_physics 8).
  Warnings in touched b015_* files: 0 (the remaining warnings are pre-existing
  in geometry.rs / fo3_esm / fo3_physics base files).
  One test expectation was corrected during the run: the axis-sweep trace pairs a
  new node with open query nodes first and with open other nodes only when the new
  node is itself a query node, so the literal expectation was fixed to the trace.
- Commit (local only, branch nextwave-b015-draft in vm-drafts/b015): 062a93b

## Per-row table (80 rows)
Legend: 実装 = full core landed / 部分 = core landed + named seams / 保留 = held with reason.

| VA | file | disposition |
|---|---|---|
| 009841b0 | f3staging/f3blk_00980000_o2_2.cpp | 実装 (vec/mat math full; caster via shape/filter seams) |
| 00988180 | f3staging/f3blk_00980000_o2_2.cpp | 実装 (profiler seam) |
| 00996690 | f3staging/f3blk_00980000_o2_2.cpp | 実装 |
| 00999b70 | f3staging/f3blk_00980000_o2_2.cpp | 部分 (walk core; entry/contact processing seams) |
| 00840c30 | f3twins/f025_0.cpp | 実装 (held row, drafted) |
| 0086a880 | f3twins/f025_0.cpp | 実装 (held row, drafted) |
| 00ad5a60 | f3twins/f025_0.cpp | 実装 (held row, drafted) |
| 00bff1d7 | f3twins/f025_0.cpp | 実装 (held row, drafted) |
| 0061df10 | f3twins/small_11060551_29.cpp | 実装 |
| 006c4470 | f3twins/small_11060551_29.cpp | 実装 |
| 007527c0 | f3twins/small_11060551_29.cpp | 実装 (held row, drafted; delegate seam) |
| 007f3ae0 | f3twins/small_11060551_29.cpp | 実装 (cleanup seams) |
| 006e05f0 | f3twins/small_11060551_03.cpp | 部分 (vtable/init seam; table id not in trace) |
| 006e1480 | f3twins/small_11060551_03.cpp | 部分 (same) |
| 00ab0330 | f3twins/small_11060551_03.cpp | 部分 (same) |
| 00b2b390 | f3twins/small_11060551_03.cpp | 部分 (same) |
| 00824560 | f3twins/small_11060551_30.cpp | 実装 (copy seam) |
| 0082a710 | f3twins/small_11060551_30.cpp | 実装 |
| 008540e0 | f3twins/small_11060551_30.cpp | 部分 (factory seam; created type not in trace) |
| 008604c0 | f3twins/small_11060551_30.cpp | 部分 (factory seam) |
| 0089f150 | f3twins/small_11060551_05.cpp | 実装 (forward seam) |
| 0089f170 | f3twins/small_11060551_05.cpp | 実装 (forward seam) |
| 008a00e0 | f3twins/small_11060551_05.cpp | 実装 (forward seam) |
| 00bca320 | f3twins/small_11060551_05.cpp | 実装 (forward seam) |
| 008db4d0 | f3twins/small_11060552_33.cpp | 実装 |
| 008db4f0 | f3twins/small_11060552_33.cpp | 実装 |
| 008dba50 | f3twins/small_11060552_33.cpp | 実装 |
| 008dbd20 | f3twins/small_11060552_33.cpp | 実装 |
| 00cf6a00 | f3twins/small_11060551_17.cpp | 実装 (handle/exit seams) |
| 00cfff60 | f3twins/small_11060551_17.cpp | 実装 (handle/exit seams) |
| 00d01320 | f3twins/small_11060551_17.cpp | 実装 (apply seam) |
| 00d01d50 | f3twins/small_11060551_17.cpp | 実装 (apply seam) |
| 00404db0 | f3twins/small_11060712_02.cpp | 部分 (field copies full; base/sub/notify seams) |
| 00b445f0 | f3twins/small_11060712_02.cpp | 実装 (prepare seam) |
| 00b5a000 | f3twins/small_11060712_02.cpp | 実装 (emit seam) |
| 00b5b460 | f3twins/small_11060712_02.cpp | 実装 (sink seam) |
| 00552f80 | f3twins/small_11060612_01.cpp | 実装 |
| 0089c170 | f3twins/small_11060612_01.cpp | 実装 |
| 0090f1f0 | f3twins/small_11060612_01.cpp | 実装 |
| 0097dca0 | f3twins/small_11060612_01.cpp | 実装 |
| 00b60430 | f3twins/small_11060602_19.cpp | 実装 (sink seam) |
| 00b618e0 | f3twins/small_11060602_19.cpp | 実装 (sink seam) |
| 00b84f10 | f3twins/small_11060602_19.cpp | 部分 (sequence core; target seams) |
| 00b855f0 | f3twins/small_11060602_19.cpp | 部分 (defaults full; part-init seams) |
| 008e5520 | fallout/ai/actor_o2...rtm_variant.cpp | 部分 (collect recursion + index/scale order; graph seams) |
| 008e5710 | fallout/ai/actor_o2...rtm_variant.cpp | 部分 (early-exit + node-iteration core; graph seams) |
| 00c79680 | fallout/ai/actor_o2...rtm_variant.cpp | 実装 (loop core; build/set/finish seams) |
| 00c7e3b0 | fallout/ai/actor_o2...rtm_variant.cpp | 部分 (held row, drafted; build order core, graph seams) |
| 00b44410 | fallout/magic/magicboltprojectile_o2_variant.cpp | 実装 (available-count via seam) |
| 00811e00 | fallout/magic/magicboltprojectile_o2_variant.cpp | 保留: trace and canon unit carry only the declaration `void(int)`, no body exists to match |
| 008133d0 | fallout/magic/magicboltprojectile_o2_variant.cpp | 保留: same (declaration only) |
| 00bc0b40 | fallout/magic/magicboltprojectile_o2_variant.cpp | 保留: same (declaration only; used as seam by the emitter row) |
| 006e12f0 | fallout/misc/main.cpp | 実装 (receiver seam) |
| 006e4240 | fallout/misc/main.cpp | 部分 (decision + message text core; OS seams) |
| 00bb6d80 | fallout/misc/main.cpp | 実装 (delete seam) |
| 00ec1800 | fallout/misc/main.cpp | 実装 (wait seam) |
| 008f9cf0 | fallout_shared/tesobjectrefr_o2_variant.cpp | 実装 (flag logic full; stream seams) |
| 009261e0 | fallout_shared/tesobjectrefr_o2_variant.cpp | 部分 (placement factory seam) |
| (VA -) 00c6b980 | fallout_shared/tesobjectrefr_o2_variant.cpp | 部分 (refcount/lock order core; world hooks seams) |
| (VA -) 00c6d190 | fallout_shared/tesobjectrefr_o2_variant.cpp | 部分 (counter/vtable sequence core; table ids seam-supplied) |
| 0084d570 | fallout_shared/tempeffects/bstempeffectgeometrydecal_o2_variant.cpp | 部分 (base-ctor seam; table id not in trace) |
| 006838a0 | fallout_shared/tempeffects/bstempeffectgeometrydecal_o2_variant.cpp | 保留: declaration only in trace and canon unit, no body |
| 00688460 | fallout_shared/tempeffects/bstempeffectgeometrydecal_o2_variant.cpp | 保留: declaration only, no body |
| 006885e0 | fallout_shared/tempeffects/bstempeffectgeometrydecal_o2_variant.cpp | 保留: declaration only, no body |
| 008bdc90 | gamebryo.../bsrotaccumtransfinterpolator.cpp | 実装 (prepare seam) |
| 008bdcd0 | gamebryo.../bsrotaccumtransfinterpolator.cpp | 部分 (evaluate flow full; interpolation seams) |
| 008be010 | gamebryo.../bsrotaccumtransfinterpolator.cpp | 部分 (alloc size 0x58 + init order; alloc seam) |
| 008be060 | gamebryo.../bsrotaccumtransfinterpolator.cpp | 部分 (same create path, second row) |
| 008c9a60 | gamebryo.../nicolorextradatacontroller.cpp | 部分 (alloc 0x44; ctor seam) |
| 008c9ab0 | gamebryo.../nicolorextradatacontroller.cpp | 部分 (alloc 0x40; ctor seam) |
| 008c9af0 | gamebryo.../nicolorextradatacontroller.cpp | 部分 (alloc 0x24; ctor seam) |
| 008c9c90 | gamebryo.../nicolorextradatacontroller.cpp | 実装 (flow core; update/set seams) |
| 005af210 | gamebryo.../nikeybasedinterpolator_o2_variant.cpp | 実装 (destroy/free seams) |
| 008b6bf0 | gamebryo.../nikeybasedinterpolator_o2_variant.cpp | 部分 (vtable assignment only in trace; represented via init seam in animation module docs — see note) |
| 008b6c70 | gamebryo.../nikeybasedinterpolator_o2_variant.cpp | 実装 (key_at arithmetic; vtable access seam by design) |
| 008b6cb0 | gamebryo.../nikeybasedinterpolator_o2_variant.cpp | 実装 (channel times supplied as seam data) |
| 008bb600 | gamebryo.../nifloatextradatacontroller.cpp | 実装 (get/create seams) |
| 008bb7a0 | gamebryo.../nifloatextradatacontroller.cpp | 実装 (evaluate seam) |
| 008c9b90 | gamebryo.../nifloatextradatacontroller.cpp | 部分 (link order + refcount order core; object seams) |
| 008d0f00 | gamebryo.../nifloatextradatacontroller.cpp | 実装 (set-active seam; table id seam-supplied) |

Counts: 実装 48 / 部分 26 / 保留 6 = 80.
Note on 008b6bf0: its whole body is one vtable-pointer assignment whose target
table is not identified in the trace; no standalone function was landed for it
beyond the shared vtable-init seam family in b015_alloc_layout.rs. It is counted
as 部分, not 実装.
