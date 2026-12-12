# S2-UNLOCK-TRACEREPAIR-FIN — STATUS
Lane: finisher for S2-UNLOCK-TRACEREPAIR (stopped by execution-risk notice on its own git output). Owner pre-authorization for git/build/test on project worktrees is stated in the brief (2026-11-26 standing rule; owner go-ahead 2026-12-06 11:48). VM only, drafting only — no RA, no PASS self-certification.
Clone: ~/workspace/openfallout3/vm-drafts/tracerepair-unlock, branch unlock-tracerepair-draft, HEAD da77641, clean tree, git identity sofia-gros <sofiagros4@gmail.com> already set. Verified 2026-12-06 13:2x JST.
Scope (6 draft-ready rows, spec = repair records in step2-scratch-unlock-tracerepair/repairs/ + disasm/):
- G041:23 — fixed-global-object method call, arg = *q
- G281:2 / G282:2 / G283:2 — Havok constraint motor clone bodies (position / spring-damper / velocity)
- G302:18 — Havok world memory util: status check + value check + timestamp stamps + task execute
- G048:5 — telekinesis listener variant layout constants (binary RTTI)
Progress: handover records + all 5 disasm files read; clone verified.
Draft modules written (all <400 lines, no original identifiers, Japanese doc comments):
- crates/fo3_physics/src/constraint_motor_clones.rs (220 lines) — G281:2/G282:2/G283:2, registered in fo3_physics lib.rs
- crates/fo3_physics/src/world_memory_util.rs (235 lines) — G302:18, registered
- crates/fo3_gamebryo_core/src/global_forward_call.rs (58 lines) — G041:23, registered in fo3_gamebryo_core lib.rs
- crates/fo3_gamebryo_core/src/telekinesis_listener_layout.rs (91 lines) — G048:5 layout constants, registered
Tests: scoped cargo test under flock -w 1800 + CARGO_BUILD_JOBS=2 + private CARGO_TARGET_DIR in step2-scratch-unlock-tracerepair-fin/ (deleted after run). Two test-harness bugs found and fixed during the run (table words must be written as u32, not host-width usize; stream record area moved off the header fields) — implementation trace unchanged.
Results: constraint_motor 3 passed, world_memory 5 passed, global_forward 2 passed, telekinesis 2 passed = 12 passed / 0 failed. cargo check --all-targets on both touched crates: zero warnings in the touched files (pre-existing warnings elsewhere untouched).
Commit (local only, no push): e5d1761 on branch unlock-tracerepair-draft.
Row outcomes: all 6 implemented in full (no partial, no holds). G302:18 seams = status query / value checker / stream getter / timestamp counter / task execute, stamp writing kept in-body. G041:23 seam = the fixed global object's method. G281-283 seams = thread heap + heap alloc. G048:5 = layout constants + base layout struct from binary RTTI.
No PASS self-certification made (drafting lane; RA not called).
