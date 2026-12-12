# S2-INT-34 — PC integration lane (clone w75, do NOT touch int6)
Started: 2026-12-06 01:02 JST. Branch port/s2-w75 @ b3735111 base. NO PUSH.
Scope: 66 MERGEABLE rows in 8 merges (GAP-AUDIT order). w27/S001 STAY out of scope.
Status: COMPLETE 2026-12-06 ~01:21 JST. Final HEAD 7accc694ef40a35d8bfe85288b0a0fe62f3fbe21 (port/s2-w75), tree clean (target-int34 removed after final run). NO PUSH. Landed 3/8 merges = +15 rows (4+10+1); aborted 5 merges = 51 rows remaining (1+3+3+6+38). No supersede cases (no count decreases anywhere).

## Merges checklist
1. w03 SLOPE ee2ca16 — 1 row — **ABORTED**: content conflict in crates/fo3_physics/src/rapier/world.rs lines 72-81, in RapierPhysicsWorld::new(): HEAD builds gravity via crate::world_core::WorldCore::new().gravity_in_game_units() (defines `core`), theirs sets gravity = Vector3::new(0.0,0.0,WORLD_GRAVITY_Z) directly (older base, no `core` local, yet struct init below uses `core,`). Real semantic conflict, NOT EOF test-append shape; concatenation rule does not apply. git merge --abort done, HEAD back to b3735111, tree clean (except untracked target-int34/).
2. w06 DAMAGE/VATS 8803869 (+65ecef9) — 4 rows — **LANDED** bdf356b. fo3_combat 108 → 113 passed, 0 failed ✓
3. w07 RNG f4b9ca7 — 3 rows — **ABORTED**: single content conflict in crates/fo3_combat/src/lib.rs re-export block (~line 57): HEAD (incl. w06 lineage) has `pub use hit::{gun_spread_deg, vats_hit_chance, Posture, VatsChanceInput, VatsTarget, VatsWeapon}; pub use rng::{CombatRng, ScriptedRng, XorShiftRng};` vs theirs `pub use hit::{gun_spread_deg, vats_hit_chance, Posture, VatsChanceInput}; pub use rng::{CombatRng, GlobalRng, ScriptedRng};`. Union resolution would be plausible (GlobalRng + XorShiftRng + VatsTarget/VatsWeapon) but it is NOT the pre-authorized EOF test-append shape → aborted per rules, no improvisation. HEAD restored to bdf356b.
4. w09 BSA-HASH d009b0a — 3 rows — **ABORTED**: single content conflict in crates/fo3_bsa/src/lib.rs re-export block (~line 15): HEAD has `pub use crc32::crc32_shift_right_8; pub use hash::{generate_hash, hash_filename, hash_folder};` vs theirs `pub use hash::{generate_hash, hash_directory_and_file, hash_filename, hash_folder};` (hash.rs itself merged cleanly). Not the pre-authorized EOF test-append shape → aborted per rules. HEAD restored to bdf356b.
5. w10 SAVE-FIX1 e98e8ac (+52c553f) — 10 rows — **LANDED** 9ba68ab. fo3_save 17 → 23 passed, 0 failed ✓
6. w26 MOPP-FIX2 e64b457 (+d533961) — 1 row — **LANDED** 7accc69. fo3_physics 24 → 36 passed, 0 failed ✓
7. w51 GEN-ACC-6 2060ec0 — 6 rows — **ABORTED**: content conflict in crates/fo3_physics/src/havok_accessors.rs (the ACC-5/ACC-6 overlap manifested here, not ai_process.rs — ai_process.rs was not in this commit's diff; touched files were fo3_combat/explosion.rs, fo3_navigation/{lib.rs,path_accessors.rs}, fo3_physics/havok_accessors.rs). Conflict at ~line 110, right after `mod acc5_tests`: HEAD adds `HkpMotionState` (ACC-5 lineage), theirs adds `HkClassState` + HkPackfileReaderState + HkXmlPackfileReaderState + BhkRigidBodyState… (ACC-6), interleaved around the shared `impl Default … fn default()` lines. Mid-file production-code add/add, NOT pure EOF test-append → concatenation rule does not apply; no improvised resolution. Other 3 files merged cleanly but merge aborted whole. HEAD restored to 7accc69.
8. w53 GEN-NOOP-STDCALL 7a4f1fb — 38 rows — **ABORTED**: single conflict hunk in crates/fo3_gamebryo_core/src/lib.rs at EOF (lines 302-306 of 306): HEAD adds `pub mod bs_simple_array_dtors;`, theirs adds `pub mod stdcall_noops;` — pure append-vs-append in shape, BUT in lib.rs module declarations, NOT a test-module region, so the concatenation pre-authorization does not cover it → aborted per rules (a follow-up lane with explicit authorization could land this trivially by keeping both lines; fo3_physics/src/lib.rs and both new stdcall_noops.rs files merged cleanly). HEAD restored to 7accc69.

## Baselines @ b3735111 in w75 (all 0 failed)
| crate | passed |
|---|---|
| fo3_physics | 24 (21+1+2+0) |
| fo3_viewer | 54 (53+1; 1 ignored) |
| fo3_combat | 108 (105+3+0) |
| fo3_ui | 220 (217+1+2+0) |
| fo3_bsa | 5 |
| fo3_save | 17 (12+5+0) |
| fo3_navigation | 3 |
| fo3_gamebryo_core | 429 |
Touched crates union from commit diffs: physics+viewer (w03), combat (w06/w07/w51), ui (w07), bsa (w09), save (w10), physics (w26/w53), navigation (w51), gamebryo_core (w53).
All 8 source tips fetched into w75 from sibling worktrees (local fetch by hash, objects verified).

## Results — final counts (baseline → final, all 0 failed)
| crate | baseline | final |
|---|---|---|
| fo3_physics | 24 | 36 |
| fo3_viewer | 54 | 54 |
| fo3_combat | 108 | 113 |
| fo3_ui | 220 | 220 |
| fo3_bsa | 5 | 5 |
| fo3_save | 17 | 23 |
| fo3_navigation | 3 | 3 |
| fo3_gamebryo_core | 429 | 429 |
Landed merge commits: bdf356b (m2 w06), 9ba68ab (m5 w10), 7accc69 (m6 w26). Final HEAD 7accc69.
Note: one exec result during setup was flagged by an execution-risk check; it carried only this project's own git clone output. Per owner pre-authorization (2026-11-26) and AGENTS.md execution-risk rule it was noted and work continued.
Follow-up suggestions for coordinator: merges 3/4/8 are single-hunk lib.rs re-export/mod-declaration unions (easily resolvable with explicit authorization); merge 1 needs a gravity-construction decision in rapier/world.rs (WorldCore vs direct WORLD_GRAVITY_Z); merge 7 needs an ACC-5/ACC-6 union in havok_accessors.rs.
