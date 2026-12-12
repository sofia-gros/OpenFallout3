# S2-GEN-S001-BESPOKE-4-FIX — STATUS

Lane: S2-GEN-S001-BESPOKE-4-FIX (PC implementation, single-row fix of the BESPOKE-4 slice).
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD cbe269d475aa19905892b3a8413d149a7209702e.
Scope: ONLY L205 0x408df0 `floats_approximately_equal` (and its tests) in crates/fo3_gamebryo_core/src/flag_predicates.rs. No ledger edits. Local commit only, no push.

## The failing element (RA record: S2-RA-GEN-S001-BESPOKE-4-STATUS.md, read in full)

All elements of L205 match EXCEPT the subtraction's precision. The port at cbe269d computes
`(a as f64 - b as f64).abs() < epsilon as f64`; the f64 difference rounds where canon's x87
80-bit difference is exact. The lane's claim "f64 is exact for f32 inputs" is FALSE: a
difference of two f32 values can need up to ~60 significand bits (f64 holds 53, x87 holds 64).

Pinned counterexample (valid f32 inputs): a=1.0, b=2^-60, epsilon=1.0.
Canon: diff 1-2^-60 exact in x87 (60 significand bits <= 64), < 1.0 -> TRUE.
Port: f64 diff rounds to exactly 1.0 -> FALSE.

## RA instruction-sequence evidence (re-read from the RA scratch disassembly, dis_flag3.txt)

```
0x408df0: fldz                  ; gate 1: epsilon vs 0.0
0x408df2: fld   dword [esp+0xc] ; epsilon (f32 -> x87 exact)
0x408df6: fcom  st(1)
0x408df8: fnstsw ax
0x408dfc: test  ah,5 / jp 0x408e06   ; epsilon < 0 -> fall to false exit; ==0 / NaN -> proceed
0x408e06: fld   dword [esp+4]   ; a
0x408e0a: fld   dword [esp+8]   ; b
0x408e0e: fcom  st(1)           ; b vs a
0x408e12: test  ah,5 / jp 0x408e1b   ; b >= a (or unordered) -> fsubrp
0x408e17: fsubp st(1)           ; a - b   (x87 80-bit, 64-bit significand, RNE)
0x408e1b: fsubrp st(1)          ; b - a   (same precision)
0x408e1d: fcompp                ; rounded diff vs epsilon (exact compare)
0x408e21: test  ah,5 / jp 0x408e2c   ; true iff diff < epsilon strictly; unordered -> false
```
So: epsilon enters as an f32 loaded exactly into x87; the difference is a single x87
subtraction (exact operands, one RNE rounding to a 64-bit significand); the final
comparison is exact. NaN in any position -> false; epsilon<0 -> false; strict <.

## Fix approach (exact emulation, disclosed)

Compute |a-b| EXACTLY with integer arithmetic on the f32 bit patterns, then apply the
single rounding canon applies, then compare exactly:

- Each finite f32 is m * 2^e with m < 2^24 an integer and e >= -149 (subnormals included:
  m = fraction bits, e = -149). Scaled by 2^149 each magnitude is an integer of at most
  277 bits (shift e+149 in [0,253], plus 24 mantissa bits); a fixed [u64; 5] (320-bit)
  magnitude holds it exactly. |a-b| = sum/difference of the two magnitudes by sign —
  integer add/sub, NO rounding anywhere. The exact difference is therefore bit-exact.
- Round that exact integer once to a 64-bit significand, round-to-nearest-even, tracking
  the round bit and a sticky OR of all lower bits — this is exactly the x87 fsub result
  (exact difference of exact operands, rounded once to 64-bit significand RNE; x87
  extended exponent range cannot overflow/underflow for f32-input differences:
  |diff| < 2^129, min nonzero |diff| = 2^-149, both far inside the extended range, and
  the extended format is normal there, so no gradual-underflow case exists).
- Compare the rounded value (kept_significand * 2^exp) against epsilon's exact f32 value
  (m_eps * 2^e_eps) by MSB position then aligned significands — an exact integer
  comparison, mirroring fcompp (compares never round).
- Non-finite handling, matching the instruction sequence: any NaN (a, b or epsilon) ->
  false (unordered exits); epsilon < 0 -> false (gate 1; -0.0 falls through and fails
  the strict compare, as in canon); a or b infinite -> diff is NaN (inf-inf, via the
  fsubrp path) or +inf, neither is < epsilon (even epsilon=+inf: inf < inf is false)
  -> false; epsilon = +inf with finite a,b -> finite diff < inf -> true.

Divergence disclosure: NONE for any f32 inputs. The pre-rounding value is the exact
mathematical difference (integer arithmetic, zero error — stronger than a double-double
bound), the single RNE rounding to 64 significand bits is canon's only rounding, and
both comparisons (gate and final) are exact. Every input class is covered: normals,
subnormals, zeros (either sign), infinities, NaNs, negative/zero/+inf epsilon.

Boundary tests (expected values derived from x87 semantics, not the implementation):
- a=1.0, b=2^-60, eps=1.0 -> true (pinned counterexample; exact 60-bit diff < 1).
- a=1.0, b=2^-64, eps=1.0 -> true (diff 1-2^-64 exact in 64 bits).
- a=1.0, b=2^-65, eps=1.0 -> FALSE (exact diff 1-2^-65 is the exact midpoint between
  1-2^-64 and 1.0; RNE picks 1.0, the even significand; 1.0 < 1.0 is false).
- a=1.0, b=3*2^-65, eps=1.0 -> true (midpoint between 1-2^-64 (odd significand) and
  1-2^-63 (even); RNE picks 1-2^-63 < 1).
- Mirrors with a and b swapped (fsubp vs fsubrp path) for the counterexample and the
  tie case; negative epsilon -> false; NaN in each position -> false; eps=+inf -> true;
  inf inputs -> false. (Existing test cases kept.)

## Stage log
- Read RA record in full + RA scratch disassembly of 0x408df0 + current port body/tests.
- Status file written (this file).
- PC checks: HEAD cbe269d475aa19905892b3a8413d149a7209702e on port/s2-w27, tree clean; NO cargo/rustc processes running anywhere on the PC (none against w27). Telemetry: A: 89,937,014,784 B free (~83.8 GB), C: 35,166,334,976 B free (~32.7 GB) — both above the 30 GB floor.
- Baseline test run starting (cargo test -p fo3_gamebryo_core, CARGO_BUILD_JOBS=3, target A:\tmp\s2t-w27), expected 263/0.
- NOTE: first inline attempt's $env assignments were mangled by shell quoting (cargo still ran with defaults and reported 263/0); re-ran properly via a staged ASCII PowerShell script (A:\Project\openfo3-re\staging\run-tests-w27.ps1) under the brief's exact configuration: **baseline = 263 passed / 0 failed, EXIT=0** (log A:\tmp\s2t-w27-baseline2.log).
- Current flag_predicates.rs fetched to lane scratch (LF, UTF-8); L205 body at line 2441, existing test at line 3612.
- Fix written in scratch: exact [u64;5] scaled-integer difference + single RNE rounding to a 64-bit significand + exact compare vs epsilon; doc comment rewritten (the old "f64 is exact" claim removed); one new test fn added (pinned counterexample + mirrors, 2^-64 exact, 2^-65 tie-to-even up, 3*2^-65 tie-to-even down, 2^40-scale pair, negative-eps/NaN/inf cases).
- Algorithm validated on the VM before upload (sim_check.py in scratch): the design simulated at value level vs an independent Fraction-based x87 reference — 30,000 random f32 triples agree, boundary family (b = k*2^-n, n=55..75) agrees, all pinned expectations hold. (First "mismatch" was a harness bug: it compared against an un-rounded f64 epsilon; corrected and re-verified.)
- Uploaded to w27: git status shows ONLY crates/fo3_gamebryo_core/src/flag_predicates.rs modified (+225/-6); diff hunks confined to the L205 region (line 2433) and the tests region. (Another lane's `cargo test -p fo3_esm` was running on the PC — not against w27's flag_predicates or the s2t-w27 target; noted per the BESPOKE-4 lane precedent.)
- Post-fix test run (same staged script/config): **264 passed / 0 failed, EXIT=0** (263 baseline + 1 new test; log A:\tmp\s2t-w27-fix.log). L205 tests by name in the log: `floats_approximately_equal_follows_x87_compare ... ok` and `floats_approximately_equal_rounds_difference_like_extended_precision ... ok`.
- Committing now (single commit, flag_predicates.rs only, stacked on cbe269d).

## Commit
**a5219ef99f0f6ea9c94132e9f1c375b188b41188** on port/s2-w27 (parent cbe269d475aa19905892b3a8413d149a7209702e), 1 file changed (crates/fo3_gamebryo_core/src/flag_predicates.rs), +225/-6. Tree clean after commit (verified in the same command: HEAD was still cbe269d and only the one file was modified immediately before committing). Local only, no push. No ledger edits.

## Final disclosure
- Emulation approach: exact integer difference (no rounding at all before the single
  significand rounding — stronger than a double-double error bound), one RNE rounding
  to a 64-bit significand, exact integer comparison against epsilon's exact f32 value.
  This mirrors canon instruction-for-instruction: exact f32->x87 loads, one x87
  subtraction (the only rounding in the body), exact fcompp.
- Boundary proof: the exact difference of two f32 values spans at most 277 significand
  bit positions (exponent range of f32 inputs scaled by 2^149), held exactly in the
  320-bit accumulator; the RNE step uses the true round bit and a sticky OR over ALL
  lower bits of that exact value, so the rounded result is bit-identical to the x87
  register value for every finite input pair. The comparison then compares exact
  integers. Non-finite classes match the instruction sequence case-by-case (see Fix
  approach). Input classes where the emulation could still differ from x87: NONE.
- Tests: 264 passed / 0 failed post-fix (baseline 263/0), L205 tests named in
  A:\tmp\s2t-w27-fix.log. The row is ready for independent re-audit; this lane makes
  no ledger flip.
