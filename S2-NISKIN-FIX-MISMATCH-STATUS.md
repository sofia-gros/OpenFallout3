# S2-NISKIN-FIX-MISMATCH STATUS — fix 4 MISMATCH rows (PC lane)

Lane: S2-NISKIN-FIX-MISMATCH. Started 2026-12-05 20:20 JST.
Specs: S2-RA-NISKIN-PEND-A-STATUS.md (rows 00840280, 0084dcb0), S2-RA-NISKIN-PEND-B-STATUS.md (rows 0083a420, 0084ba30).
Owner pre-auth: git/build/test/commit on PC worktrees, local only, no pushes. Windowless PC, private target dir, telemetry before+mid.
Naming: descriptive only, no decompiler identifiers, no canon addresses in code/comments/tests.
Status: STARTED — identifying worktree/HEAD, verifying port shapes vs records before editing.

## Worktree / shape verification (2026-12-05 20:2x JST)
- PC worktree: A:\Project\openfo3-s2-w29, branch port/s2-w29, HEAD 2dbba22936865b2dea4bfab9652f830d7f16ca3a, tree CLEAN at start.
- geometry.rs SHA-256 1f6f3e3c915bef930d187a987a49a57f958042731152cfb5b5742e3f75042683 = FIX3 copy in PEND-B record — shapes match records. skin_partition.rs identical to FIX3 scratch copy.
- No existing RTTI-record model in fo3_gamebryo_core (findstr over crate src: only string-typed rtti_name). New model added per brief: RuntimeTypeRecord { name, parent } in lib.rs, records as statics, chains proven from CRT initializer stubs in the binary (this lane re-derived with capstone): NiDirectionalLight→NiLight→NiDynamicEffect→NiAVObject→NiObjectNET→NiObject(root, parent none); NiCamera→NiAVObject→NiObjectNET→NiObject; NiGeometry→NiAVObject→…
- Base viewer chain for row 4 fully disassembled by this lane (base + its two ancestors + all formatter helpers + all label/format strings read from .rdata).

## Pre-stated test expectation
- Baseline (BATCH-19 at 2dbba22): fo3_gamebryo_core = 4 passed / 0 failed.
- New tests added: 3 in skin_partition.rs + 4 in geometry.rs = +7.
- Expected post-change: 11 passed / 0 failed. Delta +7, stated BEFORE running.

## Element left unimplemented (row 4, base scope)
- The base chain's extra-data element entries: canon iterates the extra-data list and appends "{element name} = {element pointer}" per element. The port's ObjectNetState.extra_data is Vec<i32> with no per-element name or identity, so this element has no provable counterpart in the port model and was NOT fabricated. All other base entries (headings, this pointer, refcount — new AvObjectState.ref_count field, name, flags, transforms, world bound — new AvObjectState.world_bound field, selective-update flags, collision pointer, conditional entries) are implemented.
- Note on row 2: canon's copy loop bound is the capacity alone; when old capacity exceeds the new buffer length the canon write would run past the fresh allocation. The port keeps the capacity loop bound but guards each store to the fresh buffer's length (memory safety); the observable in-bounds copies, item_count, and the untouched capacity field match canon.

## Result — DONE (2026-12-05 20:27 JST)
- Commit: 009356ed8652527de945f6ffc891f0ca11fee3a0 on port/s2-w29 (parent 2dbba22), tree clean after commit. Local only, no push.
- Tests: cargo check PASS; cargo test -p fo3_gamebryo_core = 11 passed / 0 failed (baseline 4, delta +7 = exactly the pre-stated expectation). Private target dir A:\tmp\s2t-w29-fixmismatch, CARGO_BUILD_JOBS=2.
- Telemetry: before RAM 30.4%, GPU 44.63C/6%, A: 72.91 GB, C: 32.50 GB; mid RAM 30.5%, A: 72.88, C: 32.50; after RAM 30.7%, A: 72.82, C: 32.50 — all above 30 GB floors, no anomaly. (Other lanes' cargo processes were running on other worktrees/target dirs — fo3_esm, fo3_physics, s2-fix-comment — none against w29; HEAD stayed 2dbba22 throughout.)
- Per row:
  1. 00840280 — lib.rs RuntimeTypeRecord {name, parent} + record statics (chains proven from CRT initializer stubs); skin_partition.rs:1999-2004 SkinPartitionSharedData = RuntimeTypeRecord, skin_partition_shared_data() returns the directional-light record (name "NiDirectionalLight", parent NiLight → NiDynamicEffect → NiAVObject → NiObjectNET → NiObject → none).
  2. 0084dcb0 — skin_partition.rs WeightedPairArray gains stored capacity field (buffer_capacity() returns it); set_size (line 1034) copies old_capacity pairs (no min against new_count) and never writes capacity.
  3. 0083a420 — geometry.rs:906 NiGeometry::rtti_name() now returns &'static RuntimeTypeRecord = CAMERA record ("NiCamera", parent NiAVObject chain), not the "NiGeometry" string.
  4. 0084ba30 — geometry.rs get_viewer_strings (line 1285): "--- NiGeometry ---", "GeomData = %p" (data pointer, 00000000 when none), "shader = %s" / "shader = NULL", "skin partitions = %u". Base append_viewer_strings (line 658) fully composed per binary trace of the base + its two ancestors: NiObject/NiObjectNET/NiAVObject headings, this pointer, m_uiRefCount, m_kName (= NULL fallback), m_bAppCulled, conditional AlwaysDraw, local/world translate/rotate/scale (%g rendering, MSVC-style), WorldBound, SelUpdate/SelUpdateTransforms/SelUpdateRigid/SelUpdatePropControllers, collision pointer when present, conditional "No Decals"/"Fixed Bound". New AvObjectState fields ref_count and world_bound support this.
- Unimplemented element (row 4 base only): extra-data element entries — see section above; no provable counterpart in the port model (extra_data is Vec<i32>), not fabricated.
- No ledger TSV edited.
