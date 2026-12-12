# S2-RA-ANIMCTL-FIX-SENTINEL — Independent Re-Audit Status

- Lane: S2-RA-ANIMCTL-FIX-SENTINEL (VM-side, read-only; PC used only via ssh-pc for git show/grep + one cargo test run, pre-authorized)
- Target: commit 0923d3a on branch port/s2-w21 (worktree A:\Project\openfo3-s2-w21), parent 3211843 (MORPH — NOT judged here)
- Row: 008b73b0 (ledger-G061), NiColorInterpolator::IsColorConstant
- Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — verified this lane ✓
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-animctl-sentinel/ (disas.py, git-show-0923d3a.txt, geom_morpher-0923d3a.rs / -3211843.rs / -1aedccf.rs)
- No code or ledger changes made. No flagged tool results.

## VERDICT: PASS — row 008b73b0 at 0923d3a

## Canon re-derived from the binary this lane (capstone, disas.py in scratch)
- 008b73b0: `cmp dword [ecx+0x1c],0; je ->compare; xor al,al; ret 4` — key-data pointer present → return false (GATE).
  Else: `push 0xf79348; lea ecx,[this+0xc]; call 0x7ff810; test al,al; sete al; ret 4` — return (helper == 0), i.e. value ≠ sentinel.
- Sentinel @0x00F79348 read directly: bytes ff7fffff ×4 → u32 0xFF7FFFFF ×4 → f32 −3.4028234663852886e+38 ×4 = −f32::MAX per component ✓ (expected value confirmed).
- Helper 0x7ff810 disassembled in full: per component (offsets 0,4,8,0xc) `fld [ecx+i]; fld [edx+i]; fucompp; fnstsw ax; test ah,0x44; jp ->return 0`.
  ah bits tested are C3 (0x40) and C2 (0x04); parity analysis: equal → 1 bit set → odd parity → no jump (continue);
  greater → 0 bits → jump (return 0); less (C0 only, untested bits) → 0 tested bits → jump; unordered/NaN → C2+C3 → 2 bits → jump.
  So helper returns 1 iff ALL FOUR components are IEEE-equal; ANY difference or ANY NaN involvement → 0.
  Canon therefore returns value ≠ sentinel under all-four IEEE equality semantics, NaN counting as not-equal.

## Port fix (git show 0923d3a, 1 file geom_morpher.rs, +75/−10) — element by element
- CONSTANT: `INVALID_VALUE = { r,g,b,a: -f32::MAX }`. (−f32::MAX).to_bits() = 0xFF7FFFFF — exact bit match with the binary sentinel ×4 ✓.
  (One added test asserts to_bits() == 0xFF7F_FFFF for all four components.)
- POLARITY / EQUALITY SEMANTICS: `is_color_constant` now returns `color_value.not_equal(&INVALID_VALUE)` (negation removed).
  Port `not_equal` (unchanged helper, read at 0923d3a): `r != || g != || b != || a !=` — IEEE per-component inequality, true iff ANY component differs;
  NaN component → `!=` true → not_equal true. Canon: helper-equal = all-four IEEE-equal (NaN → not equal); sete inversion = NOT all-equal.
  NOT(all-equal) ≡ ANY(!=) exactly, including NaN behaviour ✓ EXACT MATCH.
- GATE: `if self.color_data.is_some() { return false; }` preserved verbatim, first in the function ✓ ([this+0x1c] != 0 → false).
- RENAME SAFETY (verified independently, tree-wide git grep): at parent 3211843, `DEFAULT_VALUE` occurs ONLY at its
  definition (geom_morpher.rs:47) and this compare (:113) in the entire tree; at 0923d3a `DEFAULT_VALUE` has ZERO
  tree-wide hits and `INVALID_VALUE` occurs only in geom_morpher.rs (def :47, compare :114, two test uses :1589/:1599).
  No other caller's behaviour changed ✓ (impl lane's grep claim confirmed).

## Naming grep over the delta
grep -E 'FUN_|DAT_|Cls_|GlobalObjectO2|canon VAs' over the full `git show 0923d3a` text: ZERO hits in code/comments/tests.
The only VA occurrence is `008b73b0` in the commit MESSAGE subject (not code/comments/tests) — same convention as the MORPH commit. Clean ✓.

## TRIPWIRE — test-count reconciliation (resolved exactly; the apparent −1 is an accounting artefact)
- The delta adds EXACTLY 4 #[test] fns (counted in the diff): invalid_color_value_has_exact_sentinel_bits,
  color_equal_to_invalid_value_is_not_constant, color_different_from_invalid_value_is_constant, color_with_key_data_is_not_constant.
- #[test] count in geom_morpher.rs by commit (my own counts from git show): 1aedccf = 0, 3211843 = 7 (MORPH), 0923d3a = 11 (7+4) ✓.
- Lib totals: baseline lib = 41 passed (RA record's "42 passed" = lib 41 + integration/shadow_stability 1, doc 1 ignored —
  broken down explicitly in the MORPH record: "lib 48 = 41 baseline + 7 new; shadow_stability 1; doc 1 ignored").
  Chain: lib 41 +7 (MORPH) = 48; 48 +4 (sentinel) = 52 ✓. MORPH's "49" was TOTAL passed (48 lib + 1 integration), not lib —
  that is the whole discrepancy; no test is missing, extra, or double-counted.
- INDEPENDENT RUN this lane (PC, worktree at 0923d3a, cargo test -p fo3_render, CARGO_BUILD_JOBS=2, private target
  A:\tmp\s2t-ra-animctl-sentinel, deleted after): lib 52 passed / 0 failed / 0 ignored; integration 1 passed; doc-tests 1 ignored.
  Scoped re-run `cargo test -p fo3_render color`: all 4 new sentinel tests pass by name (4 passed, 48 filtered out).
  Matches the impl record's final numbers exactly ✓.

## Notes
- Impl record's pre-run expectation line ("46 passed = 42 + 4") conflated total-passed with lib-passed, but its final
  reported numbers (lib 52 / integration 1 / doc 1 ignored) are exact and independently reproduced. Not a defect in the fix.
- Worktree clean at 0923d3a before and after this lane's run; nothing committed or modified by this lane.

S2-RA-ANIMCTL-FIX-SENTINEL done: PASS.
