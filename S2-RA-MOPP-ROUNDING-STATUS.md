# S2-RA-MOPP-ROUNDING — binary arbitration of the float→int conversion helpers (MOPP rows 00a86eb0 / 00a88a60 / 00a89680)

Lane: S2-RA-MOPP-ROUNDING (VM, READ-ONLY — no code changes, no builds, no flips).
Date: 2026-12-05. Binary arbitrated: VM copy `~/workspace/openfallout3/playercam-work/Fallout3.exe` (pei-i386, image base 0x400000, .text VA 0x401000 / file off 0x400).
Method: capstone + objdump disassembly of the actual call sites and helper bodies, PLUS execution of the exact extracted helper bytes (0x954c40: 0xd1 bytes; 0x954d20: 0x88 bytes) under Unicorn (x86-32) over 4,906 in-range test floats (structured grid + random bit patterns + random uniforms), compared against trunc / floor / round-half-away. Scratch (disassembly listings, extraction, emulation + harness sources, port copies): `~/workspace/openfallout3/step2-scratch-ra-mopp-rounding/`.

## 1. Helper identity — the earlier lane was defeated by a wrong address

The re-audit record (S2-RA-MOPP-FULL-STATUS.md) names the helpers by their decompiler identifiers **FUN_00cbfe20** and **FUN_00cbfef0** (decompiler identifiers, cited here as evidence labels only — not port names; their decomp bodies live in `f3_decomp/src/havok/common/base/math/types/hkmathtypes.cpp`). Those numbers are NOT binary entry points: the bytes at 0xcbfe20 / 0xcbfef0 in Fallout3.exe are the tails of unrelated SEH-wrapped functions (disassembly in scratch `dis_cbfe20.txt` / `dis_cbfef0.txt`) — this is what "could not be isolated" in the SEH-wrapped bodies.

The REAL binary helpers are identified from the three canon call sites:

| Canon caller | Call site | Target | Decomp analogue |
|---|---|---|---|
| BuildScaledRanges @0xa88a60 | call @0xa88a9d and @0xa88ac0 | **0x954c40** | FUN_00cbfe20 (the variant WITH half/round-bit logic) |
| ComputeNodeBounds @0xa86eb0 | call @0xa86f78 (its only conversion call) | **0x954d20** | FUN_00cbfef0 (the variant WITHOUT round-bit logic) |
| split_quad_range @0xa89680 | call @0xa897ae (its only conversion call) | **0x954d20** | FUN_00cbfef0 |

Structural correspondence is exact: 0x954c40's instruction sequence matches the hkmathtypes FUN_00cbfe20 body element-for-element (exponent extract, lshift/rshift sign masks, zero-input mask, fracMask, iHalfBit = 0x800000 sar exp, iRoundBit = ~((~fracMask & bits) − 1) & iHalfBit, sign reapply via (2y−1)|sign − y + 1, sar rshift / shl lshift), and 0x954d20 matches FUN_00cbfef0 the same way minus the half/round-bit terms. Neither helper contains ANY x87/SSE conversion instruction — no `cvttss2si`, no `cvtss2si`, no `fistp`: apart from the initial `fld`/`fstp` that moves the f32 argument into a stack slot, both are pure integer bit manipulation of the IEEE-754 representation. So the rounding question is settled by the bit algorithm, executed below.

## 2. Rounding semantics — proven by executing the binary bytes

**0x954d20 (used by ComputeNodeBounds and split_quad_range) = truncation toward zero.**
Executed on 4,906 in-range floats (|x| < 2^31): **0 mismatches vs `trunc`** (323,507/323,509 in the wider transliteration sweep also matched trunc; the only exceptions anywhere were ±FLT_MAX, whose true value is outside i32 range — undefined domain for a float→int conversion). Negatives: −1.5 → −1, −2.5 → −2, −7.500001 → −7. Sub-unit and tiny values → 0. This is `cvttss2si` semantics for every in-range input.

**0x954c40 (used by BuildScaledRanges) = floor for all positive inputs, but NOT floor for negatives.**
Executed on the same 4,906 in-range floats: **0 mismatches vs `floor` for x ≥ 0**; **535 mismatches vs `floor` for x < 0**. The defect pattern is exact and reproducible (structured grid, 301 points):
- Negative non-integer x with |x| in (2^k − 1, 2^k) returns −2^(k−1) instead of floor: −1.5 → **−1** (floor −2), −1.25 → **−1**, −3.25 → **−2** (floor −4), −3.5 → **−2**, −7.5 → **−4** (floor −8), −7.499999 → **−4**, −15.5 → **−8** (floor −16), −65535.5 → **−32768** (floor −65536). Mechanism: for negative inputs the round-bit addition carries through an all-ones mantissa fraction and the carry out of the 23-bit field is discarded by the `& 0x7fffff` mask before the implicit bit is re-ORed, collapsing the result.
- Tiny negative inputs produce garbage from wrapped shift counts (exp < 0 path): −1.1354934055735413e−15 → **−16385** (floor −1), −2.1132646219869452e−33 → **−524289**.
- All other negatives match floor (−0.4 → −1, −2.5 → −3, −100.25 → −101, −100.75 → −101).

So 0x954c40 is neither floor, trunc, nor any round-to-nearest mode: it is floor with a mantissa-carry defect band plus a broken sub-1 negative path. (The port's separate `float_to_int_round` = `value.round() as i32`, round-half-away-from-zero, matches NEITHER helper and is not used by these three rows.)

## 3. Port-side comparison (w26 @ 4970aad, read via PC `git show`, worktree untouched)

Port conversion used by all three rows: `float_to_int_floor` (`crates/fo3_physics/src/mopp/mod.rs:227-229` @4970aad) = `value.floor() as i32` — exact floor on every in-range input.

- **00a88a60 BuildScaledRanges** (`assembler.rs` @4970aad: `ranges[i].lo = float_to_int_floor((node.extents[i].min − values[i]) * scale)`, `ranges[i].hi = float_to_int_floor((node.extents[i].max − values[i]) * scale2) + 1`): canon converts the same products with 0x954c40. The products are (extent − origin) × scale — negative non-integer values in the defect bands (e.g. −1.5, −3.25, −7.5) are ordinary geometry inputs, and nothing at the call site (binary @0xa88a80–0xa88ac0: fsub/fmul straight into the call) excludes them or tiny negative products. Port floor ≠ canon 0x954c40 on those inputs → **conversion element proven DIFFERENT**.
- **00a86eb0 ComputeNodeBounds** (`assembler.rs:1349` @4970aad: `let margin = float_to_int_floor(scale * count);`): canon converts with 0x954d20 = trunc. Floor ≠ trunc on every negative non-integer input (e.g. input −1.5 → canon −1 vs port −2). The margin input is `scale * count` with `scale = region_scale_values[3]` (canon this+0x3c) — assembler state external to the function; its positivity is NOT established by any binary evidence in this lane, so the negative case cannot be excluded. → **conversion element NOT proven identical** (proven different as a function; identity would follow only from a positivity proof for scale × count that this lane does not have).
- **00a89680 split_quad_range** (`splitter.rs` @4970aad: `out_a.num_total = super::float_to_int_floor(out_a.capacity as f32 * total as f32 / input.capacity as f32)`): canon converts with 0x954d20 = trunc, and the call site itself proves the input domain: binary @0xa89797–0xa897ae computes `fild capacity; fimul total; fidiv [in-range capacity]` — a ratio of integer counts (out capacity = partition midpoint − start ≥ 0, total = element count ≥ 0, input capacity = element count > 0), i.e. the input is always in [0, total] ⊂ [0, 2^31). On [0, 2^31) trunc ≡ floor exactly (execution-verified: 0x954d20 = trunc on all in-range inputs, and trunc = floor for x ≥ 0, including .5 cases — 2.5 → 2 both ways — and all count magnitudes). → **conversion element proven identical on the entire constructible input domain**.

## 4. Per-row verdicts

| Row | Verdict | Reason |
|---|---|---|
| 00a86eb0 ComputeNodeBounds | **STAYS PENDING** | Conversion element not proven identical: canon helper 0x954d20 is truncation toward zero, port uses floor; they differ on all negative non-integer margin inputs, and positivity of the margin input (scale × count, scale = external assembler state at canon this+0x3c) is not binary-proven. All other elements of the row were PASS in S2-RA-MOPP-FULL; this is the sole blocker. A fix lane can close it by using a truncating conversion for this call site, or a future lane can close it by binary-proving scale × count ≥ 0 at every call. |
| 00a88a60 BuildScaledRanges | **STAYS PENDING** | Conversion element proven DIFFERENT: canon helper 0x954c40 equals floor only for x ≥ 0 and other negatives outside the defect bands; it returns −2^(k−1) for negative non-integers with |x| in (2^k − 1, 2^k) (e.g. −7.5 → −4 vs port floor −8) and garbage for tiny negative inputs (e.g. −1.1e−15 → −16385 vs port −1), and such products are ordinary reachable inputs of this function. All other elements were PASS in S2-RA-MOPP-FULL; this is the sole blocker. Closing it requires reproducing 0x954c40's exact bit algorithm (including its defect band) at this call site, not floor/trunc/round. |
| 00a89680 split_quad_range | **PASS** | Conversion element proven identical: canon helper 0x954d20 is truncation toward zero (execution-proven on 4,906 in-range floats, 0 mismatches), the call-site input is binary-proven to be a non-negative integer-count ratio (fild/fimul/fidiv of counts @0xa89797–0xa897ae), and trunc ≡ floor on that whole domain, .5 cases and magnitudes included. No other element of this row carries an unproven marker in S2-RA-MOPP-FULL (its verdict there was PASS on every other element with only this conversion caveat). Certified for a future coordinator bookkeeping flip on the standing S2-BATCH-2 build/test PASS at w26 @ 4970aad — this lane flips nothing. |

Net: 1 of the 3 reverted rows re-proven (00a89680); 2 stay pending with the precise conversion reasons above. No builds, tests, commits, code changes or flips were made by this lane; the w26 worktree (now at a9b97f5 under another lane) was only read via `git show 4970aad:…`.
