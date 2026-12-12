# S2-RA-SHADOWSCENE-FIX2 status — VM scoped independent element re-audit (READ-ONLY)

- Lane: S2-RA-SHADOWSCENE-FIX2 (VM, read-only; NO builds, NO tests,
  NO code changes, NO flips — verdicts only).
- Scope: primary row **00ae1eb0** (the single element corrected by
  S2-W2-SHADOWSCENE-FIX2); secondary duty: byte-untouched
  confirmation for the other 7 rows certified PASS by
  S2-RA-SHADOWSCENE-FIX (005e4fb0, 00ae1d60, 00ae3600, 00ae2ff0,
  00ae4330, 00b1fe60, 00b20120).
- HEAD audited: **w25 @ 51dd050cfc1da50dfbfec704657913e098949a75**
  (branch port/s2-w25, parent 88b7410; verified via PC git through
  ssh-pc.sh: rev-parse = 51dd050…, status clean, log shows 51dd050
  on top of 88b7410 on top of 88fa58e).
- Evidence: full PC `git diff 88b7410..51dd050` (saved in scratch),
  the full changed file at 51dd050 read from PC `git show`, the prior
  audit record S2-RA-SHADOWSCENE-FIX-STATUS.md (MISMATCH
  specification + the other elements' PASS verdicts), the
  implementation record S2-W2-SHADOWSCENE-FIX2-STATUS.md, and **my
  own independent disassembly of Fallout3.exe** (VM copy in
  playercam-work/, SHA-256 prefix 03cf5ada02fcf789) of Evaluate
  @0xb1e0c0 (objdump, saved in scratch as dis_b1e0c0_mine.txt),
  including reading the clamp doubles at 0xdb38a8 / 0xdb38b0 from
  the binary myself.
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-shadowscene-fix2/
  (pc_git.txt, dis_b1e0c0_mine.txt, new_shadow_scene_51dd050.rs,
  old_norm.rs / new_norm.rs).

## Verdict — 00ae1eb0: PASS

Element-by-element against my own disassembly of @0xb1e0c0:

- Early-outs in canon order: light == ignore (@0xb1e0c6 loads
  [entry+0xf8], @0xb1e0cc cmp vs the stack argument, je → fldz
  return at @0xb1e2d8); entry +0xec == 1 shadow-enabled
  (@0xb1e0d8); light flags +0x30 bit 0 detached (@0xb1e0e4 test,
  jne → return 0). Port order and conditions identical (unchanged
  by this commit).
- Brightest = max of dimmer (+0xc4) × diffuse (+0xd4/+0xd8/+0xdc)
  components (products formed @0xb1e0f4–0xb1e156, max selection
  @0xb1e285–0xb1e2b7 into the 0x44 stack slot). Port identical.
- Cached attenuation: +0xc = 1.0 unconditionally (@0xb1e164 fld1,
  @0xb1e166 fstps 0xc(%esi)); only when +0xf4 (point flag) is
  non-zero (cmpb @0xb1e0ed, je @0xb1e18d skips) it becomes
  1 − clamp01(|position − light position| / radius)^2, radius =
  light+0xe0, length via call @0x432bd0, clamps via the max(0) /
  min(1) calls @0x401e20 / @0x90d870, final store @0xb1e1d4. Port
  computes the same value and assigns it to
  `entry.last_attenuation` before the direction factor; canon's
  intermediate +0xc writes are not observable in between (nothing
  reads +0xc until the final load), so the state matches.
- Direction factor: binary normalises (target − position)
  (built @0xb1e1d7–0xb1e1fb, call 0x468d00 @0xb1e1ff) and
  (position − light position) (built @0xb1e169–0xb1e189, call
  @0xb1e208), negates the first (fchs @0xb1e211–0xb1e227), dots
  them (@0xb1e22b–0xb1e245), clamps against the doubles at
  0xdb38a8 / 0xdb38b0 — which I read from the binary myself
  (.rdata file offset 0x9b22a8): **1.0 and 0.0**. Port identical:
  `(-to_target).dot(from_light)` clamped to [0, 1].
- Sun tail / caller seam: in calculate_lighting_weighted, a
  different function — byte-untouched by this commit (see below),
  so its prior PASS elements stand unchanged.
- **The corrected element — end-of-Evaluate write-back of the
  final product into entry+0xc: NOW MATCHES.** Canon tail:
  @0xb1e2bb `flds 0xc(%esi)` (load cached attenuation),
  @0xb1e2be `fmuls 0x2c(%esp)` (× direction factor),
  @0xb1e2c2 `fmuls 0x44(%esp)` (× brightest),
  @0xb1e2ca reload, @0xb1e2ce `fsts 0xc(%esi)` — the product is
  stored back into the entry's cached field and is also the
  return value (ret $0x1c @0xb1e2d5). New port code (file lines
  1761–1762 at 51dd050):
  `entry.last_attenuation = entry.last_attenuation * factor * brightest; entry.last_attenuation`
  — same operands, same multiplication order
  ((attenuation × factor) × brightest, matching the fmul
  sequence), same destination field (`last_attenuation` = canon
  entry+0xc), and the return value is the stored product, exactly
  as canon. The prior MISMATCH (cached field left holding the
  bare attenuation) is gone.

No other element of the row differs. **00ae1eb0 = PASS.**

## Secondary duty — the other 7 rows are byte-untouched: CONFIRMED

- PC `git diff --stat 88b7410..51dd050` = exactly one file,
  crates/fo3_render/src/shadow_scene.rs, **+2/−1**, a single hunk
  (@@ -1758) inside `evaluate_light_weighted` only.
- Independent cross-check: a line-ending-normalised diff of the
  full file at 88b7410 (prior lane's scratch copy) vs the full file
  at 51dd050 (PC `git show`) shows **only** lines 1761–1762
  differing — the one corrected element above. Every other byte
  of the file is identical.
- `evaluate_light_weighted` belongs solely to row 00ae1eb0 (per
  the prior audit: its only caller is calculate_lighting_weighted,
  00ae1eb0 itself). The 7 rows' functions/fields — 005e4fb0
  (remove_at), 00ae1d60 (CalculateLightingAtPoint), 00ae3600
  (shadow_sort_range / reorder), 00ae2ff0 (light stats), 00ae4330
  (collect_and_apply_lights), 00b1fe60 (light_affects_bound),
  00b20120 (wrap_light) — are therefore byte-identical at 51dd050
  to the state certified PASS at 88b7410.
- **Conclusion: a single PC batch at 51dd050 can flip all 8 rows**
  (005e4fb0, 00ae1d60, 00ae1eb0, 00ae3600, 00ae2ff0, 00ae4330,
  00b1fe60, 00b20120).

## Naming grep

`FUN_` / `DAT_` / `Cls_` / `GlobalObjectO2` over the commit diff
and over the full changed file at 51dd050: **ZERO hits**.

## Counts

- PASS: 1 (00ae1eb0, this re-audit) + 7 carried PASS rows
  byte-untouched = **8 rows ready to flip at 51dd050**.
- MISMATCH: 0. UNPROVEN: 0.

- S2-RA-SHADOWSCENE-FIX2 done (VM, read-only; no builds, no tests,
  no flips by this lane).
