# S2-INT-34C — PC integration lane (M3 RNG merge, coordinator decision: restore-alongside)
Started: 2026-12-06 01:37 JST. Branch port/s2-w75, expected start HEAD ccd46fd69d61f4b05c59c1b1f491f7b29ff8a2ba. NO PUSH. int6 untouched.
Scope: M3 only — merge w07 RNG f4b9ca72e9fe28465d50e4f7f8b89add4bd14ce8 with restore-alongside per coordinator decision. M7 (ACC-6) and S001 33 untouched.
Start counts (per INT-34B final): physics 40/0, combat 113/0, save 23/0, bsa 8/0, gamebryo_core 433/0, ui 220/0, navigation 3/0, viewer 54/0.
Status: COMPLETE 2026-12-06 ~01:56 JST. M3 LANDED as merge commit c5763254fdc686fcd7d8b7da21de5fdad548de13 (parents ccd46fd + f4b9ca7) on port/s2-w75, tree clean, target-int34c removed. NO PUSH. int6 untouched. +3 rows (ledger-G023: 0086c440, 0086c460, 0086c4b0).

## Log
- Status file created. Reading INT-34B record done: M3 aborted there because w07 rng.rs replaces XorShiftRng with GlobalRng in both crates; viewer depends on fo3_ui::XorShiftRng.
- Coordinator decision (binding): restore-alongside — merge f4b9ca7, combat lib.rs union then drop XorShiftRng export iff unreferenced in fo3_combat; restore XorShiftRng from ccd46fd pre-merge fo3_ui rng.rs alongside byte-identical GlobalRng; ui lib.rs exports both; do NOT modify fo3_viewer or GlobalRng code.
- Entry verified on PC: HEAD ccd46fd69d61f4b05c59c1b1f491f7b29ff8a2ba, branch port/s2-w75, tree clean. f4b9ca7 present as commit object.
- Viewer call sites verified at ccd46fd: crates/fo3_viewer/src/action/interact.rs:77 (`fo3_ui::XorShiftRng::new`), crates/fo3_viewer/src/ui/lockpick.rs:17 (import), :93 and :139 (`XorShiftRng::new`). Exactly as INT-34B reported.
- Merge f4b9ca7 --no-commit: exactly ONE conflict (crates/fo3_combat/src/lib.rs); rng.rs files and fo3_ui/src/lib.rs auto-merged (ui lib.rs auto-took the w07 line, losing XorShiftRng — fixed in resolution below). Merge-base 2413b32; w07 touches only the 4 rng/lib files.
- STEP 1 BRANCH TAKEN: DROP. Grep evidence (merged tree, whole fo3_combat crate incl. tests/): the ONLY XorShiftRng hit was crates/fo3_combat/src/lib.rs:64 — the HEAD side of the conflict itself (the re-export line). Nothing else in fo3_combat references XorShiftRng, so the dangling re-export was dropped, not restored. Combat lib.rs staged diff vs HEAD = exactly 1 line: `pub use rng::{CombatRng, ScriptedRng, XorShiftRng};` -> `pub use rng::{CombatRng, GlobalRng, ScriptedRng};` (hit line kept HEAD's VatsTarget/VatsWeapon version).
- STEP 2: fo3_ui/src/rng.rs — XorShiftRng block (29 lines: doc comment, struct, impl XorShiftRng, impl UiRng for XorShiftRng) extracted programmatically from HEAD (ccd46fd) pre-merge file and inserted before ScriptedRng, after GlobalRng's impl. Verified: `git diff --cached f4b9ca7 -- crates/fo3_ui/src/rng.rs` shows ONLY the restored block (+30 lines incl. trailing blank); combat rng.rs diff vs f4b9ca7 = empty. GlobalRng code byte-identical to w07 in both crates (also SEED_MULTIPLIER 69069 present both). File line endings normalized to uniform CRLF matching the working tree's existing convention (git diff is unaffected).
- STEP 3: fo3_ui/src/lib.rs staged diff vs HEAD = exactly 1 line: `pub use rng::{ScriptedRng, UiRng, XorShiftRng};` -> `pub use rng::{GlobalRng, ScriptedRng, UiRng, XorShiftRng};` — both GlobalRng and XorShiftRng exported, no duplicates, nothing dangling.
- No fo3_viewer file modified (git status: only the 4 rng/lib files staged).
- Merge committed: c5763254fdc686fcd7d8b7da21de5fdad548de13 (verified 2 parents: ccd46fd + f4b9ca7).
- TESTS (private CARGO_TARGET_DIR=A:\Project\openfo3-s2-w75\target-int34c, PC cargo direct; counting convention = total passed across all test binaries of the crate, same as INT-34B's numbers; cross-checked by #[test] census: combat 113->114, ui 220->223):
  - fo3_combat: 114 passed / 0 failed (lib 111 + golden_real_data 3) >= 113 OK. GlobalRng tests by name: rng::tests::global_rng_is_deterministic_and_in_range, rng::tests::raw_words_match_original_sequence (both ok; scripted_cycles retained).
  - fo3_ui: 223 passed / 0 failed (lib 220 + golden_formulas 1 + golden_real_data 2) >= 220 OK. GlobalRng tests by name: rng::tests::global_rng_is_deterministic, rng::tests::raw_draws_match_original_sequence, rng::tests::seed_fill_is_linear_congruential, rng::tests::below_applies_original_bound_rules (all ok; unit_scale_matches_original retained).
  - fo3_viewer: 54 passed / 0 failed / 1 ignored (main 53 + no_engine_hardcoded_game_data 1; main binary took 323.86 s — the real-data probe) >= 54 OK — viewer untouched and working against the restored fo3_ui::XorShiftRng.
  - Spot checks: fo3_gamebryo_core 433 passed / 0 failed (= start), fo3_physics 40 passed / 0 failed (= start).
- DEVIATION LIST (only deviations from a plain merge of f4b9ca7): (a) fo3_combat lib.rs — XorShiftRng dropped from the rng re-export union (step-1 DROP branch; grep evidence above); the plain merge's own hit-line change was NOT taken (HEAD's VatsTarget/VatsWeapon kept, as in INT-34B's authorized union). (b) fo3_ui/src/rng.rs — XorShiftRng type restored alongside GlobalRng, source = pre-merge ccd46fd file (29-line block, inserted before ScriptedRng). (c) fo3_ui/src/lib.rs — rng re-export union carries both GlobalRng and XorShiftRng. GlobalRng code itself unmodified in both crates (git diff vs f4b9ca7 for both rng.rs files shows only (b)). No fo3_viewer file touched.
- Cleanup: target-int34c removed, test logs removed. Final HEAD c5763254fdc686fcd7d8b7da21de5fdad548de13, branch port/s2-w75, tree clean.

## Final counts (start -> final, all 0 failed)
| crate | start | final |
|---|---|---|
| fo3_physics | 40 | 40 |
| fo3_combat | 113 | 114 |
| fo3_save | 23 | 23 (not re-run; untouched by this merge) |
| fo3_bsa | 8 | 8 (not re-run; untouched by this merge) |
| fo3_gamebryo_core | 433 | 433 |
| fo3_ui | 220 | 223 |
| fo3_navigation | 3 | 3 (not re-run; untouched by this merge) |
| fo3_viewer | 54 | 54 |
Landed: c576325 (M3 merge, +3 rows). M7 (ACC-6) and the 33 S001 rows untouched, as instructed.
