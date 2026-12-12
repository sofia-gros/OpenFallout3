# S2-RA-SHADOWSCENE-FIX status — VM scoped independent element re-audit (READ-ONLY)

- Lane: S2-RA-SHADOWSCENE-FIX (VM, read-only; NO builds, NO tests, NO
  code changes, NO flips — verdicts only).
- Scope: exactly the 8 MISMATCH rows of S2-RA-SHADOWSCENE-FULL, fixed by
  S2-W2-SHADOWSCENE-FIX.
- HEAD audited: **w25 @ 88b741097d7d052360d9244ed5cc78fbcd8074d1**
  (branch port/s2-w25, base 88fa58e; verified via PC git through
  ssh-pc.sh: log/status clean, `git diff --stat 88fa58e..88b7410` =
  crates/fo3_render/src/shadow_scene.rs only, +116/−62).
- Evidence: full PC `git diff` (saved in scratch), the new file read in
  full at the changed functions, ledger-G008 canon traces, the prior
  audit record S2-RA-SHADOWSCENE-FULL-STATUS.md, and **independent
  disassembly of Fallout3.exe** (VM copy in playercam-work/) for every
  row where record and code could disagree: Evaluate @0xb1e0c0, the
  lighting tails @0xae1d60 / @0xae1eb0, light_affects_bound @0xb1fe60,
  wrap_light @0xb20120, the sort-range global, and the clamp doubles.
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-shadowscene-fix/
  (diff.txt, dis_b1e0c0.txt, dis_ae1d60.txt, dis_ae1eb0.txt,
  new_shadow_scene.rs copy).

## Counts

- **PASS: 7** — 005e4fb0, 00ae1d60, 00ae3600, 00ae2ff0, 00ae4330,
  00b1fe60, 00b20120
- **MISMATCH: 1** — 00ae1eb0 (one element only; see below)
- UNPROVEN: 0 of the 8. Total 8 ✓

## Per-row verdicts

- **005e4fb0 (remove_at, resize path) — PASS.** Ledger-G008 trace:
  second copy = (new+index ← data+index+1, **count − 1** elements).
  New code: `second_count = self.count - 1`, copied from
  `data[index+1 ..]` into `new_data[head..]`. The two clamps
  (destination extent, source extent) bind only where the canon raw
  copy itself would write/read outside its own allocation: in every
  shrink scenario where canon stays in-bounds (head + count−1 ≤
  new_capacity and index+count ≤ capacity), copy_len == count−1
  exactly. count == 0 (usize count−1) and index ≥ count are canon
  crash/UB paths (raw copy of −1 / out-of-range elements), crash-path
  representation only. All other elements (thresholds cap > 0x400 /
  count ≤ cap − 0x800 / count ≤ cap>>2, new capacity cap − 0x400 /
  cap>>1, first copy, count−−, non-resize path) unchanged by the diff
  and element-exact per the prior audit.
- **00ae1d60 (CalculateLightingAtPoint) — PASS.** Independently
  re-disassembled @0xae1d60: tail @0xae1dce loads this+0xe0
  unconditionally, light = [entry+0xf8], ambient at light+0xc8..0xd0,
  diffuse at +0xd4..0xdc, brightest-component maxima, no null check.
  New code reads `self.directional_light` (the entry set_sun_light
  writes and the ctor wraps with the default light — verified at new
  file lines 1826 / 1903–1911) and dereferences its light via
  `expect(...)`, mirroring the unchecked dereference; the black
  fallback is gone. Aggregation loop unchanged (was element-exact:
  total += ComputeLightAttenuation(point, ignore); ++count when
  total > 0.0 — binary @0xae1da5/@0xae1db2–0xae1dc3 confirms).
- **00ae1eb0 (weighted lighting) — MISMATCH, one element.**
  Everything else is element-exact against my own disassembly of
  Evaluate @0xb1e0c0 and the caller @0xae1eb0:
  - Early-outs in canon order: light == ignore (@0xb1e0cc cmp
    [entry+0xf8] vs the stack argument), entry +0xec == 1
    (shadow-enabled), light flags +0x30 bit 0 (detached) — port order
    and conditions identical.
  - Brightest = max of dimmer (+0xc4) × diffuse (+0xd4/+0xd8/+0xdc)
    components — port identical.
  - Cached attenuation: +0xc = 1.0 unconditionally (@0xb1e164); only
    when +0xf4 (point flag) is non-zero (the `je @0xb1e1d7` on the
    @0xb1e0ed cmpb) it becomes 1 − clamp01(|position − light
    position| / radius)^2, radius = light+0xe0, clamp via max(0)/min(1)
    calls — port identical (port `data.radius`, `is_point_light`).
  - Direction factor: **the implementation lane's binary-over-shorthand
    judgement is VERIFIED CORRECT.** The binary normalises
    (target − position) (@0x468d00 call @0xb1e207 area: vector built
    @0xb1e1d7–0xb1e1fb) and (position − light position), negates the
    first (fchs @0xb1e211–0xb1e227), and dots them:
    (−unit(target − position)) · unit(position − light position),
    clamped against the doubles at 0xdb38a8 / 0xdb38b0 — which I read
    from the binary myself: **1.0 and 0.0**. The prior record's
    shorthand ("dot of the light's negated direction") does not match
    the binary; the code follows the binary. Port identical.
  - Sun tail: caller @0xae1f53 reads this+0xe0 unconditionally (same
    +0xf8/+0xc8 dereference); port now reads the sun entry with
    `expect`, same fix as 00ae1d60 ✓. Caller passes its own last
    parameter straight through as Evaluate's ignore argument
    (@0xae1efb push of the 0x5c stack slot; Evaluate ret $0x1c = 3+3+1
    argument dwords) ✓ (see seam 1).
  - **The one differing element — the final write-back to entry+0xc
    (port `last_attenuation`):** canon, after computing
    attenuation × factor × brightest, stores the **product** back
    into +0xc (@0xb1e2bb–0xb1e2ce: `flds 0xc(%esi); fmuls factor;
    fmuls brightest; fsts 0xc(%esi)`). The port sets
    `entry.last_attenuation = attenuation` and returns
    `last_attenuation * factor * brightest` **without** writing the
    product back, so after the call the entry's cached field holds
    the bare attenuation where canon holds the full product. The
    return value is identical, and the field has no reader anywhere
    in the workspace (PC `git grep` over all crates: zero hits
    outside shadow_scene.rs, and inside the file it is only written /
    returned by compute_light_attenuation) — but under the 100%
    element rule an assignment difference is a difference, and the
    port's own compute_light_attenuation (the sibling body) does
    perform the analogous product write-back (line 398), so the
    representation is available. Correction: end
    evaluate_light_weighted with
    `entry.last_attenuation = entry.last_attenuation * factor * brightest; entry.last_attenuation`
    (or equivalent). One-line fix; no other element of the row moves.
- **00ae3600 (shadow-light reorder) — PASS.** Only change:
  `shadow_sort_range: 0.0 → 1.0` in ShadowSceneNode::new. I re-read
  the binary myself: VA 0x1067b74 is file-backed .data (file offset
  0xb44200 + (0x1067b74 − 0xf46000)), bytes 0000803f = **1.0f** ✓.
  The field's only reader is the reorder function itself (line 2327),
  i.e. this row. All other elements unchanged (were element-exact).
- **00ae2ff0 (light stats) — PASS.** Only change: the two format
  strings now `"light count = {}"` (count as u16) and
  `"shadow light count = {}"` (i32), matching the binary format
  strings "%s = %hu" / "%s = %d" verified in the prior audit
  (helpers @0x847ce0 / @0x847d30). Counting elements unchanged.
- **00ae4330 (collect_and_apply_lights) — PASS.** Ledger trace: the
  non-bound branch calls FUN_00b5b260(obj, apList, a3, pA, pB) /
  FUN_00b5c490(obj, apList, a3, pA, pB) — the caller's list AND both
  containers go to both callees; pA/pB are computed at the top,
  before the abTestBound branch. New code: new `scene_lights`
  parameter forwarded to both callees (was `&[]`), and owner_a /
  owner_b now computed before the branch and forwarded in the
  via-shader branch too (previously None, None). Callee signatures
  (object, scene_lights, owner_a, owner_b) match the trace's call
  shape. Bound branch unchanged.
- **00b1fe60 (light_affects_bound) — PASS.** Independently
  re-disassembled: @0xb1fe7b `cmp eax, 0x108f468` on the GetRTTI
  result, returning true on equality — 0x108f468 is the
  NiDirectionalLight RTTI object (prior audit's ctor identification:
  direction triple (1,0,0), type byte 3). Port now returns true for
  LightKind::Directional (was Ambient). All other elements (default
  substitution, offset delta, length − radius·scale < light radius)
  unchanged and element-exact.
- **00b20120 (wrap_light) — PASS.** Independently re-disassembled
  @0xb20120: +0xf4 stored from `cmp eax, 0x108f498` (NiPointLight,
  unchanged in port), +0xf5 stored (@0xb201f2 / @0xb20200) from
  `cmp eax, 0x1090974` @0xb201e0 (NiAmbientLight per the prior
  audit's ctor identification: size 0xf0, type byte 0). Port now
  sets the flag from kind == Ambient (was Directional); the
  None-light path yields false, matching the trace's
  `apLight && IsKindOf(...)`. The +0xf4 point branch (cached-position
  copy when the cached flag is set, else constant attenuation = 1.0)
  is unchanged and matches the trace element-for-element.

## The three flagged seams — all NON-BLOCKING

1. **00ae1eb0 signature change** (`flags: i32` →
   `ignore: Option<&LightRef>` on calculate_lighting_weighted /
   evaluate_light_weighted): NON-BLOCKING, and in fact required by
   the binary. The ledger's "int flags" is decomp typing of the
   caller's last parameter; the binary caller @0xae1eb0 pushes that
   parameter verbatim as Evaluate's 7th stack dword, and Evaluate
   compares it against the entry's light pointer (@0xb1e0cc). An i32
   cannot represent that comparison. PC `git grep` over all crates
   confirms no caller of either function exists outside
   shadow_scene.rs, so no other row's call site is affected. (The
   row's MISMATCH verdict above rests solely on the unrelated
   last_attenuation write-back element, not on this seam.)
2. **00ae4330 parameter addition** (`scene_lights: &[ShadowLightRef]`
   on collect_and_apply_lights): NON-BLOCKING. The canon signature
   (ledger trace) has the list argument apList; the old port had
   dropped it and substituted `&[]` — the addition restores the
   canon argument rather than inventing one. No callers anywhere in
   the workspace (PC git grep: zero outside the file). The
   simultaneous via-shader container forwarding is not scope creep:
   the trace passes pA/pB to FUN_00b5c490 exactly as to
   FUN_00b5b260, so aligning it is part of this row's correction.
3. **00b20120 field rename** (is_directional_light →
   is_ambient_light): NON-BLOCKING. The old name stated the wrong
   semantics; the binary proves the +0xf5 flag is IsKindOf(
   NiAmbientLight). The field has no readers outside wrap_light /
   new (PC git grep over all crates: zero hits for either name
   outside shadow_scene.rs; inside, only the field declaration,
   the new() initialiser, and wrap_light). Consumers
   (create_shadow_light, set_sun_light, ctor) call wrap_light
   itself, whose other elements are untouched.

## UNPROVEN rows untouched — CONFIRMED

00ae50f0 (ctor) and 00ae1460 (sun assignment) share the unproven
default-colour element (runtime value written to the NiColor global
at 0x108f450). The diff contains **no hunk** in set_sun_light's body
and no hunk touching DEFAULT_LIGHT_COLOR or the ctor's default-light
construction; the only hunk inside ShadowSceneNode::new is the
shadow_sort_range line (00ae3600's own element). Both rows remain
exactly as audited — still UNPROVEN, neither improved nor regressed.

## Flipped-row safety — CONFIRMED

- The diff touches one file and only the functions/fields of the 8
  rows (15 hunks, enumerated in scratch diff.txt).
- Shared-code exposure checked individually:
  - wrap_light is called by already-PASS create_shadow_light
    (00ae3520) and by the UNPROVEN ctor/set_sun_light: its only
    changed element is the +0xf5 flag value — 00b20120's own element
    — and that field has no reader anywhere, so no flipped row's
    observable behaviour changes.
  - evaluate_light_weighted is called only by
    calculate_lighting_weighted (00ae1eb0 itself).
  - compute_light_attenuation (used by flipped 00ae1d60's loop) is
    not touched by the diff.
  - collect_and_apply_lights / calculate_lighting_weighted /
    light_affects_bound have no callers outside the file (PC git
    grep), so the signature/parameter changes reach no flipped row.
  - The ambient_light field and its remaining reader
    (remove_light_from_node, line 2435) are untouched; the two
    lighting functions were its only other readers.
  - shadow_sort_range's only reader is the reorder row itself.
  - RemovableArray::remove_at's resize path is this row's own;
    remove_range (PASS 005fca80) is a separate function, untouched.
- No already-flipped SHADOWSCENE row's behaviour is changed by this
  diff beyond the 8 rows' own corrected elements.

## Naming grep

`FUN_` / `DAT_` / `Cls_` / `GlobalObjectO2` over the changed file at
88b7410 (full text read in scratch): **ZERO hits** — including the
new comments/docstrings added by the fix.

## Exact PASS list (7)

005e4fb0, 00ae1d60, 00ae3600, 00ae2ff0, 00ae4330, 00b1fe60, 00b20120

## MISMATCH (1) — correction the evidence proves

- **00ae1eb0**: evaluate_light_weighted must leave the entry's
  cached attenuation field (+0xc, port `last_attenuation`) holding
  the final product attenuation × direction factor × brightest
  (binary @0xb1e2ce `fsts 0xc(%esi)`), not the bare attenuation.
  Return value and every other element of the row already match.

- S2-RA-SHADOWSCENE-FIX done (VM, read-only; no builds, no tests,
  no flips by this lane).
