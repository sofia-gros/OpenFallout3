# S2-INT-28 STATUS — integration lane (started 2026-12-05 20:54 JST)

Target: int6 A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD 596de0d89f29dab5e70cea00e20720d54828e5b4, contained 5,134. Goal +145 -> 5,279.

Chains (in order):
1. w52 GEN-SETTERS tip b87c2ab — 129 rows (verify from records)
2. w57 SYNTAX-B4 tip 3308d7c — 8 rows, fo3_nif
3. w27 PARTICLE-FIX tip 55852b7 — 1 row, fo3_render
4. w25 SHADOWSCENE tip a7794a5 — 2 rows, fo3_render
5. w23 TESOBJREFR-DEBUGSTR tip afb28a77 — 1 row, fo3_physics
6. w08 HKSTRINGPTR tip fb163ae — 1 row, fo3_ui
7. w29 NISKIN-FIX tip 009356e — 3 rows, fo3_gamebryo_core

Progress:
- [x] Batch records verified: SETTERS 95(combat)+22(esm)+12(core/physics/nav) = 129; SYNTAX-B4-FIX 8; PARTICLE-FIX-SCALEDTIME-2 1; SHADOWSCENE-FIX-LIGHTCOLOR-R 2; TESOBJREFR-FIX-DEBUGSTR 1; HKSTRINGPTR-IMPL 1; NISKIN-FIX-PASS3 3. Total 145. (Brief's record filenames were approximate; actual files as listed here.)
- [x] Pre-state: int6 HEAD == 596de0d89f29dab5e70cea00e20720d54828e5b4, branch port/int-20261205, porcelain 0. Identity already set in int6 (not unset; left as-is). Telemetry before: A: ~115 GB free, C: ~32.5 GB free (floors OK).
- [x] Baseline smoke DONE (target A:\tmp\s2t-int28): fo3_combat 98/0; fo3_esm 374/0; fo3_gamebryo_core 301/0 (matches brief); fo3_physics 21/0; fo3_navigation 2/0; fo3_nif 110/0; fo3_ui 212/0.
- PRE-EXISTING BREAKAGE (int6 baseline, not from this lane): fo3_render lib-test target does NOT compile at 596de0d — 3x E0063 missing field `groups` in NifHeader initializers at crates/fo3_render/src/animation.rs:1078,1177,1223. fo3_render lib itself compiles. Render-chain smoke plan: integration test target (shadow_stability) + verify the lib-test error set is byte-identical pre/post merge (no new errors, no lost lib tests runnable). Flagged for coordinator; NOT fixing (out of scope).
- Runners staged: A:\Project\openfo3-re\staging\int28-test.ps1 / int28-merge.ps1 (ASCII).
- [x] CHAIN 1 w52 GEN-SETTERS merged CLEAN: merge commit 952751a4daf95f2698814d19c7b49dbe6b28cfb5. Smoke c1: fo3_combat 106/0 (base 98, = w52 tip), fo3_esm 385/0 (base 374, = w52 tip), fo3_gamebryo_core 308/0 (base 301, +7 = w52 lineage delta), fo3_physics 22/0 (base 21, = w52 tip), fo3_navigation 3/0 (base 2, = w52 tip). Name-list diffs to be batch-verified from logs at the end.
- [x] CHAIN 2 w57 SYNTAX-B4 merged CLEAN: merge commit 4b20753a0f482c1f2f193a0a5f2dd54ccde1e536 (particles.rs +386 only). Smoke c2: fo3_nif 118/0 (base 110, +8 = B4 tripwire exact).
- [x] CHAIN 4 w25 SHADOWSCENE merged CLEAN: merge commit e562f20d9975d5cc1543f75fa4fc80a9aa75a529 (shadow_scene.rs +4/-3 only). Smoke c4: full fo3_render test exits 101 with EXACTLY the same 3 pre-existing E0063 errors as baseline (no new errors); integration target shadow_stability = 1 passed / 0 failed (lib compiles + runs). Lineage lib tests (41) cannot run on int6 until the pre-existing animation.rs test-initializer breakage is fixed — pre-existing, not a regression.
- [x] CHAIN 5 w23 TESOBJREFR-DEBUGSTR merged CLEAN: merge commit 4d80af73965e648bff34bd936e66b12d09405b4e (refr_runtime.rs +6/-2, new tests/world_object_debug_strings_test.rs +50). Smoke c5: fo3_physics 24/0 total (21 lib + 1 cell_unload + 2 debug-strings NEW; post-c1 was 22, +2 exactly, zero lost).
- [x] CHAIN 6 w08 HKSTRINGPTR merged CLEAN: merge commit 04694e292c09840b3270f9c845c66cef537fa16b (new hk_string_ptr.rs +173, lib.rs +2). Smoke c6: fo3_ui 220/0 total (lib 217 = base 209 + 8 new; golden 1+2 unchanged; zero lost).
- [x] CHAIN 7 w29 NISKIN-FIX merged CLEAN: merge commit c8c0b6d2ace9dd478a70cf7317f6467ac796a31a. Smoke c7: fo3_gamebryo_core 315/0.
- [x] NAME-LIST VERIFICATION (from PC logs, local diff): combat base->c1 98->106 (+8/-0); esm 374->385 (+11/-0); core base->c1 301->308 (+7/-0), c1->c7 308->315 (+7/-0, exactly the 7 NISKIN names from S2-BATCH-NISKIN-FIX-PASS3); physics base->c1 21->22 (+1/-0), c1->c5 22->24 (+2/-0, exactly debug_strings_full_sequence_with_shape + debug_strings_without_shape_has_no_shape_line); navigation 2->3 (+1/-0); nif base->c2 110->118 (+8/-0, exactly the 8 B4 *_is_equal_* names); ui base->c6 212->220 (+8/-0). ZERO names lost anywhere.
- [x] FINAL: int6 HEAD c8c0b6d2ace9dd478a70cf7317f6467ac796a31a, tree clean, 6 merge commits on 596de0d. Telemetry after: A: ~112.7 GB free, C: ~32.5 GB free.
- [x] W50 RULE: A:\tmp\s2t-int28 DELETED (Test-Path False verified).
- CONTAINED: 5,134 + 129 + 8 + 2 + 1 + 1 + 3 = 5,278 (chain 3's 1 row NOT integrated — conflict, see below). No flagged tool output encountered. Local commits only, no pushes.

## UNMERGED
- [ ] CHAIN 3 w27 PARTICLE-FIX (55852b7): MERGE CONFLICT — STOPPED per protocol, merge aborted, tree restored clean at 4b20753. Conflicts are NOT in fo3_render: AA crates/fo3_gamebryo_core/src/extra_data.rs, AA crates/fo3_gamebryo_core/src/flag_predicates.rs, UU crates/fo3_gamebryo_core/src/lib.rs (w27 old lineage carries independent copies of files int6 gained via rehome caps). The actual fix file crates/fo3_render/src/particle_system.rs auto-merged cleanly (staged M). NOT resolved (add/add on whole files is not an additive test-append resolution). Recommendation for coordinator: cherry-pick the single fix commit / render hunk in a follow-up lane. Chain 3's 1 row NOT counted in this round.
Smoke target: A:\tmp\s2t-int28 (fresh), CARGO_BUILD_JOBS=2. Delete target dir at end (W50 rule).
