# S2-RA-S003-NEXT21-FIX — scoped re-audit of 0045c530 fix 63596b7

Lane: S2-RA-S003-NEXT21-FIX2 (finisher, VM scoped). Completed 2026-12-05.
Scope: ONLY the two elements that failed in S2-RA-S003-NEXT21 (interpolation rounding, unsigned clock conversion) in `update_sequence_timing`, crates/fo3_esm/src/keyed_maps.rs, fix commit `63596b7562b1560bda2b55211482bdf65ab64eef`. The rest of the row was already RA-PASS and was not re-audited. No ledger edits, no code edits, no PC builds/tests by this lane.

## VERDICT: 0045c530 PASS — flip-ready

Both previously failing elements now match the canon trace element-for-element (evidence below). No unproven element remains in scope, so no UNPROVEN marker applies.

## Prior-lane scratch: verified, then reused (Improvement #21)

- VM exe MD5 = cca1519163124089e768cfe336c416a5 (matches brief).
- The first RA lane's `dis-45c530.txt` was NOT trusted blindly: my own objdump of the real exe over 0x45c530–0x45c660 produces all 109 instructions identical to it (address, raw bytes, mnemonic — 0 diffs). The disassembly is authentic; all traces below are read from it and cross-checked against my own dump.
- `ra-next21-fix.tar` SHA-256 = 4a52872b2a62b7a917024b293348924e700862660da7d593526ab4c0dcd156e4, matching the fix record's post-commit archive hash — the keyed_maps.rs audited below is the committed tree of 63596b7.
- Constants read by me from exe bytes (.rdata mapping): at 0xdb5744, f32 = 4294967296.0 (bits 0x4f800000); at 0xdb8c48, f64 = 1000.0.

## Element 1 — interpolation rounding: MATCH

Canon (verified disassembly, state-1 block):
- 45c5e1 `flds end(+0x30)`; 45c5ec `fsubs start(+0x2c)` → range in x87 extended; 45c5f1 `fstps` → **range rounded once to f32 via its own store**.
- 45c5f5 `flds range`; 45c5f9 `fmuls t`; 45c5fd `fadds start(+0x2c)`; 45c600 `fstps` → **product and sum in extended precision, single final f32 rounding**.

Fix (committed code): `let range = sequence.end() - sequence.start();` (f32 subtraction = the one rounding of the range store) and `let value = (range as f64 * time as f64 + sequence.start() as f64) as f32;`. Equivalence: f32→f64 conversions are exact; the product of two f32 values is exact in f64 (≤48-bit mantissa); with a 53-bit intermediate (≥ 2·24+2), rounding the f64 sum to f32 equals single rounding of the exact sum — the same result the x87 extended-precision chain produces for these operations. The double-rounding corner from the original FAIL is gone.

## Element 2 — unsigned clock conversion: MATCH, both sites

Canon: tick global at 0x1090bb0 converted with `fildl`; when the value is negative as signed, `fadds` of the 4294967296.0 constant (0xdb5744, verified above) is applied BEFORE `fdivl` by 1000.0 (0xdb8c48, verified above) — i.e. the count is treated as unsigned.
- Site A (state-0 / clock-time path): 45c5a4 fildl; 45c5b5 fadds 0xdb5744 (sign test 45c5aa–45c5b3); 45c5bb fdivl 1000.0; then 45c5c4 fadds start, 45c5c7 fstps (single f32 rounding of the sum).
- Site B (state-1 / elapsed path): 45c608 fildl; 45c610 fadds 0xdb5744 (sign test on the value loaded at 45c5e4); 45c616 fdivl 1000.0; 45c61f fsubrp (value − clock), 45c621 fstps (single rounding).

Fix: parameter changed `clock_ms: i32` → `clock_ms: u32`; state-0 computes `((clock_ms as f64) / 1000.0 + sequence.start() as f64) as f32`, state-1 computes `(value as f64 - (clock_ms as f64) / 1000.0) as f32`. u32→f64 is exact for every input, and for sign-bit-set inputs it equals canon's fildl + 2^32 correction exactly (n + 2^32 = the unsigned value), before the same /1000.0 and the same single final f32 rounding at each site. ≥2^31 behaviour verified by recomputation (cases 1–2 below) and by the new test's 3_000_000_000 and u32::MAX cases.

## Diff scope: confined

PC `git show` on A:\Project\openfo3-s2-w01 (read-only): commit 63596b7, parent 54f6e93dfbcb46f304be6868114960ca0e0573a4, touches ONLY crates/fo3_esm/src/keyed_maps.rs (80 insertions / 3 deletions); hunks confined to the update_sequence_timing doc line, its signature, its body, and the new test in the tests module.

## New test expectations: recomputed independently (exact rational arithmetic)

Test `sequence_timing_precision` in the committed file:
- Case 1 (state 0→begin→state 1, start 2, end 6, t 0.5, clock 3_000_000_000): clock_time = f32(3000000.0 + 2.0) = 3000002.0 ✓; value = 4.0, elapsed = f32(4.0 − 3000000.0) = −2999996.0 ✓.
- Case 2 (state 1, clock u32::MAX): elapsed exact = 4 − 4294967295/1000 = −4294963.295 → f32 −4294963.5 ✓ (f64 path and exact-rational path agree).
- Case 3 (start −5.53578519821167, end 4.729424476623535, t 0.6766994595527649, clock 0): range rounded once to f32 = 10.265209197998047; exact product+sum rounded ONCE to f32 = 1.41067636013031 = the test's expectation = the fix's f64 path. The old f32 path gives 1.4106764793395996 (recomputed), so the test genuinely discriminates the fixed behaviour.

## Naming grep

Committed keyed_maps.rs grepped for FUN_ / DAT_ / Cls_ / GlobalObjectO2 / canon addresses (0045c…, 0045d…, 0x45c…, 0x45d…): zero matches. Clean.

## Notes

- This verdict rests on my own evidence (own objdump, own exe-byte constant reads, committed-tree file content, own exact-arithmetic recomputation, PC git show) — not on the fix lane's records, which were used only to locate artifacts. The fix lane's test run (259 passed) is its record, not evidence here; this lane ran no builds/tests per its brief.
- Flip-ready: 0045c530 (1 / 1 in scope).
