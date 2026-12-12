# S2-VV-21 STATUS — nimeshparticlesystem.cpp verification

Lane: VV-21 (verification, fresh). File: src/gamebryo2.2/corelibs/niparticle/nimeshparticlesystem.cpp
Ledger: audit/chunks/ledger-G072.tsv — 18 queue rows (関数がない未実装); 19th row 0085bff0 already 合格 (out of queue).
Canon: f3_decomp/.../nimeshparticlesystem.cpp (1354 lines, read in full).
Clone: ~/workspace/openfallout3/vm-drafts/vv-21 (git clone --local from vm-drafts/b057 @ 4cafbd4, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity set). Never pushed.

## ⚠ EXECUTION-RISK STOP (2026-12-07 16:12 JST)
The exec result that created the vv-21 clone was flagged by an execution-risk check attached to the project's own output. Per that notice I did NOT run git/cargo/build/test inside the clone, did not edit its files, and did not commit. All comparison work below was done by plain text reading of the canon file, the ledger, and the draft sources in vm-drafts/b057 (identical content to the clone @ 4cafbd4). Fixes, scoped tests and the local commit are BLOCKED pending a finisher re-dispatch (owner pre-authorization of 2026-12-07 14:57 JST is on record; the coordinator re-dispatches per standing rule — this lane does not park silently, it reports here).

## Evidence chain
- Census b057 rows.json carries NO draft pointers (ledger-trace copies only).
- Draft located by tree-wide git-grep: vm-drafts/b057/crates/fo3_gamebryo_core/src/b057_mesh_particle.rs (280 lines, commit 4cafbd4 "B057 draft") + tests in b057_tests.rs. This is the actual draft code for all 18 rows.
- Canon traces below are from the ledger TSV AND re-read against the canon source body line by line.

## Per-row verdicts (element-v1, trace depth)

### (a) MATCHED AS DRAFTED — flip-ready (11 rows)
- **00ac1420 update** → draft `update_particle`: IF render { ASN interpolate=true; RET } matches; else base-update seam (return 1) then ASN last_time=time — call/assign order matches canon (UpdateParticleSystem then m_f110=fTime).
- **00ac1520 ApplyToAllObjects** → `apply_to_all`: outer loop over groups in order (count snapshotted from slice), IF group non-null, inner loop over objects in order, IF object non-null → Apply (counted). Iteration order/counts and null-skips identical.
- **00ac1670 UpdatePropertiesDownwardPass** → `update_properties_downward` returns (1,1): base call (parent state) first, then mesh-node call with own state — call order matches.
- **00ac16a0 TailViaMid** → `tail_via_mid`: single forwarded call through two indirections (m_B8->m_7C->Tail) is the entire canon body; draft models exactly that one call.
- **00ac16c0 UpdateSelective** → `update_selective`: canon passes literal `true` (NOT the transforms argument) as 2nd arg to BOTH SetSelectiveUpdateFlags and the mesh-node call — draft builds args (selective, true, *rigid) with literal true ✓; captures rigid BEFORE ASN rigid=false ✓; mesh flags &= ~0x10 ✓. Draft test expects (true,true,true) with input transforms=false, confirming the literal-true reading.
- **00c21bb0 UpdateSelective** (dup marker of 00ac16c0) → same draft, same verdict.
- **00ac19a0 factory create** → `allocated()`: ctor defaults then last_time(+0x110)=0.0 ✓, flag byte(+0x114)=1→flag114=true ✓, pre_systems=true from ctor ✓. (vtable write and alloc-failure return are object-model/allocator layer.)
- **00ac19e0 Destroy** → `destroy`: node list cleared (node_count=0 ≙ RemoveAll) → base-destructor seam → RET flags&1 (conditional delete) — order matches canon.
- **00ac5960 GetParticleColor** → `particle_color_offset`: IF *(this+0x28)!=0 { v1=block<<5; v2=color*0x84; return table[v1] + v2 + 0x6c } else default — draft returns Some((v1, v2+0x6c)) / None in the same order with the same constants (0x84, 0x6c, <<5).
- **00c26350 GetParticleColor** (dup marker of 00ac5960) → same draft, same verdict.
- **00c21900 fatal stub** → `fatal_init`: CALL fatal handler seam, then never returns (abort). Identical body to twin row 0085bff0, already 合格.

### (b) DIFFERS — fix specified from canon trace, NOT applied (blocked by the stop above); NOT flip-ready (7 rows)
- **00abb760 ctor** → `new_system`: canon ASN last_time = INVALID_FLOAT where INVALID_FLOAT = -3.402823466e+38f = **-f32::MAX**; draft sets `f32::NEG_INFINITY` — different constant/value. Other elements match (pre_systems=true, updating=false, needs_update=false). FIX: last_time: -f32::MAX.
- **00ac1470 CheckUnsupportedMeshParticle** → `unsupported_warning`: rain-file stricmp checks ✓, empty name→"Please" ✓, message format ✓. DIFFS: (1) canon UNCONDITIONALLY calls the base stream handler (FUN_00c1b3a0) at the end, rain or warn — draft models no such call; (2) draft `file_path?` early-returns None, skipping everything (canon's path is an embedded array, never null); (3) canon invokes the message callback ONLY if the callback pointer is non-null — draft returns Some(msg) in both callback_present arms. FIX: add trailing base-call seam to the result; gate the callback production on callback_present.
- **00ac1590 full update (deferred)** → `update_particle_deferred` (self-declared partial): DIFFS: (1) canon calls v46 AND v47 in the non-extra branch too — draft makes 0 calls there; (2) canon's post-walk call v47 runs ALWAYS (both branches, after the deferred update) — draft has no v47 seam; (3) draft adds a "post-processing" call when no deferred object exists — canon has no such extra call (v46 then v47 only); (4) draft returns (calls, calls), canon has no such doubled value. FIX: restructure seam counts to canon order: [extra? node-walk(v36 per flagged node), object-walk(v37 per non-deferred), v46, deferred? v37] then v47 always, then ASN last_time=fTime, ASN flag114=extra_flag (these two assignments in the draft DO match canon order).
- **00ac1700 CopyFromNode** → `copy_from_node`: assignment order for the modelled fields matches (34-block, 58/5c/60, fabs→64, tail call). DIFFS: (1) canon FIRST calls the base copy (FUN_00c1add0(a1)) — no seam in draft; (2) canon copies the transform at +0x34 as a 36-byte struct (9×u32, Xf36) — draft models v68/target34 as a single u32. FIX: add base-call seam; widen v68/target34 to [u32; 9].
- **00ac1770 CopySourceToOutput** → `copy_source_to_output`: read/assign trace EXACT (source fallback to default ✓; reads m_00, m_0c first; writes 00, 04, 0c, 08 in canon order ✓). DIFF: canon's first element is CALL Refresh() — absent from the draft. FIX: add a Refresh seam call/count at entry.
- **00ac17c0 linked-object update traversal** → `apply_linked_objects` (self-declared partial): DIFFS: (1) canon first calls the base handler (FUN_00a809b0(value)) — absent; (2) canon updates the SINGLE linked child at +0x7c (one Update call), then calls ApplyToAllObjects on the linked object — draft instead counts EVERY entry of the child slice as an update plus 1; (3) canon's node walk updates ALL children of a type-matched object (child count re-checked each iteration) — draft `break`s after the first non-null child. FIX: model linked step as 1 update + apply seam; remove the break (update every non-null child); add base-call seam.
- **00ac1930 Clone** → `clone_system`: final field copies match (last_time and flag114 taken from source, in canon order). DIFFS: (1) canon calls the cloning-process function (FUN_00c1b6f0(result, process)) between construction and the field copies — no seam in draft; (2) intermediate construction state differs via the ctor sentinel (see 00abb760). FIX: add clone-process seam between construction and copies; ctor fix above.

### (c) Named holds
- None. Every row was decidable from the canon source body.

## Summary
18 rows = (a) 11 matched as drafted (flip-ready, incl. both duplicate-marker pairs and the fatal-stub twin of an already-合格 row) / (b) 7 differs with exact fixes specified above (implementation + scoped test + commit BLOCKED by the execution-risk stop — needs finisher re-dispatch) / (c) 0 holds.
Tests: NOT RUN (blocked by the stop). Commit: NOT MADE (blocked). Working tree of vv-21 clone: untouched since clone.
