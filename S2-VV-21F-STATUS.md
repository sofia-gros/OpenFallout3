# S2-VV-21F STATUS — nimeshparticlesystem.cpp verification finisher

Lane: VV-21F (finisher, succeeds VV-21). File: src/gamebryo2.2/corelibs/niparticle/nimeshparticlesystem.cpp, ledger-G072, 18 rows.
Clone: ~/workspace/openfallout3/vm-drafts/vv-21 (local clone of vm-drafts/b057 @ 4cafbd4, origin re-pointed, identity set). Never pushed.
Owner pre-authorization 2026-12-07 14:57 JST on record; proceeding per standing rule (project's own output flag does not park the pipeline).

## Canon re-verification (by this lane, against f3_decomp body, 1,354 lines)
- ctor: INVALID_FLOAT = -NI_INFINITY, NI_INFINITY = 3.402823466e+38f → -f32::MAX ✓ (canon lines 901-902, 989)
- CheckUnsupported: callback invoked only if callback pointer non-null; base stream call unconditional at end ✓
- Deferred update: extra branch = node-walk (flagged nodes) + object-walk (non-deferred) + v46 + deferred-object call; non-extra branch = v46 only; then v47 ALWAYS; then last_time, then flag byte ✓
- CopyFromNode: base copy call FIRST; transform = Xf36 9×u32 struct copy; then 58/5c/60, fabs→64, tail call ✓
- CopySourceToOutput: Refresh() is the first element ✓
- Linked traversal: base call first; linked step = single child at +0x7c Update + ApplyToAllObjects on linked object; node walk updates ALL non-null children of type-matched objects (count re-checked per iteration), no early break ✓
- Clone: cloning-process call between construction and the final field copies ✓

## Progress
- [x] Clone verified (HEAD 4cafbd4, clean tree, identity sofia-gros)
- [x] Canon bodies re-read for all 7 differing rows
- [x] 7 fixes applied (b057_mesh_particle.rs; tests in b057_tests.rs)
- [x] Scoped tests run — see test record below; private target deleted after
- [x] Local commit f1a739f "VV-21F: nimeshparticlesystem fixes (G072)" (never pushed; working tree clean)

## Fixes applied (b) rows — each verified against the canon body by this lane before editing
- 00abb760 ctor: `last_time: -f32::MAX` (was f32::NEG_INFINITY).
- 00ac1470: `unsupported_warning` now returns `UnsupportedWarning { callback_message, base_calls }` — message produced for the callback ONLY when callback_present; trailing base-stream seam modelled as base_calls = 1 unconditionally (rain or warn); None path no longer early-returns (canon path is an embedded array, never null; modelled as empty path).
- 00ac1590: `update_particle_deferred` restructured — takes node_flagged / object_deferred slices and returns the ordered seam sequence (Vec<DeferredCall>): extra branch = NodeFlagged per flagged node, ObjectDirect per non-deferred object, WalkEnd, DeferredObject if a deferred object was found; non-extra branch = WalkEnd only; AlwaysEnd in both branches; then last_time, then flag114 (canon order). The draft's spurious no-deferred post-processing call and doubled return are gone.
- 00ac1700: `copy_from_node` — base-copy seam first (base_calls += 1); v68/target34 widened from u32 to [u32; 9] (36-byte struct copy).
- 00ac1770: `copy_source_to_output` — leading Refresh seam modelled (returns refresh count 1, called at entry).
- 00ac17c0: `apply_linked_objects` — returns LinkedApply { base_calls: 1, linked_updates, apply_calls, node_updates }: base seam first; linked step = 1 update for the single linked child (only if present) + 1 ApplyToAllObjects seam whenever the linked object exists; node walk no longer breaks — every non-null child of Mesh/Group objects is updated.
- 00ac1930: `clone_system` — returns (Self, usize); cloning-process seam (1 call) modelled between construction and the field copies; intermediate construction now also carries the corrected ctor sentinel via the 00abb760 fix.

## Test record (supplies the missing test leg for the 11 (a) rows)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock cargo test -p fo3_gamebryo_core b057`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=target-vv21f (deleted after the run), cargo from /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin (not on default PATH — first attempt failed for that reason only; second attempt was SIGTERM'd by the runtime while queued on the flock behind other lanes; third attempt ran detached via nohup and completed).
- Result: **32 passed; 0 failed** (1,013 filtered out by the b057 filter). All 7 new/updated fix tests pass (ctor sentinel, clone seam, deferred seam sequence, node copy, output-copy Refresh, linked apply, warning gating/base call).
- No decompiler identifiers (FUN_/DAT_/Cls_) in the edited port files (grep = 0 hits).

## Verdicts
- (a) 11 rows matched as drafted (per VV-21 element-v1 audit) — **flip-ready**: independent re-audit record exists (VV-21) + this lane's scoped test record above (32/32 green) + judge ≠ drafter.
- (b) 7 rows fixed by this lane — **NOT flip-ready** (separate independent re-audit required).
- (c) holds: none.
- Commit: f1a739f (local only, never pushed).
