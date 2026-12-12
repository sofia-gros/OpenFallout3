# S2-W2-MOPP-ROUNDING-FIX — implementation lane (2 rows)

Lane: S2-W2-MOPP-ROUNDING-FIX. Crate: fo3_physics. Worktree: A:\Project\openfo3-s2-w26 (branch port/s2-w26).
Rows: 00a88a60 (BuildScaledRanges), 00a86eb0 (ComputeNodeBounds) — the 2 remaining RULE VIOLATION #3 rows.
Spec: S2-RA-MOPP-ROUNDING-STATUS.md (binary arbitration record). Scratch: ~/workspace/openfallout3/step2-scratch-w2-mopp-rounding-fix/.

## Result

- Base commit: **2b4830533f97e0d49d7566659edfb3bf9266f3bf** (port/s2-w26 HEAD read live at lane start; the MOPP-FIX4 commit, at/after the expected point).
- New commit: **4fd89707b35af07839b8c48b8718a6e5e9e6530c** (local only, NO push). Tree CLEAN after commit; git identity was already set (sofia-gros <sofiagros4@gmail.com>).
- Files changed (commit stat): 2 files, +113 / −8.
  - `crates/fo3_physics/src/mopp/mod.rs` +103 / −0: new `float_to_int_trunc` and `float_to_int_floor_carry_defect` conversion functions plus a 4-test unit-test module covering the proven bands.
  - `crates/fo3_physics/src/mopp/assembler.rs` +10 / −8 (18 lines in diff stat): import update (floor helper import dropped, the two new conversions imported), both `build_scaled_ranges` incarnations switched to the carry-defect conversion, the `compute_node_bounds` margin switched to the truncating conversion, one doc comment updated to match.
- No PC build/test run (verification is a separate queue). Optional VM cargo check RUN (see Validation).

## Helper re-verification (done by this lane, before writing any code)

- Re-read both helpers' bytes directly from `~/workspace/openfallout3/playercam-work/Fallout3.exe` (.text VA 0x401000 / file off 0x400): the 0xd1 bytes at 0x954c40 and the 0x88 bytes at 0x954d20 are byte-identical to the arbitration lane's extracted `helper_c40.bin` / `helper_d20.bin`, and the instruction sequences match the arbitration record's disassembly listings (exponent extract, sign/zero masks, fraction mask, half bit / round bit in the 0x954c40 helper only, sign reapply, masked shift counts; no float-conversion instruction in either).
- Re-ran the arbitration lane's Python transliteration of both helpers against the record's proven bands: all 24 scaled-range band values and all 7 trunc band values reproduced exactly (see per-row account).

## Per-row account

### 00a88a60 BuildScaledRanges — defective bit conversion reproduced exactly

- Algorithm implemented: `float_to_int_floor_carry_defect` in mopp/mod.rs — a step-for-step transliteration of the proven helper algorithm (pure IEEE-754 bit manipulation: unbiased exponent; left/right shift amounts gated by the exponent-vs-23 mask with x86 masked shift counts; zero-input mask; fraction mask from 0xff800000 arithmetic-shifted; half bit = 0x800000 arithmetic-shifted by the exponent; round bit = ~((~fraction_mask & bits) − 1) & half_bit, applied only to negative inputs; mantissa assembled with the implicit bit, carry out of the 23-bit field discarded by the & 0x7fffff mask; sign reapplied via the (2y−1)|sign − y + 1 form; final arithmetic right shift then left shift). No state outside the input bits is involved, so every band — including the garbage band — is reproduced deterministically.
- Call sites changed (both are incarnations of this one canon function — see Seams): `AssemblerNodeInfo::build_scaled_ranges` (assembler.rs, lo/hi stores) and `QuantizedRegion::build_scaled_ranges` (assembler.rs, ranges lo/hi stores, hi + 1 as before). The +1 on the maximum is unchanged.
- Bands validated (Rust implementation, compiled standalone with rustc 1.99.1, run against the record's values — all OK):
  - Floor band, x ≥ 0: 0.4→0, 0.5→0, 1.5→1, 2.5→2, 7.5→7, 100.25→100, 8388608.0→8388608.
  - Floor band, negatives outside the defect band: −0.4→−1, −1.0→−1, −2.5→−3, −100.25→−101, −100.75→−101.
  - Defect band (negative non-integer, |x| in (2^k−1, 2^k) → −2^(k−1)): −1.5→−1, −1.25→−1, −3.25→−2, −3.5→−2, −7.5→−4, −7.499999→−4, −15.5→−8, −65535.5→−32768.
  - Tiny-negative garbage band: −1.1354934055735413e-15→−16385, −2.1132646219869452e-33→−524289. Reproduced exactly — the outputs depend only on the input's exponent/mantissa bits (wrapped shift counts), not on any machine or runtime state, so there is no band this implementation cannot reproduce.
  - Whole-domain sweep: the Rust function was compared against the arbitration lane's Python transliteration (itself Unicorn-verified against the binary bytes) over 260,010 f32 patterns (structured grid + 120k random bit patterns + 120k random uniforms + 20k subnormal/tiny-exponent patterns, debug and optimized builds): **0 real mismatches** (209 apparent mismatches were all a harness artifact — Python re-packing a NaN through f64 canonicalized its payload; patterns whose payload survived re-packing matched).
  - The 4 unit tests added to mopp/mod.rs encode these bands; the exact final code + tests were compiled standalone (`rustc --test`) and pass 4/4.

### 00a86eb0 ComputeNodeBounds — truncating conversion at the margin call site

- Algorithm implemented: `float_to_int_trunc` in mopp/mod.rs = `value.trunc() as i32` (truncation toward zero, the proven semantics of this row's helper for every in-range input).
- Call site changed: only the margin line in `compute_node_bounds` (assembler.rs): `let margin = float_to_int_trunc(scale * count);`. Nothing else in the function was touched.
- Bands validated: −1.5→−1, −2.5→−2, −7.500001→−7, −0.4→0, 0.5→0, 2.5→2 (record values, via the same sweep harness; the trunc comparison held on every in-range finite pattern in the 260,010-pattern sweep). Out-of-range inputs saturate under Rust's `as` conversion; the arbitration record treats ±FLT_MAX-magnitude inputs as outside the conversion's defined domain, so no in-domain behaviour depends on this.

## Seams (checked before changing anything; none blocking)

- **Shared floor helper NOT modified.** `float_to_int_floor` in mopp/mod.rs is untouched, and its remaining call site — splitter.rs's split_quad_range conversion (the already re-flipped row 00a89680, whose input domain makes floor ≡ trunc) — still uses it. The two fixes are new functions applied only at the two rows' own call sites.
- **Two port incarnations of BuildScaledRanges — judged NOT a cross-row seam.** The port implements the canon scaled-range computation twice: `AssemblerNodeInfo::build_scaled_ranges` (stores into extents pairs; called from `new_root` / `new_child`) and `QuantizedRegion::build_scaled_ranges` (stores into ranges; called from `child_region` and the region walk). Both compute exactly the canon function's products ((extent − origin) × scale, hi + 1) and both previously used the floor helper uniformly — the arbitration record quotes the QuantizedRegion form, and the FULL re-audit's single BuildScaledRanges verdict covered the function's scaling arithmetic as one element. Leaving either incarnation on floor would leave the row's conversion element divergent in that incarnation, so BOTH were switched to the carry-defect conversion. Neither incarnation feeds any other row's distinct helper or a flipped row.
- `float_to_int_round` call sites (the pre-calc-scale chunk-point paths) were not touched; the arbitration record states that helper matches neither of these two rows' helpers and is not used by them.
- One fetch-path incident, caught and repaired before commit: the first copy of assembler.rs was pulled through an ASCII-encoded staging file, which mangled the file's single non-ASCII character (an em dash in a doc comment, the blob's only 3 non-ASCII bytes) and merged two comment lines. Detected in the pre-commit diff review, restored byte-exact from the git blob, and the re-generated diff contained only the intended hunks.

## Validation

- VM cargo check (optional, run): PC `git archive` of 4fd8970, SHA-256 0c1b44493f1a05d2a95487cad39479f112a54f9ae293bae4033229e61c60fce2 verified identical on both sides; extracted on the VM and `flock -w 1800 ~/workspace/.cargo-build.lock cargo check -p fo3_physics` (rustc 1.99.1, CARGO_BUILD_JOBS=2, private target dir in lane scratch): **exit 0**, 5 warnings — all pre-existing unused_mut (assembler.rs:1510/1529/2466, splitter.rs:62/1332, the same 5-warning profile recorded at the FIX3 batch), none in the changed code.
- Standalone rustc validation of the exact committed conversion code and unit tests: 4/4 tests pass (see per-row account).
- Naming grep over both changed files for decompiler identifiers (FUN_ / DAT_ / Cls_ / GlobalObjectO2): ZERO hits, in code, comments and tests.
- No PC build/test was run by this lane; the rows stay pending until the coordinator's verification queue runs the scoped re-audit + PC batch at 4fd8970.
