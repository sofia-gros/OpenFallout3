# S2-RR-SHADOWSCENE status — per-row RE-REVIEW of SHADOWSCENE after RULE VIOLATION #2

- Lane: S2-RR-SHADOWSCENE (VM, read-only review; NO builds, NO tests, NO
  code changes, NO flips — the coordinator applies re-flips from the
  certified lists below).
- Scope: the 54 ledger-G008 "missing" rows of src/bsshader/shadowscenenode.cpp
  flipped wholesale by S2-BATCH-4 (w25 @ 88fa58e) and REVERTED to pending
  under RULE VIOLATION #2 (rule-guard 2026-12-05 01:19 JST; see the
  correction entry at the top of Per-file state in STEP2-STATUS.md).
- Records read in full:
  - S2-V-SHADOWSCENE-STATUS.md — independent element re-audit at a71015e:
    PASS (element-exact) for 53/54 rows incl. all checklist groups; ONE named
    divergence (blend row 00ae2550 return value); a "Modeled / unproven —
    disclosed, NOT proven" list (item 4); a boundary-judgement SPOT-CHECK
    (item 2, row 00ae2330); and an "Also spot-verified element-exact" list
    of 10 rows.
  - S2-RA-SHADOWSCENE-R-STATUS.md — scoped re-audit of FIX1 88fa58e: PASS on
    all 6 scoped items; blend row 00ae2550's return is now `u32::from(used > 0)`,
    element-exact. Scoped to the FIX1-changed elements ONLY; it does not
    clear any modelled/unproven item of S2-V item 4.
  - S2-W2-SHADOWSCENE-STATUS.md + S2-W2-SHADOWSCENE-FIX1-STATUS.md — lane
    flags (9 unproven/flagged items) and the FIX1 disposition.
  - S2-BATCH-4-STATUS.md — build/test evidence STANDS at w25 @ 88fa58e:
    `cargo check -p fo3_render` exit 0; `cargo test -p fo3_render` exit 0,
    42 passed / 0 failed / 1 ignored. No re-review finding touches it.
- Gate applied (UNPROVEN-MARKER GATE, strict): a row re-flips ONLY if the
  record proves EVERY element (independent re-audit). Any row whose record
  carries an unproven / modelled / modeled / disclosed / not-element-proven
  item, OR that was only spot-verified / spot-checked (not covered by the
  full element-exact audit), STAYS PENDING with the item named. When in
  doubt, the row stays pending.

## Counts

- **RE-FLIP: 33 rows**
- **STAY PENDING: 21 rows**
- Total: 54 rows (33 + 21 = 54 ✓)

## (a) RE-FLIP list — 33 rows, every element proven

Proof basis for every row below, unless a group citation is given:
S2-V-SHADOWSCENE-STATUS.md, "Independent re-audit (element level, vs
ledger-G008 traces + f3_decomp bodies): PASS (element-exact) for 53/54 rows"
(the sole exception in that PASS was the blend return, row 00ae2550 — not in
this list), at the file identity verified there (PC worktree SHA-256 ==
audited copy, HEAD a71015e), carried to 88fa58e by S2-RA-SHADOWSCENE-R
(FIX1 diff contains exactly the 6 scoped items, none touching these rows),
plus the standing S2-BATCH-4 build/test PASS at w25 @ 88fa58e. None of
these rows is touched by any item in S2-V's "Modeled / unproven" list, by
any S2-W2 lane flag, or by the spot-verified / spot-check lists.

Checklist-group rows (explicit per-group element enumeration in S2-V):
- 0046eeb0 — Containers group ✓: grow, first alloc 4, ×2 up to 0x400,
  +0x400 above (S2-V "Containers").
- 005e30b0 — Containers group ✓: overlap-safe move, forward/backward by
  dst<src / dst>src (S2-V "Containers").
- 00ae3810 — BSMultiBound manager family ✓: AddBound no-object/disabled
  early-outs under lock (S2-V "BSMultiBound manager family").
- 00ae39b0 — BSMultiBound manager family ✓: flush defer→pending under lock,
  Refresh, visible cleared + first/last zeroed, Refresh again.
- 00ae4250 — BSMultiBound manager family ✓: add-to-pass-list, flag routes
  to the two lists, recursion counter decremented, lock owner cleared at zero.
- 00ae4620 — BSMultiBound manager family ✓: membership pass, forward each
  item, flush only when the second flag is clear.
- 00ae5df0 — BSMultiBound manager family ✓: RemoveBoundByOwner, first
  match only.
- 00ae61c0 — Cull group ✓: disabled flags saved + set, extra object marked;
  non-special && mode ∉ {1,3} → far groups culled with per-group light pass
  + state reset, children appended from index 4; else base append + near
  groups when mode ∈ {1,3} (far otherwise); light objects culled without
  the light pass; restore clears the flag only on previously-enabled
  elements and appends them; extra unmarked (S2-V "Cull").

Remaining rows (blanket element-exact PASS above; no modelled, unproven,
disclosed, or spot-only item attaches to any of them):
- 007fbf10 — indexed entry accessor (index in [0, count) → item, else 0).
- 00827b20 — global initialise call-through.
- 00865560 — global object singleton accessor (returns the global's address).
- 00ae1370 — FindFirstMatch scan (first predicate match from start, else −1).
- 00ae15c0 — GetListItemAt (index ≥ count → 0; else walk to index).
- 00ae1600 — active-item count (id != 0xff sentinel skip).
- 00ae1780 — AssignRefObject, first slot (release old / retain new, no-op on same).
- 00ae17d0 — AssignRefObject, second slot (identical element logic).
- 00ae1820 — first marked list entry cursor walk.
- 00ae1870 — free-list pop-first-marked entry.
- 00ae18c0 — per-light texture release + mark pass over the light list.
- 00ae1940 — ClearShaderPropRefs call-through per light.
- 00ae19c0 — ProcessNodeChildren (geometry → validity check, node → recurse).
- 00ae1a30 — node-children processing via scene-node resolution.
- 00ae1a60 — scene-node entry into the children process.
- 00ae1c90 — apply-candidates-to-geometry (chain absent → pass; type word
  −1 or outside 1..=11 → fail; success flags lights-applied).
- 00ae1d30 — keyed item accessor of the light-data array.
- 00ae2c10 — UpdateShadowLights pass.
- 00ae2ca0 — CallItemMethodByKey dispatch.
- 00ae2e10 — CheckBoundAndChildren (bound/disabled/not-node fail; switch →
  active child only; geometry → candidate application).
- 00ae2f10 — owner ref-object assignment (FUN_00b5c6e0 shape).
- 00ae3860 — RemoveLightFromNode.
- 00ae4100 — membership shell pass (FUN_00b5d270 shape).
- 00ae55a0 — node destructor.
- 00ae5eb0 — AddObject.

## (b) STAY-PENDING list — 21 rows, unproven/modelled/spot items named

Modelled / unproven elements (S2-V item 4 "Modeled / unproven — disclosed,
NOT proven" + the S2-W2 lane flags it confirms):
- 00ae50f0 (ctor) — DEFAULT_LIGHT_COLOR = [1,1,1] is a MODELLED substitute
  for the runtime-initialised global DAT_011f4998, used by the ctor for the
  two ambient entries + directional entry's light colours (S2-V item 4;
  S2-W2 flag 1).
- 00ae1460 (sun assignment) — same DEFAULT_LIGHT_COLOR model: the none →
  fresh default directional light fallback sets ambient = diffuse from
  DAT_011f4998, whose runtime value is unproven (S2-V item 4; S2-W2 flag 1).
- 00ae1630 (cull-state pass) — zero point MODELLED as Vec3::ZERO: the trace
  passes NiPoint3::ZERO to the bound test; the zero-point constant is a
  runtime-initialised global whose value is unproven (S2-V item 4;
  S2-W2 flag 1).
- 00ae2550 (blend direction) — zero point MODELLED as Vec3::ZERO: the body
  initialises `direction = NiPoint3::ZERO` and derives `maximum` from a
  ZERO point's components (ledger-G008 trace). The FIX1 return-value fix
  IS proven (S2-RA-SHADOWSCENE-R item 1: return now `used > 0` as 0/1,
  element-exact), and all blend constants are binary-verified — but this
  one modelled element keeps the row pending under the strict gate.
- 00ae1d60 (CalculateLightingAtPoint) — ambient entry fallback: canon reads
  the ambient entry's wrapped light data; the port falls back to black when
  unset — a disclosed lane flag standing in S2-V item 4 ("ambient entry
  falls back to black when unset"). The aggregation elements themselves
  are element-exact; the fallback element is not proven.
- 00ae1eb0 (weighted lighting) — per-light weighted Evaluate body is absent
  from the decomp TU; the port reuses its attenuation core
  (evaluate_light_weighted). The aggregation around it is element-exact;
  the evaluation itself is MODELLED (S2-V item 4; S2-W2 flag 3).
- 00ae3600 (shadow-light reorder) — shadow sort range DAT_011ad834 lies in
  the .data BSS span (runtime-initialised); MODELLED as node field
  shadow_sort_range, default 0 (S2-V item 4; S2-W2 flag 2). Every comparison
  in the row reads this range.
- 00ae2ff0 (light stats) — stats ": " separator UNPROVEN (format helpers
  live in another TU) (S2-V item 4; S2-W2 flag 4). Also spot-verified only
  (below).
- 00b1fe60 (light_affects_bound) — RTTI kind inference: the ambient kind
  used for the always-affects RTTI test is INFERRED, not proven (S2-V
  item 4; S2-W2 flag 5). Also spot-verified only (below).
- 00b20120 (wrap_light) — RTTI kind inference: +0xf4 = point kind /
  +0xf5 = directional kind are INFERRED (S2-V item 4; S2-W2 flag 5). The
  kind/cache/attenuation-1.0 logic itself was spot-verified only (below).
- 005e4fb0 (remove_at) — resize-path tail copy limited to the valid range:
  a lane-flagged MODELLING difference recorded in S2-V's Containers group
  (canon copies count−1 elements incl. the stale tail; the port copies
  only the valid range). "No effect inside the valid range" is a judgement,
  not element proof.
- 005fca80 (RemoveRange) — same tail-copy model: RemoveRange/remove_at tail
  copy limited to the valid range (S2-W2 flag 6).
- 00ae4330 (collect_and_apply_lights, the dac0 body) — two modelled items:
  (i) the predicate-branch fallback passes an empty scene list where canon
  reinterprets the list argument (S2-V item 4; S2-W2 flag 8); (ii) the
  TestBound/Accum sphere formulas are MODELLED on the b9dae0 shape /
  standard bound merge (S2-W2 flag 7), and this row's trace is the caller
  of TestBound/Accum per item.

Spot-verified / spot-check ONLY (S2-V records these as "Also spot-verified
element-exact" or, for 00ae2330, a boundary-judgement spot-check — not the
full element-exact audit; under the strict gate that is not per-element
proof). Rows already listed above for modelled items are not repeated:
00ae2ff0, 00b1fe60, 00b20120.
- 00ae2330 (SPShader pass) — S2-V item 2 is a boundary-judgement
  SPOT-CHECK only (selection logic matched; the skipped renderer-submission
  part judged genuinely modernisation-side). No full element audit.
- 00ae2490 (process_target_if_eligible) — spot-verified only.
- 00ae32a0 (geometry-tree update) — spot-verified only.
- 00ae3520 (create_shadow_light) — spot-verified only.
- 00ae3ab0 (membership rebuild, incl. fade < 0.05 detach) — spot-verified only.
- 00ae4190 (refresh gate) — spot-verified only.
- 00ae5ca0 (add_shadow_light: dedupe on light-data identity + cached-flag
  copy + rebuild) — spot-verified only.
- 00b20030 (set_shadow_enabled) — spot-verified only.

## Notes for the coordinator

- The S2-BATCH-4 build/test PASS at w25 @ 88fa58e stands for the whole
  scope; pending rows above lack only per-element proof, not build evidence.
- No row was flipped by this lane. Totals in STEP2-STATUS.md are unchanged
  by this lane; the coordinator applies the 33 re-flips.
- S2-RR-SHADOWSCENE done (VM, read-only).
