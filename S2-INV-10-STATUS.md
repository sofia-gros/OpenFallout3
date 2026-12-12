# S2-INV-10 STATUS — investigation lane INV-10 (COMPLETE)

- Question: concrete runtime value of canon global at 0x01032adc (point-at-distance limit read by function at row 007de400 in f3blk_007c0000_o2.cpp)
- Started 2026-12-07 20:02 JST; completed 2026-12-07 ~20:10 JST. Read-only analysis. No port code modified, no ledger flip, no push, no PC work.
- Pre-authorization: project own work pre-authorized (2026-11-26, reaffirmed 2026-12-07). No tool result was flagged in this lane.

## ANSWER: 256.0f (float32 bits 0x43800000, bytes 00 00 80 43)

## How it was proven (full chain in inv-10/evidence.txt)
1. Route 1 (canon setter trace): symbol name is DAT_01032adc (f3blk_007c0000_o2.cpp:20832, declared `extern const float`). Whole-corpus grep found only declarations + reads (007de400 read at :21208; 007f1040 cases 1/4; shadowscenelight radius; blk_00b80000 ClipUpperRadius). Assignment grep `DAT_01032adc\s*=[^=]` over f3_decomp/src = 0 hits. No setter/initializer exists — it is a compile-time constant, not a runtime-initialized variable.
2. Route 2 (binary): the literal address 0x01032adc is never referenced by the original exe (whole-file scan for pointer bytes DC 2A 03 01 = 0 occurrences; md5 cca1519163124089e768cfe336c416a5, playercam-work/Fallout3.exe). Disassembly of the real function at 0x007de400 shows the limit load at 0x007de792: `flds 0xdc2e08` (bytes d9 05 08 2e dc 00), in the exact canon context (default flds 0xdcb248=128.0f; speed *0.5 (0xdb7de8) > 100.0 (0xdba730)). Decomp build map f3_decomp/build/units.json independently maps `?DAT_01032adc@@3MB/3MA` -> 0x00dc2e08, where `__real@43800000` and `_g_maxDist` also resolve. All binary references to 0xdc2e08 are `flds` (read-only; .rdata).
3. Route 3 (file bytes): VA 0x00dc2e08 in .rdata -> file offset 0x9c1808 -> bytes 00 00 80 43 = 256.0f. Cross-checked via second consumer 0x007f1040 (cases load dc2e08 / dcb248=128.0 / dc31b4=512.0, matching canon switch).

## Note on VV-66's hold
VV-66 took the decompiler's corpus name as the original binary's address. That address is unreferenced in the original exe (and, incidentally, it does lie within .data's raw range — file offset 0xc30cdc, bytes zero — contrary to the "beyond raw size" note; either way it is not the global). The real address is the .rdata constant-pool entry 0x00dc2e08. No runtime memory read is needed; the value is fully proven from file bytes + disassembly.

## Recommendation
Row 007de400's seam input `limit_global_value` = 256.0f. Port-code change / ledger flip are for the owning fix/re-audit lanes (this lane is read-only).
