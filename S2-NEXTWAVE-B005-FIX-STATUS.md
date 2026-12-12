# S2-NEXTWAVE-B005-FIX — STATUS (VM fix lane)

Lane: S2-NEXTWAVE-B005-FIX. Run 2026-12-06. Target: clone `~/workspace/openfallout3/step2-scratch-nextwave-b005/work`, branch `nextwave-b005-draft`. Scope: exactly the 2 FAIL rows from S2-RA-NEXTWAVE-B005 (ledger-G187:4, ledger-G209:2). No PC work. Owner pre-authorization (2026-12-06 11:48 JST) covered git commits + scoped cargo under flock. **Both defects fixed, committed, tree clean.** Commits: `858eb0f` (G187:4), `5650924` (G209:2) on top of draft head 4341f28.

## Trace re-read (done before editing)
- G187:4 trace: loop body sets `projectedDistance.m_kHitPoint.m_vSeparatingNormal.w = DAT_0104da48` and `projectedDistance.m_fEarlyOutDistance = DAT_0104da48` each iteration. RA confirms canon literal = 3.402820018375656e+38F, bits 0x7F7FFFEE (hkpconvexlistagent3.cpp:795).
- G209:2 trace: `CALL ((Target570*)target)->Dispatch(&local, this, 0)` — second arg is `this` (filter self), while `ASN unk0c = owner` is a separate store. Port conflated them.

## Defect 1 — ledger-G187:4 (commit 858eb0f)
- Before: `iterative_linear_cast_rtm` (`havok_b005_collide_a2.rs`) built the projected collector with `separating_normal: [0,0,0, f32::MAX]` and `early_out_distance: f32::MAX` (bits 0x7F7FFFFF).
- After: module constant `HK_REAL_MAX_RESET: f32 = f32::from_bits(0x7F7F_FFEE)` (Japanese doc comment describing it as the canon hkReal-max reset value, explicitly distinct from `f32::MAX`; no decompiler identifiers in code/comments) used for both reset fields.
- New test `rtm_projected_collector_reset_uses_canon_hk_real_max_bits`: drives the RTM cast with a scripted cast seam, captures the projected collector's initial separating-normal w bits and early-out bits on the in-loop call, asserts both == independent literal `0x7F7F_FFEE`.
- Pre-fix verification: test run against the unfixed code FAILED — `left: 2139095039 (0x7F7FFFFF) vs right: 2139095022 (0x7F7FFFEE)`. Post-fix: ok.

## Defect 2 — ledger-G209:2 (commit 5650924)
- Before: `null_filter_record_and_dispatch` (`havok_b005_collide_b1.rs`) had no self-identity parameter; it called `dispatch(&record, owner_id, 0)`.
- After: new `self_id: usize` parameter (second parameter, receiver position, following the module's modelling style); dispatch now receives `self_id`; the `state.owner_id = owner_id` store (unk0c) is unchanged. Doc comment records the self/owner distinction.
- New test `null_filter_dispatch_gets_self_id_state_gets_owner`: independent literals — self 0x5E1F, owner 0x444, input 0x111, context 0x222, adjusted base 0x1000 (→ unk08 0x1014, unk34 0x1010), extra 0x333, info 0x1F0, size 0x30; asserts dispatch 2nd arg == 0x5E1F and `state.owner_id` == 0x444 plus all other record/state fields.
- Pre-fix verification: with the parameter added but the dispatch still passing `owner_id`, the test FAILED — `left: 1092 (0x444, owner) vs right: 24095 (0x5E1F, self)`. (Against the original signature the test also cannot compile — the parameter did not exist.) Post-fix: ok.

## Sibling-constant findings
- `f32::MAX` across all B005 modules (havok_b005_collide_a1/a2/a3, b1, b2, solver_a/b/c): exactly 2 hits, both the flagged RTM reset itself (a2.rs). No sibling function in the landed B005 code shares the reset pattern; nothing else changed.
- `mopp/splitter.rs:1102` also uses `f32::MAX`, but it is pre-existing non-B005 code (untouched by B005 commits b175f69/d30c493/4341f28) and is a split-offset sentinel, not the collector-reset pattern — out of scope, untouched.
- The 39 PASS rows, 39 holds, and the ScalarQuad8 model were not touched (diff = only the two files above, one function + tests each).

## Tests (final)
- `cargo test -p fo3_physics --lib` under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR `~/workspace/openfallout3/step2-scratch-nextwave-b005-fix/target`, toolchain 1.99.1: **60 passed / 0 failed** (58 baseline + 2 new). Full log: `step2-scratch-nextwave-b005-fix/final-test.log`.
- Warnings: 17 pre-existing warnings in the build (other crates/files); **0 warnings located in the two touched files**.
- File sizes after edits: a2.rs 396 lines, b1.rs 395 lines (repo 400-line rule respected; b1 briefly hit 406 and the new test was compacted to comply).

## Environment incidents (recorded, worked around)
- ~12:37–12:45 JST: /home/hatch-wide EDQUOT (os error 122) — all data writes under /home/hatch failed while the device showed 44G free (shared qgroup-style quota, apparently consumed by concurrent lanes); it cleared on its own. No execution-risk stop: work continued under the owner's pre-authorization once writes recovered.
- One stale-binary trap followed: cargo briefly considered the lib fresh and ran the pre-fix test binary (fingerprint state disturbed by the EDQUOT-interrupted runs). Resolved with `cargo clean -p fo3_physics` in the private target dir and a clean rebuild; all results above are from that rebuild or later.

## Final state
- Branch `nextwave-b005-draft` @ 5650924, working tree clean, ready for the light re-audit of the 2 rows.
