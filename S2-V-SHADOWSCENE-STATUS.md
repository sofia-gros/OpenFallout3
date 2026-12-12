# S2-V-SHADOWSCENE verification status
- Target: commit a71015e on A:\Project\openfo3-s2-w25 (port/s2-w25) — canon
  src/bsshader/shadowscenenode.cpp, 54 missing rows in
  crates/fo3_render/src/shadow_scene.rs (+ lib.rs registration).
- Audited file identity: PC worktree file SHA-256
  7320E76870E75DBD97941F43E5777BCD57588C8D8D3C480D5211F40EEC515C16 ==
  VM scratch copy audited element-by-element. Worktree clean, HEAD a71015e.
- Verdict 2026-12-05: **NOT flipped** — two independent grounds:
  (1) one named re-audit divergence (blend row), (2) scoped build FAIL
  (5 compile errors, all in the new file). Fix lane needed, then re-run.

## Independent re-audit (element level, vs ledger-G008 traces + f3_decomp bodies)
PASS (element-exact) for 53/54 rows, incl. all checklist groups:
- Ctor (00ae50f0): name "shadow scene node", bound radius 1, flags
  0x800|0x2000, fog range1/range2 500000, fog colours (0.5,0.5,0.5) ×2,
  flag1DC/flag1FC true, flag130/flag131 false, counts 0, two ambient
  entries + directional entry wrapping a light with ambient=diffuse=
  default colour. ✓
- Sun assignment (00ae1460): existing entry dropped; given light wrapped;
  none → fresh default directional light with ambient=diffuse=default
  colour. ✓
- Lighting aggregation: CalculateLightingAtPoint (00ae1d60) — cumulative
  total, ++count whenever total > 0 after each light, ambient/diffuse =
  brightest component of the ambient entry. ✓ Weighted (00ae1eb0) —
  count only on total increase, total += ambient_max × 0.25, direction
  factor = (unit(target−position) × 0.75)·unit(direction) + 0.25,
  clamp [0,1], invert (1 − factor), return factor × diffuse_max + total. ✓
- Blend (00ae2550) constants: main-light threshold DAT_010228a0 = 0.0
  (binary-verified, see below), 100-light cap, weight > 0.01 positive
  epsilon, attenuation clamp [0,1], 1000× negated-direction fallback in
  both the main-light branch and the no-positive-weight branch, result =
  point + direction. ✓ except the return value (below).
- Shadow-light reorder (00ae3600): anchors inserted at head / moved
  before head; iterate from primary anchor's next; fade ≤ 0.1 (f32
  0.10000000149011612) && distance < sort range → move before secondary
  anchor; fade ≥ 0.9 (0.8999999761581421) && distance < range → ratio
  (distance/range, or 1 − distance/range when fade ≤ 0) > 0.1 → move
  before secondary; otherwise non-detached entries move before primary
  (node-move for the pass's own light, plain move for others). ✓
- Cull (00ae61c0): manager elements' disabled flags saved + set, extra
  object marked; non-special && mode ∉ {1,3} → far groups culled with
  per-group light pass + state reset, children appended from index 4;
  else base append + near groups when mode ∈ {1,3} (far otherwise),
  light objects culled without the light pass; restore clears the flag
  only on previously-enabled elements and appends them; extra unmarked. ✓
- Containers: grow (0046eeb0) first alloc 4, ×2 up to 0x400, +0x400 above;
  overlap-safe move (005e30b0) forward/backward by dst<src / dst>src;
  remove_at shrink (005e4fb0) thresholds (cap>0x400: count ≤ cap−0x800;
  else count ≤ cap>>2) and new capacity (cap>0x800: cap−0x400; else
  cap>>1); RemoveRange (005fca80) m = min(count−start−n, n) tail copy,
  count −= n. ✓ (resize-path tail copy limited to the valid range —
  lane-flagged modelling difference, no effect inside the valid range.)
- BSMultiBound manager family: AddBound (00ae3810) no-object/disabled
  early-outs under lock; RemoveBoundByOwner (00ae5df0) first match only;
  flush (00ae39b0) defer→pending under lock, Refresh, visible cleared +
  first/last zeroed, Refresh again; membership pass (00ae4620) forward
  each item, flush only when the second flag is clear; add-to-pass-list
  (00ae4250) flag routes to the two lists, recursion counter decremented,
  lock owner cleared at zero. ✓
- Also spot-verified element-exact: set_shadow_enabled (00b20030),
  wrap_light kind/cache/attenuation-1.0 logic (00b20120),
  create_shadow_light (00ae3520), add_shadow_light dedupe on light-data
  identity + cached-flag copy + rebuild (00ae5ca0), refresh gate
  (00ae4190), membership rebuild incl. fade < 0.05 detach (00ae3ab0),
  light_affects_bound formula (00b1fe60), geometry-tree update
  (00ae32a0), process_target_if_eligible (00ae2490), stats shape
  (00ae2ff0).

## Named divergence (1 row)
- 00ae2550 blend direction — RETURN VALUE: canon returns `used > 0`
  (unsigned 0/1; ledger trace "RET used > 0", f3_decomp body
  shadowscenenode.cpp `return used > 0;`). The port's
  `blend_light_direction` returns `used`, the contributor count (can be
  > 1 in the blend branch), and its doc comment states that. All other
  elements of the row match. Row stays 中身が違う until the return is
  0/1 (or a caller-visible equivalence is proven).

## Boundary judgement spot-check (item 2)
- SPShader pass body (00ae2330): the skipped part is genuinely renderer
  submission — pRenderer->Begin / AddData / BeginPair / EndPair / Flush /
  End. The implemented selection logic matches canon element-for-element:
  enabled = property type == 1 (default-enabled when slot absent),
  use = enabled && data present (default-data count == 0 when slot
  absent), early end when an enabled slot's data count is 0, single /
  second-only / pair selection. Judgement SOUND.

## Clamp doubles (item 3) — verified from the binary
Read from the canon Fallout3.exe copy (work/p3/Fallout3.exe, PE section
mapping, image base 0x400000):
- DAT_01012060 (.rdata) = 0.0 (double, bytes 0000000000000000) — the
  blend attenuation lower clamp.
- _gModifierZero @ 0x00db38b0 (units.json symbol table) = 0.0 (double) —
  the weighted-lighting factor lower clamp.
- Also DAT_010228a0 (.rdata) = 0.0 — the blend main-light brightness
  threshold the port compares against 0.0. All three confirm the lane's
  readings.

## Modeled / unproven items (item 4) — disclosed, NOT proven
Confirmed present as named models in the port and flagged in the lane
report; none is claimed proven here:
- DEFAULT_LIGHT_COLOR = [1,1,1] for the runtime-initialised global
  DAT_011f4998 (used by ctor + sun fallback).
- Zero point modelled as Vec3::ZERO.
- Shadow sort range DAT_011ad834: lies in the .data BSS span (beyond the
  raw file data) → runtime-initialised; modelled as node field
  shadow_sort_range, default 0.
- Per-light weighted Evaluate body is absent from the decomp TU; the
  port reuses its attenuation core (evaluate_light_weighted). The
  aggregation around it is element-exact; the evaluation itself is
  modeled.
- Lane's further flags stand: stats ": " separator unproven; RTTI kind
  inference (+0xf4 point / +0xf5 directional; ambient kind for the
  always-affects test in light_affects_bound); dac0 fallback passes an
  empty scene list; ambient entry falls back to black when unset.

## Naming rule (item 5)
grep of the full diff (shadow_scene.rs 2714 lines + lib.rs hunk): no
FUN_ / DAT_ / Cls_ decompiler identifiers in code or comments. PASS.

## Scoped build+test (PC, windowless)
- Disk before build: A: 111 GB free / C: 32.65 GB free (floor 30 GB OK).
- CARGO_TARGET_DIR=A:\tmp\s2t-w25 (private), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, worktree
  A:\Project\openfo3-s2-w25 @ a71015e.
- cargo check -p fo3_render: **FAIL, exit 101** — 5 errors, ALL in the
  new file crates/fo3_render/src/shadow_scene.rs:
  - 784:36 E0599 no method `flatten` on Option<T>
  - 791:40 E0599 no method `flatten` on Option<T>
  - 1223:23 E0502 borrow of *geometry (immutable while mutable)
  - 1355:9 E0502 borrow of *object (mutable while immutable)
  - 2111:5 E0277 SceneObject: Default not satisfied
- cargo test -p fo3_render: **FAIL, exit 101** — lib does not compile;
  0 tests run, no pass/fail counts beyond compile failure.

## Required fix lane (then S2-V-SHADOWSCENE re-run)
1. Fix the 5 compile errors above in shadow_scene.rs.
2. blend_light_direction: return canon `used > 0` as 0/1 (row 00ae2550).
