# S2-RA-S003-NEXT14-FIX — scoped re-audit of 0044b3b0 precision fix

- Started 2026-12-05 07:40 JST, completed same day. Scope: exactly ONE row, ledger-S003 0044b3b0, clamp_object_to_stage timer-set expression in crates/fo3_esm/src/destructible.rs. Fix commit 05dd3389c625712a69ec7f243ba8a98a551a06e0 on A:\Project\openfo3-s2-w01, stacked on NEXT15 8ab00d4 on NEXT14 abf6f5d (stack + clean tree confirmed on PC via git log/status).
- VERDICT: PASS (see element-level reasoning below). Row is flip-ready pending the PC batch at the same stack HEAD (05dd338). No ledger flip made by this lane; no PC build/test run by this lane.

## 1. Canon disassembly (VM exe copy, objdump, Intel syntax) — CONFIRMED
Full x87 stack trace of 0044b3b0 in ~/workspace/openfallout3/playercam-work/Fallout3.exe:
- 0x44b3eb fild total (extended); 0x44b3f7 fadd 2^32 (f32 const at 0xdb5744) if signed-negative (unsigned-conversion idiom); **0x44b3fd fstp dword [esp+0x18] — total rounded once to f32**; **0x44b409 fld dword [esp+0x18] — that f32 reloaded (exact in extended)**. This f32 value survives on the x87 stack (as st1) all the way to the timer multiply: it is `maximum`. Fix record's 0x44b3fd/0x44b409 round-trip claim CONFIRMED from the bytes.
- Intervening computation: 0x44b401 fld qword [0xdba730] = **100.0 (f64 const, verified in .rdata)**; fmul st(1) → health×100; fld/fld/fdivp st(3) → limit = (health×100)/maximum stored f32 at 0x44b413; ceil/fistp sequence pops everything except **[100.0, maximum]** (st0=100.0, st1=maximum at 0x44b4ce).
- Timer set: 0x44b4ce fild dword [esp+0x28] (enabled, the stage threshold byte, as integer → extended); **0x44b4d4 fdivrp st(1),st → enabled/100 first** (extended precision); **0x44b4d6 fmulp st(1),st → × maximum** (extended); **0x44b4d8 fstp dword [esp+0x28] — the single f32 rounding point**. Operation order, extended-precision evaluation, and single rounding all CONFIRMED.

## 2. Diff scope — CONFIRMED
PC `git diff 8ab00d4 05dd338`: exactly 1 file (crates/fo3_esm/src/destructible.rs), 42 insertions / 2 deletions = (a) doc note on clamp_object_to_stage (3 lines), (b) the one expression `(enabled as f32 / 100.0) * maximum` → `((enabled as f64 / 100.0) * (maximum as f64)) as f32` (formula order unchanged), (c) new test clamp_timer_value_uses_single_rounding (38 lines). Nothing else in the file changed.
Code independently obtained via PC `git archive` of 05dd338 (single tar, scp one file with inline quoted options) into ~/workspace/openfallout3/step2-scratch-ra-next14fix/; SHA-256 verified identical both sides: 7c6421a7ba23a82b90dd01009e5b3c2ff4451529d237f13bf2d763d90c48baa0. Archived source matches the diff: line 499 `let maximum = (list.total as u32 as f64) as f32;` (maximum is already the f32-rounded total, so its f64 conversion at line 520 is exact — mirrors canon's fstp/fld round-trip), line 520 carries the fixed expression.

## 3. Test expected bits — canon-derived, CONFIRMED independently
Recomputed in Python two ways: (i) IEEE f64 arithmetic (enabled/100.0)×maximum + single f32 rounding; (ii) exact rational arithmetic (Fraction) rounded once to f32 (the true canon result). Both agree with the test:
- (enabled=3, total=3) → 0x3db851ec ✓
- (enabled=1, total=9) → 0x3db851ec ✓
- (enabled=3, total=10) → 0x3e99999a ✓
All three cases discriminate: the old f32-throughout path yields 0x3db851eb / 0x3db851eb / 0x3e999999 respectively (one ulp lower), so the test would fail on the pre-fix code.

## 4. Naming — clean
Grep over all changed lines (doc note, expression, test) for decompiler identifiers (FUN_/DAT_/param_/uVar/local_/sub_ patterns): no matches. Names are descriptive (clamp_timer_value_uses_single_rounding, threshold, maximum, expected_bits).

## Verdict
**PASS for row 0044b3b0.** The sole failing element from S2-RA-S003-NEXT14 (precision) is fixed exactly as prescribed: division before multiplication, evaluated above f32 precision with maximum taken as the f32-rounded total (exact in f64), and a single final rounding to f32 — matching the binary's x87 extended evaluation with its single fstp rounding. The row is flip-ready pending the PC batch at the same stack HEAD (05dd3389c625712a69ec7f243ba8a98a551a06e0).
