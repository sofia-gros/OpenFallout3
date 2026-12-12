# S2-INT-29 STATUS — PC integration lane (started 2026-12-05 22:22 JST)

Target: int6 A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b, contained verified-PASS 5,279.
Goal: integrate 3 merges (4 chains): w62 DTORCORE slices 1+2 (101 rows), w60 L312 test slice (+0 contained, body already in int6), w61 L88 carry (+1 contained) -> expected contained 5,381.
Local commits only, NO pushes. No viewer exe build. No ledger edits.
Smoke target: A:\tmp\s2t-int6, CARGO_BUILD_JOBS=2, real cargo C:\Users\metal\.cargo\bin\cargo.exe, cmd /c redirection.

Chains in order:
1. w62 tip 3e62c4d8152c0a5f63504c9ffede81a17fa95608 (GEN-DTORCORE slices 1+2; bs_simple_array_dtors.rs + lib.rs) — gamebryo_core expected 315 -> 323
2. w60 tip 133d98a1dfb11bc00201edefee871063ee03930c (L312, extra_data.rs test-only) — expected 323 -> 324 (+ set_health_percentage_stores_or_creates_when_absent)
3. w61 tip 8d5cb91e083676fe32717bc9dd093135b6e7b844 (L88, flag_predicates.rs) — expected 324 -> 325 (+ effect_chain_total_adds_and_subtracts_gated_items)

Progress:
- [x] Pre-state verified: int6 HEAD == e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b, branch port/int-20261205, porcelain clean, identity sofia-gros <sofiagros4@gmail.com>. Telemetry before: A: 122,530,230,272 B free (~113.7 GiB usable per brief scale / 122.5 GB), C: 34,872,541,184 B free (~32.5 GiB) — both above 30 GB floor. Chain tips verified in sibling trees: w62 HEAD == 3e62c4d, w60 HEAD == 133d98a, w61 HEAD == 8d5cb91, all clean (objects not yet in int6; merge script fetches from local sibling path and asserts FETCH_HEAD == tip).
- [x] Runners staged (ASCII): A:\Project\openfo3-re\staging\int29-test.ps1, int29-merge.ps1.
- [x] Baseline gamebryo_core smoke: 315 passed / 0 failed at e4ba0ba (matches brief). Name list captured: 315 names (scratch names-base.txt).
- [x] Merge 1 w62 CLEAN, no conflicts: merge commit 79a44b1074d4beb11a297d57f57ff6ef2bae5892 (bs_simple_array_dtors.rs +679 new, lib.rs +1 only). Smoke m1: fo3_gamebryo_core 323/0. Name delta vs baseline: exactly +8/-0 — slice1: destroy_buffer_releases_buffer_then_zeroes_in_order, destroy_buffer_with_null_buffer_writes_nothing_beyond_vtable, registry_matches_slice_census, scalar_deleting_destructor_flag_controls_self_release; slice2: slice2_ prefixed same 4. Zero lost.
- [x] Merge 2 w60 CLEAN, no conflicts: merge commit bc466cc5a8523f8f82a13fad7b6d32eaf109176e (extra_data.rs +58/-0 only). Smoke m2: fo3_gamebryo_core 324/0. Name delta vs m1: exactly +1/-0 — extra_data::health_percentage_setter_tests::set_health_percentage_stores_or_creates_when_absent. Zero lost.
- [x] Merge 3 w61 CLEAN, no conflicts: merge commit acfd3e1d5587c6a1ce7a1e7c583ca73732b63bfd (flag_predicates.rs +171/-0 only). Smoke m3: fo3_gamebryo_core 325/0. Name delta vs m2: exactly +1/-0 — flag_predicates::tests::effect_chain_total_adds_and_subtracts_gated_items. Cumulative vs baseline: +10/-0, zero names lost at every step.
- [x] Final crate smokes at final HEAD acfd3e1 (target A:\tmp\s2t-int6): fo3_esm 385/0 (348+9+1+6+8+5+6+2+0; first run's log was truncated by a VM service restart mid-SSH, re-run as tag final2 = full 385/0), fo3_combat 106/0 (103+3), fo3_nif 118/0, fo3_physics 24/0 (21+1+2), fo3_navigation 3/0, fo3_ui 220/0 (217+1+2), fo3_render lib 72/0 + integration 1/0 (doc-tests 0 passed / 1 ignored) = total 73 passed. All exactly match post-INT-28 baselines. Zero lost: the three merges touched ONLY fo3_gamebryo_core files (per-merge diff stats verified), and fo3_gamebryo_core itself was name-list verified at every step (+10/-0 cumulative).
- [x] FINAL: int6 HEAD acfd3e1d5587c6a1ce7a1e7c583ca73732b63bfd, tree clean (porcelain empty), 3 merge commits on e4ba0ba: 79a44b1074d4beb11a297d57f57ff6ef2bae5892 (w62), bc466cc5a8523f8f82a13fad7b6d32eaf109176e (w60), acfd3e1d5587c6a1ce7a1e7c583ca73732b63bfd (w61). Telemetry after: A: 123,794,231,296 B free, C: 34,873,995,264 B free (floors OK). W50 rule: A:\tmp\s2t-int6 DELETED (Test-Path False verified).
- [x] CONTAINED: 5,279 + 101 (DTORCORE slices 1+2 rows, newly contained via w62) + 1 (L88 row, body was absent from int6, now carried via w61) + 0 (L312 row — body already in int6, only its test/evidence basis was missing; w60 adds the test only) = 5,381. Coordinator's expectation CONFIRMED.
- No conflicts in any merge (disjoint files as expected). No pushes, local commits only. Viewer exe NOT built (EXE-24 is a separate lane). Ledgers NOT edited. No flagged tool output encountered.
