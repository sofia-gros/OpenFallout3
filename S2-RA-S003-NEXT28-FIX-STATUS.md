# S2-RA-S003-NEXT28-FIX — Status

Lane: S2-RA-S003-NEXT28-FIX (VM scoped independent re-audit, ONE element)
Scope: conversion element of row 0045bd90 only, at fix commit 78aea298673889ec02d3eb22f50cc2cc3d865fd3 (PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01, parent a2d8eed).
Mode: READ-ONLY. No ledger/code edits.

## Stage log
- 2026-12-05 11:52 JST — Lane started. Status file created.
- Read predecessor records S2-W3-S003-NEXT28-FIX-STATUS.md and S2-W3-S003-NEXT28-FIX2-STATUS.md (diff scope +57/−5 one file; VM tests lib 287/0 + integration 37/0).
- PC `git show 78aea29`: HEAD on port/s2-w01 = 78aea298673889ec02d3eb22f50cc2cc3d865fd3, parent a2d8eed, exactly 1 file changed (crates/fo3_esm/src/tagged_holders.rs), +57/−5. Full diff saved to step2-scratch-ra-next28-fix2/diff-78aea29.txt.
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (matches brief).
- Binary disassembly (objdump, VA 0xc00690, .text file offset 0x7ffa90): helper at 0xc00690 gates on flag ds:0x117a76c, stores the double to the stack (fstp) and executes `cvttsd2si eax, QWORD PTR [esp]` at 0xc006a5, then leave/ret. Instruction confirmed.
- Helper semantics independently re-derived from CVTTSD2SI definition and checked case-by-case (see verdict section): exact match.
- Test edge cases checked against instruction-derived expectations: all 12 magic-path cases + alchemy-path NaN correct.
- Naming grep on the 57 added lines: ZERO matches for FUN_/DAT_/Cls_/GlobalObjectO2 and ZERO hex-address literals (0x{4,}).

## Verdict: PASS (single element: f64→i32 conversion in form_value, row 0045bd90, commit 78aea29)

### Binary evidence
CVTTSD2SI (Intel SDM): converts a double to a signed 32-bit integer with truncation toward zero; if the truncated result is not representable in i32, or the operand is NaN, the result is the integer indefinite value 0x80000000 (i32::MIN). The canon helper at 0xc00690 in Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5) executes exactly `cvttsd2si eax,[esp]` at 0xc006a5 after fstp of the incoming double.

### Helper edge-case table (independently verified)
Helper: truncated = value.trunc(); NaN or truncated outside [i32::MIN as f64 = −2147483648.0, i32::MAX as f64 = 2147483647.0] (both exact in f64) → i32::MIN; else truncated as i32 (exact, integral and in range — no saturation possible).
| input | helper | cvttsd2si | test asserts |
|---|---|---|---|
| 2147483648.0 (exactly 2^31) | MIN (trunc > MAX) | indefinite MIN | MIN ✓ |
| 2147483647.0 | MAX | MAX | MAX ✓ |
| 2147483647.5 | MAX (trunc 2147483647) | MAX | MAX ✓ |
| −2147483648.0 (exactly −2^31) | MIN (in-range path) | MIN (representable) | MIN ✓ |
| −2147483648.5 | MIN (trunc toward zero = −2^31, in range) | MIN | MIN ✓ |
| −2147483649.0 | MIN (trunc < MIN) | indefinite MIN | MIN ✓ |
| +inf | MIN | indefinite MIN | MIN ✓ |
| −inf | MIN | indefinite MIN | MIN ✓ |
| NaN (magic path) | MIN | indefinite MIN | MIN ✓ |
| NaN (alchemy path) | MIN | indefinite MIN | MIN ✓ |
| 3.0e9 | MIN | indefinite MIN | MIN ✓ |
| 0.0 / −0.9 | 0 / 0 | 0 / 0 | 0 / 0 ✓ |

### Diff scope
Exactly the recorded scope and nothing else: new private helper `truncate_value_to_i32` + its doc comment, both `result as i32` sites in form_value (magic and alchemy) replaced with the helper, form_value doc comment updated to state the edge semantics, one new test `form_value_conversion_matches_the_original_edges`. No other element of form_value (value-form early return, −1 fallback) touched; no other file changed.

No tool result was flagged during this lane. READ-ONLY: no ledgers or code edited.
