# S2-VV-66 STATUS — fix lane VV-66 (COMPLETE)

- Canon file: src/f3staging/f3blk_007c0000_o2.cpp; scope: 25 MISMATCH rows from RA-70. Row 007d6300 NOT touched (out of scope).
- Clone: ~/workspace/openfallout3/vv-66/clone via git clone --local from vv-52/clone (base HEAD 1a5a0c4), origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, identity sofia-gros <sofiagros4@gmail.com>. No push. Ledger NOT flipped (separate re-audit lane judges).
- Started 2026-12-07 19:55 JST; completed 2026-12-07 ~20:10 JST.
- FLAG NOTE: an exec result carrying this project's own git/clone output was flagged by an execution-risk check at setup. Per owner standing pre-authorization (2026-11-26, reaffirmed 2026-12-07), noted here; work continued, no foreign content run.
- Method: every row's canon body read in full from f3_decomp (extracted to ~/workspace/openfallout3/vv-66/canon/<va>.cpp) before editing.

## Per-row dispositions (24 fixed, 1 hold)
1. 007c2030 FIXED — orient_projectile now takes the object direction as &mut and normalizes it in place (translate still computed from the pre-normalization direction, as canon). Test updated to assert the in-place result.
2. 007c2620 FIXED — apply_to_object takes has_geometry; "geometry_data()" logged only when geometry present.
3. 007c2780 FIXED — fire_projectile logs the gate whenever ready, and the inner fire call whenever the gate passes (short-circuit order preserved).
4. 007c3f00 FIXED — hit_build takes weapon_kind_value; kind in the weapon branch = that value (canon: weapon kind query result), no longer hardcoded 1.
5. 007c4820 FIXED — uncull_update third return slot is Option<bool> carrying the self-cull decision directly (was Option<f32> Some(0.0)).
6. 007c4ea0 FIXED — attempt_impact logs the gate whenever eligible, regardless of the gate result.
7. 007c5260 FIXED — projectile_stick_process logs the cleanup sibling call when the contains gate holds but the stick block does not run (stick path still returns before it, as canon).
8. 007c8050 FIXED — assign_ref_slot stores (id, refs+1), applying the new-object incref. Test corrected: pinned Some((2,5)) -> canon Some((2,6)).
9. 007c9630 FIXED — cell_rebind takes has_field_f4/has_field_f8; rebind logs only when the field is present.
10. 007cba30 FIXED — ProcessDefaults2 now carries all reset fields (c0=0, c4=1.0, c8=1.0, cc/d0/d4/108=0.0, d8=1.0, point_fc=zero, f0/f4/f8=0, 11c=0.0, 110=false, 88=false, e0=0.0, ec=1.0, 138=0) plus the shared-float field.
11. 007cce80 FIXED — impact_effects decal loop skips a surface whose same-as-last flag is set.
12. 007d02e0 FIXED — queue_state_advance second distance comparison now in f32 (bound2 param f64 -> f32; no f64 widening). Note: the community-match canon text declares a double local for the bound; the float-arithmetic reading follows RA-70's element and the task brief.
13. 007d08a0 FIXED — SlowmoState carries the five globals (2 floats zeroed, 3 bools cleared, in canon order incl. the one cleared between the effect destroys); effect-B flags log gated on the create returning non-null (new effect_b_created input).
14. 007d2380 FIXED — input renamed point_differs_from_zero; apply sibling runs on the not-equal compare result (canon body line: if (m_24 point-not-equal zero-point) apply).
15. 007d2d10 FIXED — cached_float takes owner/global id values and passes them to the compute seam (was literal (0,0,0)); third arg stays 0.
16. 007d4c00 FIXED — counterattack_decision takes `now`; the LOS-fail path stores now into the timer field (was 0.0).
17. 007d68f0 FIXED — ranged_attack_update computes ready fresh per call (process_is_ready || actor_extra_ready, cleared when controller_check_holds); the persistent field is only a write-back of the local now.
18. 007d7b30 FIXED — load_options takes the read bool + both option values and returns the selected one (was the constant label "field14_from_options").
19. 007d91b0 FIXED — both dodge-request branches log request_set_origin_direction(origin, dist+256) after the request fill and before submit.
20. 007db060 FIXED — stream_rebind stores (id, refs+1) (same incref class as row 8).
21. 007db5c0 FIXED — query_via_temp_pointer takes check_result and returns it (was literal true).
22. 007db650 FIXED — input renamed current_differs_from_dest; manager set-point(destination) runs on the not-equal compare in the mode-1 pathing-fail tail.
23. 007dc450 FIXED — assign_refcounted stores (id, refs+1). Test corrected: Some((2,3)) -> Some((2,4)).
24. 007dc8b0 FIXED — searching-member break path no longer logs state_sibling(1) (canon breaks out of the switch).
25. 007de400 HOLD (value only; seam wired) — the f32::MAX substitution is removed: path_validity_recheck now takes limit_global_value as a seam value. The constant's concrete value is NOT determinable from available evidence: VA 0x01032adc lies in the original exe's .data section beyond its raw size (RVA 0xc32adc; .data raw ends at RVA offset 0x126800 of a 0x23579c virtual span) i.e. it is a runtime-initialized (BSS) global with no bytes in the file (verified on the identical local Fallout3.exe copies, md5 cca151916312...); the decomp corpus only reads it (extern) and names no initializer. Missing evidence: a runtime memory read of that address from the original executable after initialization, or the trace of the setter that initializes it. No value guessed.

## Tests corrected to canon values
- c.rs ref_slot_and_alpha: stored slot after assign (2,5) -> (2,6).
- n.rs misc_n: stored slot after assign (2,3) -> (2,4).
- p.rs orient_math: rewritten to assert the in-place normalization (input dir (0,0,2) -> stored (0,0,1); translate uses pre-normalization dir).
- g.rs sequences / h.rs misc_h / ap.rs counter_gate: call sites updated for new seam parameters (assertions extended for the new branches in g/h).

## Commits (on vv-66/clone, branch wv-b13, no push)
- 3c44c49 group 1: rows 007c8050, 007db060, 007dc450, 007c2030, 007c2780, 007c4ea0, 007c2620, 007c9630, 007c3f00, 007c4820
- 76fa914 group 2: rows 007c5260, 007cba30, 007cce80, 007d02e0, 007d08a0
- ec2fb67 group 3: rows 007d2380, 007d2d10, 007d4c00, 007d7b30, 007db5c0
- 08472ab group 4: rows 007d68f0, 007d91b0, 007db650, 007dc8b0, 007de400

## Tests
- Command: cargo test -p fo3_combat wv_b13 (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/vv-66/target, deleted after the run).
- Result read from log ~/workspace/openfallout3/vv-66/test-final.log: 146 passed / 0 failed (lib test binary; other binaries 0 tests). Same total as VV-52's verified baseline (146 passed / 0 failed).
