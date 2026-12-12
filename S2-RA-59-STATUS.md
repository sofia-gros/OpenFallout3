# S2-RA-59-STATUS — re-examination (judge) lane RA-59 — FINAL

- Run: 2026-12-07 18:54–19:0x JST. VM + one read-only PC check (ssh-pc.sh, scoped findstr/dir on A:\Project\openfo3-int6).
- Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop occurred in this lane.
- Role: JUDGE only — no port code modified, no ledger flips by this lane. Evidence extracts: `ra-59/evidence.md`.
- Coordinator notices applied: the 「バグ修正済み」 classification (18:54/18:55/18:56/18:57 notices) was considered for every row — **no candidate is proposed**: row 1's divergence is a port-side mistake (never eligible), no row contains a NiSprintf-class element, and the canon null-dereference corners in rows 3–4 are not row divergences (all elements match where canon is defined).

## Verdict table

| VA | Function / canon file (chunk G008) | Verdict | Basis in one line |
|---|---|---|---|
| 00b111f0 | RaiseHighestBlurRadius / imagespacemanager.cpp | **STANDS — re-grounded** (ledger's recorded basis is FALSE; see below) | True counterpart `raise_highest_blur_radius` matches canon element-for-element; the ledger-paired body (post.rs `evaluate`) overwrites and diverges, exactly as the row's own difference field says |
| 00b21ba0 | ShadowSceneLight::AddShadowObject / shadowscenelight.cpp | **STANDS — re-grounded** (flip basis was substitution; body now exists in draft tree) | vv19 `add_shadow_object` matches canon element-for-element; RA-18 independently judged PASS |
| 00b5a5c0 | LightView::RenderFaces / shadowscenelight.cpp | **STANDS — re-grounded** (same as above) | vv19 `render_faces` matches canon element-for-element on defined paths; RA-18 independently judged PASS |
| 00ae2490 | ShadowProcessor::ProcessTargetIfEligible / shadowscenenode.cpp | **STANDS — re-grounded** (flip basis was substitution; body now exists in the integrated tree) | `process_target_if_eligible` in fo3_render/src/shadow_scene.rs matches canon element-for-element (two callee results field-modelled — flagged for coordinator ruling) |
| 00b11b50 | ImageSpaceManager::IsEffectActive / imagespacemanager.cpp | **STANDS — re-grounded** (flip basis was substitution; body now exists in the integrated tree) | `is_effect_active` in fo3_render/src/image_space_manager.rs matches canon element-for-element |

**No row is a bare FALSE PASS and no row is NEEDS-IMPLEMENTATION** — but every one of the five flips rested on a basis that has collapsed (a mis-paired body in row 1; "substituted by the engine replacement" with port_location `none` in rows 2–5). Each pass survives only because a real body now exists against which I performed the trace comparison below. The ledger records for all five rows must be corrected (re-point port_location/port_trace, clear the substitution/divergence difference texts); until the coordinator does that, the ledger on its face still asserts five passes on grounds the 100% rule does not accept.

## Row 1 — 00b111f0 RaiseHighestBlurRadius (imagespacemanager.cpp)

Canon (f3_decomp imagespacemanager.cpp:316-321; field identity from imagespacemanager_types_ImageSpaceManager.h:388, `m_fDoubleVisionStrength // +0x25C`):
1. read stored float at this+0x25c; 2. IF (afBlurRadius > stored) stored = afBlurRadius; 3. nothing else. Max-accumulation into a persistent manager field across all calls.

Ledger-paired port body — post.rs `ImageSpaceState::evaluate` (identical in vm-drafts/BASE and PC integrated tree A:\Project\openfo3-int6; line 142): inside the per-modifier loop, `p.fullscreen_blur = v.max(0.0)` — an **unconditional overwrite per sample**. The `.max(0.0)` clamps against zero only; it never compares against the previous value. A later modifier with a smaller radius lowers the result. Elements vs canon: the conditional store is absent; there is no read of a persistent highest register; the value is loop-local and recomputed per evaluate() call. **This body DIVERGES — the ledger's own difference field states exactly this, yet the row is 合格. The recorded basis of the flip is false.**

True counterpart in the current port code — fo3_render/src/image_space_manager.rs:1120 (present in BASE and in the PC integrated tree, same line):
`if blur_radius > self.double_vision_strength { self.double_vision_strength = blur_radius; }`
Element-for-element vs canon: one read of the stored field (double_vision_strength = canon +0x25C, verified), one `>` comparison, one conditional store, no other effects. **MATCHES.** Verdict STANDS on this body.

Two caveats the coordinator must carry:
- **Wiring**: `raise_highest_blur_radius` has no production caller (only its unit test, lines 1715-1716). Its canon caller — the IMAD blend function, ledger-S005 row 004c7dd0, which calls it with the lerped/scaled/[0,7]-clamped radius — is itself 関数がない未実装. So the divergence MECH-VAL spotted is **real in the live path**: today the shipped evaluate() overwrites. That divergence belongs to the caller/evaluation rows, not to this setter row's body — but nobody should read this verdict as "the blur behaviour is correct in the current build". It is not, until 004c7dd0's counterpart is implemented and calls the max-accumulating setter.
- **imagespacemanager.cpp completion (explicit, per brief)**: the file is one of the (b)-class completed files (ledger-G008: 51 合格 + 8 現代化層, no outstanding rows). On the re-grounded basis its completion is **not affected** — no implementation work is needed for this row, only the ledger record correction. If the coordinator instead rules that a pass must rest on its recorded pairing until re-recorded, then this row falls and **the file's completion is affected** until the record is re-pointed.
- Sibling flag (not judged): row 00b11240 RaiseBlurRadius (+0x2f0) has the identical recorded mis-pairing (post.rs evaluate, flipped 合格) while a matching body `raise_blur_radius` exists at image_space_manager.rs:1133. The coordinator should re-check it the same way.

## Row 2 — 00b21ba0 AddShadowObject (shadowscenelight.cpp)

Flip basis: legacy ledger 関数がない未実装 → current 合格 with port_location `none`, difference = "substituted by one directional shadow map pass in fo3_render/src/scene/mod.rs::render_shadow". No comparable body existed at audit time (port-main@2413b32). That basis is the audit-era substitution class and does not stand on its own.

Body now: vv19_shadow_walk.rs `add_shadow_object` (vm-drafts/vv-19 @ commit 43464fd; also in the ra-18 clone). My element comparison vs canon (shadowscenelight.cpp:38-71):
- save active_plane_mask → port saves `active` first ✓; restore on all paths (canon `done:` label) → port restores unconditionally at end ✓
- IF !((flags>>11)&1): bound = worldBound else default global; IF !distanceTest(bound, menuLight, 1.0f) skip → port: bit-11 gate, `world_bound.unwrap_or(default_bound)`, seam `test_light_distance(&bound, menu_light, 1.0)` → rejected flag skips the walk ✓ (canon reads menuLight before the bound defaulting; the read has no side effect, order not observable)
- node → iterate children in order, recurse only under predicate ((flags>>11)&1) || (bound present && radius != 0), all && !(flags&1) → port `should_recurse_child` (b055_shadow_light.rs:97) is exactly this predicate, including the radius-nonzero test and the bit-0 exclusion ✓
- else-if geometry → AddGeometry(geom-of-same-object) → port `else if has_geometry { seams.add_geometry(index) }` ✓
**MATCHES.** Independent concurrence: RA-18 judged this row (L245) PASS element-level. Open legs: (a) the vv19 files are **not yet in BASE or the PC integrated tree** (verified: no vv19* under int6 fo3_gamebryo_core/src) — integration pending; (b) the flip-gate test leg is not independently measured — VV-19 self-reports `cargo test -p fo3_gamebryo_core vv19` 10/10 at 43464fd, RA-18 was blocked from running tests by an execution-risk flag. shadowscenelight.cpp completion (19 合格 + 1 現代化層): not affected on the re-grounded basis.

## Row 3 — 00b5a5c0 LightView::RenderFaces (shadowscenelight.cpp)

Flip basis: same substitution history as row 2 (legacy 未実装 → 合格, port_location `none`).

Body now: vv19_render_faces.rs `render_faces` (same commit/trees as row 2). My element comparison vs canon (shadowscenelight.cpp:1134-1222):
- old = saved colour; mask = 0; renderer slot45(&old) ✓ — port identical order
- IF mode == 7: mask = water face mask; clear = (c, c, c, 1.0f); slot43(&clear) ✓
- FOR face 0..6: set-face call; texture-view face index = face; current face texture = faces[face]; bind group (7, texture group) ✓ — canon's FUN_00bd7200 / unk48 / unk30=unk4C[face] / FUN_00b6b8d0(7, …) in the same order
- face bit switch 0→1, 1→2, 2→4, 3→8, 4→16, 5→32 (canon order 1,0,3,2,5,4 — same mapping; b055 `face_bit` verified) ✓; IF !(bit & mask): update call first ✓ (canon FUN_00a59c60 precedes the mode branch)
- mode != 7 && scene present: IF accumulator refcount == 1 → inc-ref; register accumulator; finished flag = true; culling-list setup; accumulator swap (dec old if any, set, inc new); cull scene graph; render accumulator (…, 0); dec and clear ✓ — every element and its order present in the port
- mode == 7 && water present: prepare (0, 1.0f); cube texture = water cube texture; cull water scene ✓ — canon FUN_00b71360(0, unk134, 1.0f); unk130 = unk134->unk10C; CullScene(unk134)
- per-face finish call ✓ (canon FUN_00b6b790); final slot43(&old) ✓
**MATCHES on all defined paths**, with renderer/device calls seam-modelled (the established form for this file family). Canon null-dereference corners (null texture view; scene present but accumulator null) are not reproduced — canon is undefined there; no element diverges where canon is defined, so no special classification is proposed. Independent concurrence: RA-18 judged this row (L406) PASS. Same open legs as row 2 (integration pending; test leg not independently measured). shadowscenelight.cpp completion: not affected on the re-grounded basis.

## Row 4 — 00ae2490 ProcessTargetIfEligible (shadowscenenode.cpp)

Flip basis: legacy 未実装 → 合格 with port_location `none`, difference = "substituted by the Gamebryo shadow scene graph … one directional shadow map pass". Collapsed substitution basis.

Body now — **in the integrated tree**: fo3_render/src/shadow_scene.rs:2757 `process_target_if_eligible` (BASE and PC int6, same line). My element comparison vs canon (shadowscenenode.cpp:1663-1694):
- deref chain source+0xac → +0xc → object: port models as source.inner → object (None → early return; canon dereferences unconditionally — null is canon-undefined, not a divergence) ✓
- type = *(target+0x90) → target.target_type ✓; state = *(object+8) read once before the condition → object.state ✓
- condition, in canon order with the same short-circuit: type != 1 && type != 3 && state == 0 && (u16)(source+0xa8) > (u16)state → port: `target_type != 1 && target_type != 3 && state == 0 && source.threshold > state as u16` ✓
- acceptance test (canon: virtual call at vtable+0x9c with target+0x2c) → port reads the precomputed field `test_accepts` (documented in the port struct as "Result of the object's acceptance test callback"); state write accepted ? 1 : 2 into the same state field ✓
- IF accepted: walk the list at this+0x1e0 in order; for each item, only if *(item+0x40) == 1 evaluate CheckProcStateAndPlane(args, target, item); break at the first failure → port: `for item in check_list { if item.item_type == 1 && !item.check_passes { break; } }` — the check result is the precomputed field `check_passes`, read only for type-1 items (short-circuit), in order, break on first false ✓
**MATCHES** for every element that lives in this body. Flagged modelling decision for the coordinator: the two callee results are **field-modelled, not call-site seams** — weaker than the vv19 seam form. If the coordinator requires call-site presence of the acceptance test and the state-and-plane check, this row's verdict drops; under the modelling established across shadow_scene.rs, I judge it stands. shadowscenenode.cpp completion (54 合格 + 1 現代化層): not affected.

## Row 5 — 00b11b50 IsEffectActive (imagespacemanager.cpp)

Flip basis: legacy 未実装 → 合格 with port_location `none`, difference = "substituted by the wgpu WGSL post chain in fo3_render/src/post.rs". Collapsed substitution basis.

Body now — **in the integrated tree**: fo3_render/src/image_space_manager.rs:1480 `is_effect_active` (BASE and PC int6, same line). Canon (imagespacemanager.cpp:175-182): effect = pEffectList.m_pBase[index]; IF (effect) RET effect->IsActive(); RET false. Port: `match self.effects.get(index) { Some(Some(slot)) => slot.active, _ => false }`. Elements: index into the effect list ✓; presence (null) check → false ✓; present → the effect's active flag — canon IsActive() is virtual, and the base field it returns is `bIsActive` at +0x4 (offsetof static-asserted in the canon type headers); the port's `slot.active` models exactly that field ✓; out-of-range index → false in the port (canon would read out of bounds — undefined, out of scope). **MATCHES element-for-element.** imagespacemanager.cpp completion: not affected.

## What each row needs next (coordinator actions)

1. **All 5 rows — ledger record correction**: re-point port_location/port_trace to the bodies named above and clear the substitution/divergence difference texts. The passes stand only on the re-grounded traces in this file.
2. **00b111f0**: no implementation needed for the body. The live-path divergence MECH-VAL found is real and sits with the caller: implement ledger-S005 row 004c7dd0's counterpart so it calls `raise_highest_blur_radius` (today nothing calls it in production, and post.rs `evaluate` overwrites). Also re-check sibling row 00b11240 under the same mis-pairing pattern.
3. **00b21ba0 / 00b5a5c0**: integrate the vv19 files (currently only in vm-drafts/vv-19 @ 43464fd and the ra-18 clone; absent from BASE and PC int6) and close the test leg with an independent run of `cargo test -p fo3_gamebryo_core vv19` and `cargo test -p fo3_gamebryo_core b055` at 43464fd (RA-18's run was blocked; VV-19's 10/10 is self-reported).
4. **00ae2490**: coordinator ruling on whether field-modelled callee results (test_accepts / check_passes) satisfy the trace standard for this file family; if not, this row alone drops to FALSE PASS and shadowscenenode.cpp's completion is affected until the body is reworked to call-site seams.
5. **00b11b50**: nothing beyond the ledger correction.
