# S2-W3-PARTICLE-RTTI-IMPL — status: COMPLETE

Lane: implement 7 PARTICLE rows (ledger-G072, fo3_render) per S2-ARB-PARTICLE-RTTI-STATUS.md
Worktree: PC A:\Project\openfo3-s2-w27, branch port/s2-w27
Commit: 15b6c8f8bfc3dd0af3a2bcbf800e479009be9ac6 (stacked on base 333068815c10ae3765fc97021401e00e65104248, local only, no push)

## Pre-code verdicts (Improvement #10) — from ledger-G072.tsv, 2026-12-05
All 7 rows were 関数がない未実装 (unimplemented), none 合格 — all in scope, none excluded:
- 00855550 / 008b4ff0 / 008b6c30 / 008b7570 / 00abbda0 / 00abf400 / 00acba70 — all 関数がない未実装

## Ledger discrepancy note (rows 1–3)
Arbitration proved the ledger attribution WRONG for 008b4ff0 / 008b6c30 / 008b7570: those VAs are
RTTI accessors for NiGeomMorpherController / NiKeyBasedInterpolator / NiColorInterpolator, not
NiParticleSystem / NiPSysMeshEmitter / NiPSysVolumeEmitter. Binary settlements were followed;
the ledger TSV was NOT edited. 00c1c2f0 untouched per scope (no accessor at that VA in the real exe).

## Per-row implementation (files: crates/fo3_render/src/particle_system.rs, particle_mesh_emitter.rs)
1. 008b4ff0 — ParticleSystem::class_names() now returns ["NiGeomMorpherController","NiInterpController","NiTimeController","NiObject"] (was single ["NiParticleSystem"]).
2. 008b6c30 — mesh_emitter_class_names() now returns ["NiKeyBasedInterpolator","NiInterpolator","NiObject"].
3. 008b7570 — volume_emitter_class_names() now returns ["NiColorInterpolator","NiKeyBasedInterpolator","NiInterpolator","NiObject"].
4. 00abbda0 — is_target_modifier: caller-supplied emitter_modifier_class_id parameter removed; comparison pinned to new const EMITTER_CLASS_ID = 0x0116_EC38 (the NiPSysEmitter RTTI object), with emitter_class_names() = ["NiPSysEmitter","NiPSysModifier","NiObject"] documenting the identity's chain.
5. 00acba70 — same port function / same pin as row 4 (both canon bodies compare against 0x116ec38).
6. 00855550 — init_mesh_emitter_class rewritten from counter increment to a direct forward: takes the emitter (`this`), the one stack argument, and the base entry as a fn pointer; forwards both unchanged and returns the base entry's result. No local state.
7. 00abf400 — CloneProcess is now an object→object map: `geometry_clones: HashMap<u32, MeshGeometryData>` and `emitter_clones: HashMap<u32, MeshEmitter>` with register/lookup methods returning the cloned object itself; the old id-only `map`/`lookup` was removed (its only user was clone_items). clone_items now: resolves each slot's geometry through lookup_geometry_clone (mapped clone object on success, original geometry on failure), takes the output emitter from lookup_emitter_clone_mut(self_id), records the base clone-items call on it, and registers each resolved geometry via set_skin_geom. Null-item skip is structural (the port slot array holds only present geometries). Scoping check: every other CloneProcess user in the crate touches only process_clone_calls, so no already-flipped row's proven element was altered — nothing had to be stopped. Representation note: canon order is base-call → lookup(this) → loop; the port collects the per-item mapped/original geometries before taking the mutable emitter-clone borrow (borrow-checker necessity); the observable registrations and the base-call recording on the output are as settled.

## Verification
- Decompiler-identifier grep over the diff (FUN_/DAT_/Cls_/GlobalObjectO2): 0 matches.
- Blob verification: committed blobs 8941075e9000f31c3d633116454085667b38cbd0 (particle_mesh_emitter.rs) and 3190b8ac8229b89a4885d92f2e0d61f8b56ca083 (particle_system.rs) match the VM originals' git hash-object values exactly.
- Archive transfer: git archive tar SHA-256 fb05f4cce892bfd31c65afb85c8913f1af4bc0ecf58c97b0402770332359f967 matched on PC and VM.
- VM cargo check (flock, CARGO_BUILD_JOBS=2, toolchain 1.99.1, `cargo check -p fo3_render`): exit 0. Warnings: 8 in fo3_render, all pre-existing outside the particle files (post.rs, ui/pipeline.rs, unused `device`); zero warnings in particle_system.rs / particle_mesh_emitter.rs.
- No PC builds/tests run. No ledger rows flipped.
