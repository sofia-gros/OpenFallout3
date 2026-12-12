# S2-RA-MOPP-ROUNDING-FIX — independent element re-audit of the MOPP rounding fix (VM, READ-ONLY)

Lane: S2-RA-MOPP-ROUNDING-FIX (VM, READ-ONLY — no code changes, no builds/tests, no flips).
Date: 2026-12-05. Code audited: w26 @ commit **4fd89707b35af07839b8c48b8718a6e5e9e6530c** (parent independently confirmed via PC git: **2b4830533f97e0d49d7566659edfb3bf9266f3bf**), diff obtained read-only via PC `git diff 2b48305 4fd8970` (2 files, +113/−8: mopp/mod.rs +103/−0, mopp/assembler.rs +10/−8); worktree untouched, audit of the named commit only.
Ground truth: S2-RA-MOPP-ROUNDING-STATUS.md (binary arbitration). Fix record: S2-W2-MOPP-ROUNDING-FIX-STATUS.md.
Scratch (diff, per-commit file copies, verification script + output): `~/workspace/openfallout3/step2-scratch-ra-mopp-rounding-fix/`. No tool result was flagged during this lane.

## Verdict totals: PASS 2 / MISMATCH 0 / UNPROVEN 0

## Independent band verification (this lane, not the fix lane's sweep)

- Helper bytes re-extracted by this lane directly from `~/workspace/openfallout3/playercam-work/Fallout3.exe` (.text VA 0x401000 / file off 0x400): helper at 0x954c40 = 0xd1 bytes, SHA-256 a53ad2acb4a1ad1c2785a62ef4b5a341499eda56d209a67ae333e3636d010075; helper at 0x954d20 = 0x88 bytes, SHA-256 8ae8e62fadf42b274024522448a74d48670c0512cde2c8a56597d0e2e4c1a34b. Both byte-identical to the arbitration lane's extractions. Capstone disassembly of both (77 / 53 instructions): **no float-conversion instruction in either** (no cvttss2si / cvtss2si / fistp) — pure IEEE-754 bit manipulation, as arbitrated.
- This lane wrote its own Python transliteration of the PORT's committed Rust functions (transcribed from the 4fd8970 diff: `float_to_int_floor_carry_defect` and `float_to_int_trunc`) and executed the actual binary helper bytes under Unicorn (x86-32) on the same inputs, comparing the two — the port code was never trusted from the fix lane's report.
- Representative set (38 values, every arbitrated band): **0 mismatches** for both functions. Spot values, binary = port in every case:
  - Floor band x ≥ 0: 0.4→0, 0.5→0, 1.5→1, 2.5→2, 7.5→7, 100.25→100, 8388608.0→8388608.
  - Floor band, negatives outside the defect band: −0.4→−1, −1.0→−1, −2.5→−3, −100.25→−101, −100.75→−101, −123456.75→−123457, −65536.5→−65537.
  - Defect band (negative non-integer, |x| in (2^k−1, 2^k) → −2^(k−1)): −1.5→−1, −1.25→−1, −3.25→−2, −3.5→−2, −7.5→−4, −7.499999→−4, −7.500001→−4, −15.5→−8, −65535.5→−32768 (floor would give −2/−4/−8/−16/−65536).
  - Tiny-negative garbage band: −1.1354934055735413e-15→−16385, −2.1132646219869452e-33→−524289 (binary and port agree exactly; both depend only on the input bits).
  - Trunc helper (0x954d20): −1.5→−1, −2.5→−2, −7.500001→−7, −0.4→0, 0.5→0, 2.5→2 — binary = `trunc` in every case.
- Broad sweep: **77,286 f32 patterns** (structured exponent/mantissa grid around every band boundary (2^k ± fractions, both signs) + 60k random in-range bit patterns + 40k tiny-exponent/subnormal patterns): **carry-defect mismatches 0, trunc mismatches 0** (NaN patterns excluded; ±FLT_MAX-magnitude inputs are outside the conversion's defined domain per the arbitration record). The port's transliterated algorithm is therefore execution-equivalent to the binary helpers on the whole tested domain, defect and garbage bands included — stronger than the band list alone: the one subtle transcription point (the binary ANDs the round bit with the sign mask inside the helper; the port ANDs it at the mantissa addition, its only use) is behaviourally identical, as the sweep proves.

## Per-row verdicts

- **00a88a60 BuildScaledRanges — PASS.** The conversion element was the row's sole blocker (S2-RA-MOPP-FULL PASS on all other elements; S2-RA-MOPP-ROUNDING proved the old floor conversion DIFFERENT). Both scaled-range call sites now use `float_to_int_floor_carry_defect`, which this lane execution-verified against the canon helper 0x954c40 (the helper the binary's BuildScaledRanges calls at 0xa88a9d / 0xa88ac0) with 0 mismatches across all bands and the 77,286-pattern sweep. The products converted are unchanged ((extent − origin) × scale; hi + 1 unchanged, verified in the diff hunks for both incarnations). No other element of the row changed.
- **00a86eb0 ComputeNodeBounds — PASS.** The conversion element was the row's sole blocker. The function's only change is one line (segment diff of `compute_node_bounds` between 2b48305 and 4fd8970, produced by this lane: exactly `let margin = float_to_int_floor(scale * count);` → `float_to_int_trunc(scale * count);`). `float_to_int_trunc` = `value.trunc() as i32`, execution-verified by this lane against the canon helper 0x954d20 (the helper the binary's ComputeNodeBounds calls at 0xa86f78, proven truncation toward zero) with 0 mismatches. Nothing else in the function was touched.

## Two-incarnations judgement — fix lane's judgement CONFIRMED

- The port has exactly **2 definitions** of `build_scaled_ranges` in assembler.rs at 4fd8970 (git grep): `AssemblerNodeInfo::build_scaled_ranges` (line 95; called from `new_root` / `new_child`) and `QuantizedRegion::build_scaled_ranges` (line 271; called from `child_region` and the assembler's region walks). Both compute exactly the canon function's products — lo = (extent.min − values[i]) × scale, hi = (extent.max − values[i]) × scale2 + 1 — and differ only in storage (extents pairs vs ranges lo/hi) plus the node-info variant's span tracking (discarded via `let _ = best;`). Canon has ONE BuildScaledRanges (0xa88a60) whose two conversion calls (0xa88a9d, 0xa88ac0) both target the single helper 0x954c40, and S2-RA-MOPP-FULL's single verdict for the row covered the function's scaling arithmetic as one element. They are one canon function in two port incarnations; switching BOTH (as the fix does) is required — leaving either on floor would leave the row's conversion element divergent in that incarnation. **Judgement confirmed.**
- No other call site of either helper changed behaviour (git grep at 4fd8970 over the whole mopp tree, this lane): `float_to_int_floor_carry_defect` is called only at the 4 scaled-range stores (assembler.rs:100/103/274/276); `float_to_int_trunc` only at the margin (assembler.rs:1371); `float_to_int_round` call sites (assembler.rs:1806/1816/2660/2670, the pre-calc-scale paths) are content-unchanged (see the 00a86c10 confirmation below).

## Untouched confirmations

- **Shared floor helper and flipped row 00a89680's call site — UNTOUCHED, confirmed.** `float_to_int_floor` (mod.rs:235, `value.floor() as i32`) is byte-identical between 2b48305 and 4fd8970 (this lane hashed the round+floor function block from both commits' mod.rs: SHA-256 f2d130caadeb9ed5c24163b69014477eeeedffc9e00781a003c035632f9eec0f in both). splitter.rs is **byte-identical** between the two commits (SHA-256 e895f3b3350a43e0f292f3323a51746829f9422620b221d8e0e8e6a3d77043b9, 69,908 bytes, both sides; `cmp` clean), and its split_quad_range conversion at splitter.rs:1607 still calls `super::float_to_int_floor` — the only remaining floor call site in the tree.
- **Row 00a86c10 (PASS in S2-RA-MOPP-FIX4 at parent 2b48305) — BYTE-UNTOUCHED by this commit, confirmed explicitly.** The row's two port variants were extracted by this lane from both commits' assembler.rs and hashed: `pre_calc_scale_recurse` segment SHA-256 11a21c74604ba064dfd7ad3f53b0df128f11b3204bf3052948f7e62ee8ef9ce9 (11,102 bytes) and `pre_calc_scale` segment SHA-256 1fa79ba8579ca4a68a12033e2cb831bed26a60135fe57be2a9f3680ab95ba9f0 (3,484 bytes) — **identical at 2b48305 and 4fd8970** (only their line numbers shift, +2, from the hunks above them). Their conversion helper `float_to_int_round` is likewise byte-identical (same hashed block as above). The combined PC batch at 4fd8970 covering 00a86c10 + the 2 rows below is therefore sound on this lane's evidence.

## Naming grep

Pattern `FUN_|DAT_|Cls_|GlobalObjectO2` over the full 4fd8970 diff (176 lines): **ZERO hits** — no decompiler identifier enters the port code, comments or tests in this commit (new names are descriptive: float_to_int_trunc, float_to_int_floor_carry_defect).

## Exact PASS list (coordinator flip scope — 2 rows, plus the carried 00a86c10)

Pending the coordinator's combined PC batch at w26 @ 4fd8970 (this lane flips nothing; the fix lane's on-record VM cargo check at 4fd8970 was CHECK-PASS):

- G308: **00a88a60** (BuildScaledRanges)
- G308: **00a86eb0** (ComputeNodeBounds)
- Carried, byte-untouched and already certified at parent 2b48305 by S2-RA-MOPP-FIX4: G308: **00a86c10**

Held: none in this scope. Method note: every verdict rests on this lane's own binary extraction + Unicorn execution vs its own transliteration of the committed port code, on per-commit segment hashing for the untouched confirmations, and on git grep at the named commit for call-site confinement. No builds, tests, commits, code changes or flips were made by this lane.
