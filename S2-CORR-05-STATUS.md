# S2-CORR-05-STATUS — correction lane CORR-05 (step 2, 手順⑦の②) — FINAL

- Run: 2026-12-07 19:02–19:1x JST. VM + scoped read-only PC checks (ssh-pc.sh, findstr on single directory A:\Project\openfo3-int6\crates\fo3_render\src).
- Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop occurred in this lane.
- Basis: RA-59 re-audit (S2-RA-59-STATUS.md, ra-59/evidence.md). No verdict changed. No port code modified. Nothing pushed.
- Reflect dir: step2-verify-coord/ledger-reflect-73/ — backup-before/ledger-G008.tsv.corr05-pre, reflect_corr05.py, change_log_corr05.tsv (full before/after per field), reflect_corr05.log.

## Assignment 1 — record corrections: DONE

All 5 rows are in ledger-G008.tsv. For each: field 3 (port_location), field 6 (port_trace) and field 7 (difference) corrected to the body RA-59 actually verified; fields 0,1,2,5 preserved verbatim; field 4 (verdict 合格) unchanged.

| VA | port_location before → after |
|---|---|
| 00b111f0 | `port-main/crates/fo3_render/src/post.rs ImageSpaceState::evaluate (BNAM sample)` → `crates/fo3_render/src/image_space_manager.rs:1120 ImageSpaceManager::raise_highest_blur_radius (integrated tree: vm-drafts/BASE and PC openfo3-int6, same line)` |
| 00b21ba0 | `none` → `vm-drafts/vv-19 @43464fd crates/fo3_gamebryo_core/src/vv19_shadow_walk.rs add_shadow_object (+ b055_shadow_light.rs:97 should_recurse_child) - NOT yet in BASE or PC openfo3-int6, integration pending` |
| 00b5a5c0 | `none` → `vm-drafts/vv-19 @43464fd crates/fo3_gamebryo_core/src/vv19_render_faces.rs render_faces (+ b055_shadow_light.rs:169 face_bit) - NOT yet in BASE or PC openfo3-int6, integration pending` |
| 00ae2490 | `none` → `crates/fo3_render/src/shadow_scene.rs:2757 process_target_if_eligible (integrated tree: vm-drafts/BASE and PC openfo3-int6, same line)` |
| 00b11b50 | `none` → `crates/fo3_render/src/image_space_manager.rs:1480 ImageSpaceManager::is_effect_active (integrated tree: vm-drafts/BASE and PC openfo3-int6, same line)` |

port_trace for each row was rewritten from the actual verified body (read directly from BASE / vv-19 sources by this lane). Difference texts: the false substitution texts (rows 2–5) and the mis-paired-body divergence text (row 1) were replaced with CORR-05-tagged correction notes stating RA-59's element-for-element MATCH, plus the honest open legs each row carries:
- 00b111f0: the post.rs `evaluate` overwrite divergence is real but belongs to the caller/evaluation path (canon caller = ledger-S005 row 004c7dd0, still unimplemented); the setter has no production caller yet (unit tests only).
- 00b21ba0 / 00b5a5c0: vv19 files not yet integrated into BASE or PC int6; test leg is VV-19 self-reported only.
- 00ae2490: field-modelled callee flag + the NO-PRODUCER finding below.
- 00b11b50: nothing open (out-of-range index → false vs canon out-of-bounds read = undefined behaviour, out of scope).

### Recount proof (from reflect_corr05.log, machine-checked in the same run)

- Global verdict distribution before == after, byte-identical dicts: 合格 7572 → 7572 (delta 0), total rows 81851 → 81851, every other verdict count unchanged.
- Machine diff vs backup: exactly the 5 target rows changed; in each changed row only fields [3, 6, 7] moved; verdicts identical (script aborts otherwise).
- Per-file census after: imagespacemanager.cpp 51 合格 + 8 現代化層; shadowscenelight.cpp 19 合格 + 1 現代化層; shadowscenenode.cpp 54 合格 + 1 現代化層 — all unchanged, so the three files' completions are unaffected.

## Assignment 2 — producer investigation for 00ae2490: NO PRODUCER

Definite answer: **NO PRODUCER EXISTS.** The row's behaviour is not reproduced end-to-end; CORR-05 reports it to the coordinator as a **FALSE-PASS CANDIDATE**. Its verdict was NOT changed by this lane (record correction only, with the finding written into the row's difference field).

Evidence (integrated tree, both copies checked):
- The two fields are plain data: `EligibilityObject.test_accepts` (fo3_render/src/shadow_scene.rs:2142, doc: "Result of the object's acceptance test callback") and `EligibilityListItem.check_passes` (:2157). Both structs derive `Default`, so both fields default to `false`.
- Grep over all BASE crates (`test_accepts|check_passes`): the only hits are the two declarations and the two reads inside `process_target_if_eligible` (:2773, :2777). No assignment, no struct-literal construction, anywhere.
- `process_target_if_eligible` itself has **no caller** anywhere in the BASE crates — the eligibility pass is not on any live path at all.
- PC openfo3-int6 check (scoped findstr over crates/fo3_render/src/*.rs): identical result — declarations + the two reads only.
- The canon callees have no port counterparts to be called from: the state-and-plane check's own ledger row (00c47150, ledger-G347, staging file) is 関数がない未実装 with port_location `none`; the acceptance test (canon: virtual call at vtable+0x9c on the judged object) has no port function either. So there is no seam or producer anywhere that computes either result with the canon callees' traces — the state-splitting convention's required "computation exists somewhere and is called" is not met for either field.
- Consequence if ever wired with default data: `test_accepts = false` would always write state 2 (rejection) and the check-list walk would never run — the canon behaviour (acceptance test actually evaluated per target, plane check actually evaluated per type-1 item) is absent.

## For the coordinator

1. 00ae2490 is a false-pass candidate on the producer ground above (in addition to RA-59's field-modelling flag). Ruling and any verdict change are the coordinator's; shadowscenenode.cpp's completion (54 合格 + 1 現代化層) is affected if the row drops.
2. Unchanged carry-overs from RA-59: integrate vv19 (00b21ba0/00b5a5c0) + independent test leg; implement ledger-S005 row 004c7dd0's counterpart so it calls `raise_highest_blur_radius`; re-check sibling row 00b11240 (same mis-pairing pattern, not in this lane's assignment).
