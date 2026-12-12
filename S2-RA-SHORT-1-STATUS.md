# S2-RA-SHORT-1 — Independent re-audit of SHORT slice 1 (FINAL, VM-side; PC reproduction outstanding)

Auditor: independent RA lane (did not write the implementation). Date: 2026-12-06.
Subject commits: 02cb2ebfa3ed7ff832105e2d770bae6969c6f03b (core, 232 rows) + 089f6b84fd2950eea8179cc4e34839e2cd06d294 (physics, 10 rows), branch port/s2-w114, base 6a0fa42. Sources audited from local copies fetched from the PC worktree before the outage (byte-identical to the impl lane's generated copies in step2-scratch-mech-short-1-impl/).
Canon exe md5: cca1519163124089e768cfe336c416a5 — VERIFIED on the VM copy (p12-3-scratch/Fallout3.exe).
Method: my own capstone (detail-mode) disassembly of all 250 bodies from the binary (scratch step2-scratch-ra-short-1/mydis.json), scripted element comparison of every binary immediate / memory displacement / global address / scale against the literals in each Rust body (compare.json), scripted shape checks (movsx/movzx/shr/imul/setcc/fld/fild/lea), plus hand-checking of ~80 bodies across every sub-shape (constant returns, vtable-word stores, byte/word/dword field loads and stores, global loads/stores, pointer-chase loads at 1 and 2 levels, indexed table loads with signed-byte and dword indices, flag-bit tests, sete/setne/setg compares, shr-7 and mask extracts, add/or/sub-1 field updates, imul square, fld/fstp float copies, address-of-field, the mov-al-through-pointer row #242).

## PC-DOWN NOTICE (2026-12-06 07:55 JST)
The owner's PC crashed and SSH became unreachable during this audit. Per coordinator instruction: all PC access stopped. **The PC test-count reproduction step (cargo test -p fo3_gamebryo_core / -p fo3_physics) is BLOCKED-PC-DOWN and is recorded as NOT DONE; the impl lane's claimed counts (1075/0 and 53/0) are NOT treated as reproduced by this audit.** The warning count for the two new files is likewise BLOCKED-PC-DOWN (not verified). Both items are outstanding and must be run when the PC recovers. All other verdicts below rest on VM-side evidence only (binary disassembly + fetched source copies) and are final.

## Verdict (a) — Row traces: 230 PASS / 12 FAIL of 242
Every implemented row's value trace (instruction sequence, immediates, offsets, global addresses, access widths, masks/shifts, sign/zero extension, store order) matches the binary element-for-element, EXCEPT the ret-IMM element on 12 rows: the canon body ends in `ret N` (callee cleans N bytes of stack arguments that the body ignores), while the Rust function models zero stack arguments, so the callee-cleanup size and the function's stack arity are lost. Failing rows: #2 (ret 0x14, 5 ignored stack arg(s) unmodelled), #146 (ret 0x4, 1 ignored stack arg(s) unmodelled), #182 (ret 0x8, 2 ignored stack arg(s) unmodelled), #186 (ret 0x8, 2 ignored stack arg(s) unmodelled), #194 (ret 0xc, 3 ignored stack arg(s) unmodelled), #198 (ret 0x4, 1 ignored stack arg(s) unmodelled), #225 (ret 0x10, 4 ignored stack arg(s) unmodelled), #226 (ret 0x18, 6 ignored stack arg(s) unmodelled), #227 (ret 0x8, 2 ignored stack arg(s) unmodelled), #230 (ret 0x4, 1 ignored stack arg(s) unmodelled), #231 (ret 0x34, 13 ignored stack arg(s) unmodelled), #232 (ret 0xc, 3 ignored stack arg(s) unmodelled). Per-row table below.
Note on register residue: rows whose canon body is `mov al/ax, ...` or a bare `setcc al` leave the upper bits of EAX to the caller; the Rust typed returns (u8/u16/bool) model the ledger signature's declared return width, which is the defined part of the trace. Row #242 is the exception that proves the rule: its canon signature returns a dword, and the impl correctly reproduces `(p & 0xffffff00) | byte`. I do not fail rows on undefined upper-EAX residue.

## Verdict (b) — Memory-model approach: CONDITIONAL PASS (value trace) / FAIL (ABI completeness)
ShortRowMemory (address-keyed byte map, little-endian, unset reads 0, wrapping address arithmetic) preserves, for these ≤3-instruction rows: exact addresses/offsets, access width at the value level, masking, sign/zero extension (read_i8 vs read_u8 chosen correctly per movsx/movzx — verified per row), float bit patterns (from_bits/to_bits, no arithmetic), and store order (sequential statements; verified on the two-store rows #59, #98, #103, #131, #224, #240). It loses: (1) the ret-IMM / stack-arity element on the 12 rows above — the model has no place to record ignored stack arguments or callee cleanup; (2) typed-field semantics — fields are raw addresses, so nothing distinguishes e.g. a vtable word at +0 from any other dword, and integration into typed owner structs remains unproven work, not a property of this slice; (3) x87-stack and flag side effects are modelled only through their defined return values. As a staging model for value traces it is sound; as a claim of 100% function-level equivalence it fails on the 12 ret-IMM rows.

## Verdict (c) — Test adequacy: FAIL (independence PASS, mutation sensitivity FAIL on named rows)
Independence (the TJ lesson): PASS for all 242. Every test's expected value is an independent literal (sentinels 0xa5c31234 / 0x0badf00d / 0xbeef / -13.25 / 0xfe→0xff flag pairs, literal addresses and offsets written out in the test). No test computes its expectation from the row code, a row table, or the memory model under test; there is no row table in the code at all.
Mutation sensitivity: FAIL on the following. (i) Vacuous zero-store tests — the test runs on fresh memory (all bytes 0), calls a store-0 row, and asserts 0 at the target: the test passes even if the function is a no-op or stores to a wrong offset. Rows #12, #13, #28, #58, #93, #132, #137, #146, #163, #165, #184, #185, #190, #218, and partially #59 (its +0x178 zero-store is vacuous; its +0x54 store of 3 is pinned). Contrast #49 and #103, which correctly pre-fill 9 before clearing. (ii) Width-weak zero-extended loads — sentinel 0x7d/0xff in a single byte with all neighbour bytes unset, so a wider read returns the same value and a wrong-width impl passes: rows #7, #21 (word loads), #66, #67, #77, #111, #125, #149 (byte loads), #117, #247, #248 (masked/shifted byte loads), #242 (byte component). All other rows' tests pin immediate/offset/address/value with full-width or distinguishing sentinels (including negative-index cases on #68/#145 and wrap-around on #157). These are test defects only: my binary comparison verifies the impl values are currently correct on every one of these rows.

## Verdict (d) — The 8 rejects: ALL CONFIRMED valid
Each rejected body, from my own disassembly, contains a call to a callee that is not modelled, and the call is a trace element (side effects and, for #97/#191, the returned value itself). None of the 8 is a clean SHORT sub-shape. #76 push 0; call 0x8b64c0; ret. #95 push ecx; call 0x5187a0; ret. #97 call 0x619750; mov [0xf50b78], al; ret (stores the callee's return byte — the least rejectable-looking and still correct to reject). #99 call 0x619ed0; mov al,1; ret. #101 call 0x491eb0; mov al,1; ret. #102 call 0x6194f0; mov al,1; ret. #191 push 0; call 0x6aff40; ret (ledger trace: return value is the callee's). #211 call dword ptr [0xd9b10c]; ret 4 (indirect through an unmodelled pointer).

## Verdict (e) — The 7 claimed ledger-trace disagreements: 6 CONFIRMED, 1 REFUTED (#162)
Binary governs and the impl used the binary immediate in all 7 rows (verified in code and pinned in tests). Ledger traces checked directly in audit/chunks/: #1 ledger-G345:102 names &DAT_0109c28c, binary stores imm 0x00db3930 — trace WRONG. #9 ledger-G345:313 names &DAT_010a2554, binary imm 0x00db7758 — WRONG. #11 ledger-G348:187 names &DAT_0102e388, binary imm 0x00db7898 — WRONG. #22 ledger-G349:242 names &DAT_0102e388, binary imm 0x00dbb8fc — WRONG. #25 ledger-G312:4 names &DAT_0102e388, binary imm 0x00dbca38 — WRONG. #26 ledger-G352:239 names &DAT_010f1a84, binary imm 0x00dbd3d8 — WRONG. These 6 are repair-round items against the ledger traces. **#162 REFUTED: ledger-S013:7 trace reads 'ASN field4 = 0xdc4dc0', which AGREES with the binary (mov dword ptr [ecx+4], 0xdc4dc0) and with the impl. There is no disagreement on #162; the impl lane's claim for this row is itself in error and should not become a repair item.**

## Hygiene
Decompiler identifiers in the two new files: NONE (grep for FUN_/DAT_/Cls_/param_ over the fetched copies = 0 hits; function names are short_<VA> only). Warning count for the two new files: BLOCKED-PC-DOWN (not verified). Test-count reproduction: BLOCKED-PC-DOWN (not done; see notice above).

## Per-row verdict table (242 implemented rows)
| # | VA | verdict | failing / notable element |
|---|---|---|---|
| 1 | 004023c0 | PASS | all elements match (binary disasm vs Rust body) |
| 2 | 00404d90 | FAIL | ret 0x14: canon callee cleans 20 bytes (5 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 3 | 00405780 | PASS | all elements match (binary disasm vs Rust body) |
| 4 | 00407b60 | PASS | all elements match (binary disasm vs Rust body) |
| 5 | 0041eae0 | PASS | all elements match (binary disasm vs Rust body) |
| 6 | 00422810 | PASS | all elements match (binary disasm vs Rust body) |
| 7 | 00422880 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 8 | 00423bd0 | PASS | all elements match (binary disasm vs Rust body) |
| 9 | 00423f40 | PASS | all elements match (binary disasm vs Rust body) |
| 10 | 004248e0 | PASS | all elements match (binary disasm vs Rust body) |
| 11 | 00424900 | PASS | all elements match (binary disasm vs Rust body) |
| 12 | 004272d0 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 13 | 004280b0 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 14 | 0042b3b0 | PASS | all elements match (binary disasm vs Rust body) |
| 15 | 00432f10 | PASS | all elements match (binary disasm vs Rust body) |
| 16 | 00433530 | PASS | all elements match (binary disasm vs Rust body) |
| 17 | 00433fe0 | PASS | all elements match (binary disasm vs Rust body) |
| 18 | 004343b0 | PASS | all elements match (binary disasm vs Rust body) |
| 19 | 004343c0 | PASS | all elements match (binary disasm vs Rust body) |
| 20 | 004343d0 | PASS | all elements match (binary disasm vs Rust body) |
| 21 | 0043c5f0 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 22 | 0044e820 | PASS | all elements match (binary disasm vs Rust body) |
| 23 | 0044f5b0 | PASS | all elements match (binary disasm vs Rust body) |
| 24 | 0044f5c0 | PASS | all elements match (binary disasm vs Rust body) |
| 25 | 00451790 | PASS | all elements match (binary disasm vs Rust body) |
| 26 | 00456750 | PASS | all elements match (binary disasm vs Rust body) |
| 27 | 00456770 | PASS | all elements match (binary disasm vs Rust body) |
| 28 | 00456780 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 29 | 00456960 | PASS | all elements match (binary disasm vs Rust body) |
| 30 | 0045b8d0 | PASS | all elements match (binary disasm vs Rust body) |
| 31 | 0045c930 | PASS | all elements match (binary disasm vs Rust body) |
| 32 | 00465190 | PASS | all elements match (binary disasm vs Rust body) |
| 33 | 00469130 | PASS | all elements match (binary disasm vs Rust body) |
| 34 | 0046c1f0 | PASS | all elements match (binary disasm vs Rust body) |
| 35 | 0046c620 | PASS | all elements match (binary disasm vs Rust body) |
| 36 | 0046c720 | PASS | all elements match (binary disasm vs Rust body) |
| 37 | 004750a0 | PASS | all elements match (binary disasm vs Rust body) |
| 38 | 004750b0 | PASS | all elements match (binary disasm vs Rust body) |
| 39 | 00475600 | PASS | all elements match (binary disasm vs Rust body) |
| 40 | 00475630 | PASS | all elements match (binary disasm vs Rust body) |
| 41 | 00475770 | PASS | all elements match (binary disasm vs Rust body) |
| 42 | 00475820 | PASS | all elements match (binary disasm vs Rust body) |
| 43 | 0047aee0 | PASS | all elements match (binary disasm vs Rust body) |
| 44 | 00491880 | PASS | all elements match (binary disasm vs Rust body) |
| 45 | 00494140 | PASS | all elements match (binary disasm vs Rust body) |
| 46 | 0049c560 | PASS | all elements match (binary disasm vs Rust body) |
| 47 | 004a0640 | PASS | all elements match (binary disasm vs Rust body) |
| 48 | 004a07f0 | PASS | all elements match (binary disasm vs Rust body) |
| 49 | 004a3320 | PASS | all elements match (binary disasm vs Rust body) |
| 50 | 004a4bc0 | PASS | all elements match (binary disasm vs Rust body) |
| 51 | 004a7c60 | PASS | all elements match (binary disasm vs Rust body) |
| 52 | 004add40 | PASS | all elements match (binary disasm vs Rust body) |
| 53 | 004ae3b0 | PASS | all elements match (binary disasm vs Rust body) |
| 54 | 004ae420 | PASS | all elements match (binary disasm vs Rust body) |
| 55 | 004af1b0 | PASS | all elements match (binary disasm vs Rust body) |
| 56 | 004af640 | PASS | all elements match (binary disasm vs Rust body) |
| 57 | 004afa40 | PASS | all elements match (binary disasm vs Rust body) |
| 58 | 004b4470 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 59 | 004b4cf0 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 60 | 004b4f80 | PASS | all elements match (binary disasm vs Rust body) |
| 61 | 004ba4e0 | PASS | all elements match (binary disasm vs Rust body) |
| 62 | 004ba670 | PASS | all elements match (binary disasm vs Rust body) |
| 63 | 004bb080 | PASS | all elements match (binary disasm vs Rust body) |
| 64 | 004bb0a0 | PASS | all elements match (binary disasm vs Rust body) |
| 65 | 004bb5e0 | PASS | all elements match (binary disasm vs Rust body) |
| 66 | 004bc700 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 67 | 004bc710 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 68 | 004bf4f0 | PASS | all elements match (binary disasm vs Rust body) |
| 69 | 004c0120 | PASS | all elements match (binary disasm vs Rust body) |
| 70 | 004c0150 | PASS | all elements match (binary disasm vs Rust body) |
| 71 | 004c0160 | PASS | all elements match (binary disasm vs Rust body) |
| 72 | 004c0170 | PASS | all elements match (binary disasm vs Rust body) |
| 73 | 004c1f40 | PASS | all elements match (binary disasm vs Rust body) |
| 74 | 004c38b0 | PASS | all elements match (binary disasm vs Rust body) |
| 75 | 004c38e0 | PASS | all elements match (binary disasm vs Rust body) |
| 77 | 004d2b10 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 78 | 004d2b20 | PASS | all elements match (binary disasm vs Rust body) |
| 79 | 004d3f10 | PASS | all elements match (binary disasm vs Rust body) |
| 80 | 004d5110 | PASS | all elements match (binary disasm vs Rust body) |
| 81 | 004e5cd0 | PASS | all elements match (binary disasm vs Rust body) |
| 82 | 004e5d40 | PASS | all elements match (binary disasm vs Rust body) |
| 83 | 004e6350 | PASS | all elements match (binary disasm vs Rust body) |
| 84 | 004e6480 | PASS | all elements match (binary disasm vs Rust body) |
| 85 | 004fe210 | PASS | all elements match (binary disasm vs Rust body) |
| 86 | 005010f0 | PASS | all elements match (binary disasm vs Rust body) |
| 87 | 00501100 | PASS | all elements match (binary disasm vs Rust body) |
| 88 | 00501180 | PASS | all elements match (binary disasm vs Rust body) |
| 89 | 00501200 | PASS | all elements match (binary disasm vs Rust body) |
| 90 | 00506390 | PASS | all elements match (binary disasm vs Rust body) |
| 91 | 005063b0 | PASS | all elements match (binary disasm vs Rust body) |
| 92 | 00507290 | PASS | all elements match (binary disasm vs Rust body) |
| 93 | 0050c9d0 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 94 | 00516780 | PASS | all elements match (binary disasm vs Rust body) |
| 96 | 0051e130 | PASS | all elements match (binary disasm vs Rust body) |
| 98 | 0051ea20 | PASS | all elements match (binary disasm vs Rust body) |
| 100 | 0052a5e0 | PASS | all elements match (binary disasm vs Rust body) |
| 103 | 0x0052fa30 | PASS | all elements match (binary disasm vs Rust body) |
| 104 | 0053dcd0 | PASS | all elements match (binary disasm vs Rust body) |
| 105 | 0053dd10 | PASS | all elements match (binary disasm vs Rust body) |
| 106 | 005429f0 | PASS | all elements match (binary disasm vs Rust body) |
| 107 | 00544680 | PASS | all elements match (binary disasm vs Rust body) |
| 108 | 0054b770 | PASS | all elements match (binary disasm vs Rust body) |
| 109 | 0054b780 | PASS | all elements match (binary disasm vs Rust body) |
| 110 | 0054bd60 | PASS | all elements match (binary disasm vs Rust body) |
| 111 | 0054bef0 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 112 | 0054dc30 | PASS | all elements match (binary disasm vs Rust body) |
| 113 | 0054de70 | PASS | all elements match (binary disasm vs Rust body) |
| 114 | 0054de90 | PASS | all elements match (binary disasm vs Rust body) |
| 115 | 00551030 | PASS | all elements match (binary disasm vs Rust body) |
| 116 | 005524e0 | PASS | all elements match (binary disasm vs Rust body) |
| 117 | 00552a10 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 118 | 00552a20 | PASS | all elements match (binary disasm vs Rust body) |
| 119 | 00552a30 | PASS | all elements match (binary disasm vs Rust body) |
| 120 | 005539b0 | PASS | all elements match (binary disasm vs Rust body) |
| 121 | 005539d0 | PASS | all elements match (binary disasm vs Rust body) |
| 122 | 005539e0 | PASS | all elements match (binary disasm vs Rust body) |
| 123 | 005539f0 | PASS | all elements match (binary disasm vs Rust body) |
| 124 | 0055a020 | PASS | all elements match (binary disasm vs Rust body) |
| 125 | 0055c780 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 126 | 0055f000 | PASS | all elements match (binary disasm vs Rust body) |
| 127 | 0055f3f0 | PASS | all elements match (binary disasm vs Rust body) |
| 128 | 00563f50 | PASS | all elements match (binary disasm vs Rust body) |
| 129 | 00565da0 | PASS | all elements match (binary disasm vs Rust body) |
| 130 | 00569370 | PASS | all elements match (binary disasm vs Rust body) |
| 131 | 00578180 | PASS | all elements match (binary disasm vs Rust body) |
| 132 | 0057f110 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 133 | 0x00581a50 | PASS | all elements match (binary disasm vs Rust body) |
| 134 | 0x00582630 | PASS | all elements match (binary disasm vs Rust body) |
| 135 | 00589a00 | PASS | all elements match (binary disasm vs Rust body) |
| 136 | 005938f0 | PASS | all elements match (binary disasm vs Rust body) |
| 137 | 0059acc0 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 138 | 0059fa50 | PASS | all elements match (binary disasm vs Rust body) |
| 139 | 0059fb20 | PASS | all elements match (binary disasm vs Rust body) |
| 140 | 0059ff00 | PASS | all elements match (binary disasm vs Rust body) |
| 141 | 0x0059ff10 | PASS | all elements match (binary disasm vs Rust body) |
| 142 | 0x0059ff20 | PASS | all elements match (binary disasm vs Rust body) |
| 143 | 0x0059ff30 | PASS | all elements match (binary disasm vs Rust body) |
| 144 | 005a3b80 | PASS | all elements match (binary disasm vs Rust body) |
| 145 | 005a7730 | PASS | all elements match (binary disasm vs Rust body) |
| 146 | 005abc80 | FAIL | ret 0x4: canon callee cleans 4 bytes (1 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 147 | 005acce0 | PASS | all elements match (binary disasm vs Rust body) |
| 148 | 005ad260 | PASS | all elements match (binary disasm vs Rust body) |
| 149 | 005ad6b0 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 150 | 005af1c0 | PASS | all elements match (binary disasm vs Rust body) |
| 151 | 005af380 | PASS | all elements match (binary disasm vs Rust body) |
| 152 | 005b0510 | PASS | all elements match (binary disasm vs Rust body) |
| 153 | 005b05e0 | PASS | all elements match (binary disasm vs Rust body) |
| 154 | 005b60d0 | PASS | all elements match (binary disasm vs Rust body) |
| 155 | 005b84c0 | PASS | all elements match (binary disasm vs Rust body) |
| 156 | 005b84d0 | PASS | all elements match (binary disasm vs Rust body) |
| 157 | 005b84e0 | PASS | all elements match (binary disasm vs Rust body) |
| 158 | 005b8e30 | PASS | all elements match (binary disasm vs Rust body) |
| 159 | 005e3000 | PASS | all elements match (binary disasm vs Rust body) |
| 160 | 005fc720 | PASS | all elements match (binary disasm vs Rust body) |
| 161 | 005fc770 | PASS | all elements match (binary disasm vs Rust body) |
| 162 | 00600960 | PASS | all elements match; see verdict (e) — no ledger disagreement exists on this row |
| 163 | 00607030 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 164 | 006154f0 | PASS | all elements match (binary disasm vs Rust body) |
| 165 | 00615500 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 166 | 006191e0 | PASS | all elements match (binary disasm vs Rust body) |
| 167 | 00619a80 | PASS | all elements match (binary disasm vs Rust body) |
| 168 | 0061a040 | PASS | all elements match (binary disasm vs Rust body) |
| 169 | 0061a5b0 | PASS | all elements match (binary disasm vs Rust body) |
| 170 | 0061a5c0 | PASS | all elements match (binary disasm vs Rust body) |
| 171 | 0061a5d0 | PASS | all elements match (binary disasm vs Rust body) |
| 172 | 0061a5e0 | PASS | all elements match (binary disasm vs Rust body) |
| 173 | 0061a5f0 | PASS | all elements match (binary disasm vs Rust body) |
| 174 | 0061a680 | PASS | all elements match (binary disasm vs Rust body) |
| 175 | 0061a810 | PASS | all elements match (binary disasm vs Rust body) |
| 176 | 0061a840 | PASS | all elements match (binary disasm vs Rust body) |
| 177 | 0061a870 | PASS | all elements match (binary disasm vs Rust body) |
| 178 | 0061a9d0 | PASS | all elements match (binary disasm vs Rust body) |
| 179 | 0061ab40 | PASS | all elements match (binary disasm vs Rust body) |
| 180 | 0061e240 | PASS | all elements match (binary disasm vs Rust body) |
| 181 | 0061e7a0 | PASS | all elements match (binary disasm vs Rust body) |
| 182 | 0068b850 | FAIL | ret 0x8: canon callee cleans 8 bytes (2 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 183 | 006995c0 | PASS | all elements match (binary disasm vs Rust body) |
| 184 | 0069e400 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 185 | 0069e4d0 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 186 | 006a0250 | FAIL | ret 0x8: canon callee cleans 8 bytes (2 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 187 | 006a05b0 | PASS | all elements match (binary disasm vs Rust body) |
| 188 | 006a05c0 | PASS | all elements match (binary disasm vs Rust body) |
| 189 | 006a30b0 | PASS | all elements match (binary disasm vs Rust body) |
| 190 | 006a7210 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 192 | 006b19c0 | PASS | all elements match (binary disasm vs Rust body) |
| 193 | 006b5ad0 | PASS | all elements match (binary disasm vs Rust body) |
| 194 | 006b75f0 | FAIL | ret 0xc: canon callee cleans 12 bytes (3 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 195 | 006b8970 | PASS | all elements match (binary disasm vs Rust body) |
| 196 | 006b8c10 | PASS | all elements match (binary disasm vs Rust body) |
| 197 | 006bc580 | PASS | all elements match (binary disasm vs Rust body) |
| 198 | 006be840 | FAIL | ret 0x4: canon callee cleans 4 bytes (1 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 199 | 006c0eb0 | PASS | all elements match (binary disasm vs Rust body) |
| 200 | 006c8430 | PASS | all elements match (binary disasm vs Rust body) |
| 201 | 006cd5f0 | PASS | all elements match (binary disasm vs Rust body) |
| 202 | 006ce2b0 | PASS | all elements match (binary disasm vs Rust body) |
| 203 | 006d4170 | PASS | all elements match (binary disasm vs Rust body) |
| 204 | 006d4290 | PASS | all elements match (binary disasm vs Rust body) |
| 205 | 006d45c0 | PASS | all elements match (binary disasm vs Rust body) |
| 206 | 006d45d0 | PASS | all elements match (binary disasm vs Rust body) |
| 207 | 006d82a0 | PASS | all elements match (binary disasm vs Rust body) |
| 208 | 006e2640 | PASS | all elements match (binary disasm vs Rust body) |
| 209 | 006e28a0 | PASS | all elements match (binary disasm vs Rust body) |
| 210 | 006e2d90 | PASS | all elements match (binary disasm vs Rust body) |
| 212 | 006e4040 | PASS | all elements match (binary disasm vs Rust body) |
| 213 | 006f0300 | PASS | all elements match (binary disasm vs Rust body) |
| 214 | 006f4c20 | PASS | all elements match (binary disasm vs Rust body) |
| 215 | 006f50b0 | PASS | all elements match (binary disasm vs Rust body) |
| 216 | 006f57f0 | PASS | all elements match (binary disasm vs Rust body) |
| 217 | 006f7f40 | PASS | all elements match (binary disasm vs Rust body) |
| 218 | 006f8d00 | PASS (trace) | all elements match; test adequacy FAIL — vacuous zero-store test (verdict c) |
| 219 | 006f8d60 | PASS | all elements match (binary disasm vs Rust body) |
| 220 | 006f8d90 | PASS | all elements match (binary disasm vs Rust body) |
| 221 | 006f8dc0 | PASS | all elements match (binary disasm vs Rust body) |
| 222 | 006f8e20 | PASS | all elements match (binary disasm vs Rust body) |
| 223 | 00702da0 | PASS | all elements match (binary disasm vs Rust body) |
| 224 | 00721970 | PASS | all elements match (binary disasm vs Rust body) |
| 225 | 00721a40 | FAIL | ret 0x10: canon callee cleans 16 bytes (4 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 226 | 00727080 | FAIL | ret 0x18: canon callee cleans 24 bytes (6 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 227 | 007270e0 | FAIL | ret 0x8: canon callee cleans 8 bytes (2 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 228 | 007270f0 | PASS | all elements match (binary disasm vs Rust body) |
| 229 | 00727110 | PASS | all elements match (binary disasm vs Rust body) |
| 230 | 00727170 | FAIL | ret 0x4: canon callee cleans 4 bytes (1 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 231 | 00727190 | FAIL | ret 0x34: canon callee cleans 52 bytes (13 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 232 | 007271b0 | FAIL | ret 0xc: canon callee cleans 12 bytes (3 ignored stack arg(s)); Rust fn models 0 stack args — ret-IMM/arity element lost. Value trace otherwise matches. |
| 233 | 007271f0 | PASS | all elements match (binary disasm vs Rust body) |
| 234 | 00727200 | PASS | all elements match (binary disasm vs Rust body) |
| 235 | 007279a0 | PASS | all elements match (binary disasm vs Rust body) |
| 236 | 00727ad0 | PASS | all elements match (binary disasm vs Rust body) |
| 237 | 00727d90 | PASS | all elements match (binary disasm vs Rust body) |
| 238 | 00727da0 | PASS | all elements match (binary disasm vs Rust body) |
| 239 | 007281e0 | PASS | all elements match (binary disasm vs Rust body) |
| 240 | 00728240 | PASS | all elements match (binary disasm vs Rust body) |
| 241 | 007289b0 | PASS | all elements match (binary disasm vs Rust body) |
| 242 | 0072a3c0 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 243 | 007307a0 | PASS | all elements match (binary disasm vs Rust body) |
| 244 | 00730960 | PASS | all elements match (binary disasm vs Rust body) |
| 245 | 00730ee0 | PASS | all elements match (binary disasm vs Rust body) |
| 246 | 007348c0 | PASS | all elements match (binary disasm vs Rust body) |
| 247 | 0073aee0 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 248 | 0073af40 | PASS (trace) | all elements match; test adequacy weak on width (verdict c) |
| 249 | 0073afa0 | PASS | all elements match (binary disasm vs Rust body) |
| 250 | 0073b010 | PASS | all elements match (binary disasm vs Rust body) |

## Rejected rows (not implemented, verified)
| # | VA | reject verdict | binary body |
|---|---|---|---|
| 76 | 004c3910 | REJECT CONFIRMED | call 0x8b64c0 |
| 95 | 00518a70 | REJECT CONFIRMED | call 0x5187a0 |
| 97 | 0051e270 | REJECT CONFIRMED | call 0x619750 + store of returned byte to 0xf50b78 |
| 99 | 0x005224d0 | REJECT CONFIRMED | call 0x619ed0 |
| 101 | 0x0052e4e0 | REJECT CONFIRMED | call 0x491eb0 |
| 102 | 0x0052e620 | REJECT CONFIRMED | call 0x6194f0 |
| 191 | 006b0130 | REJECT CONFIRMED | call 0x6aff40 |
| 211 | 006e4030 | REJECT CONFIRMED | indirect call dword ptr [0xd9b10c], ret 4 |

Scratch evidence: ~/workspace/openfallout3/step2-scratch-ra-short-1/ (mydis.json — my disassembly of all 250; compare.json — per-row numeric comparison; rustfuncs.json / tests.json — parsed impl and tests; audit.py).
