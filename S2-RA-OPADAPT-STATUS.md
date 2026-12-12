# S2-RA-OPADAPT — STATUS (independent re-audit) — FINAL

Lane: independent re-audit of OPADAPT implementation (78 script-opcode adapter thunks, ledger-S008), commit d4c9e935d5b62fcec53026aaf4a3fbc7cefdd1c3 on branch port/s2-w117 (PC worktree A:\Project\openfo3-s2-w117), base 6a0fa42. Auditor did NOT write this code; audited adversarially against the canon binary. No implementation, ledger, or STEP2-STATUS.md files were edited.

## VERDICT: 78 PASS / 0 FAIL

All 78 rows pass every element of the audit standard. No rejects, no test gaps.

## Evidence base (all independently produced by this auditor)
- Canon exe MD5 verified on the VM copy used for disassembly (`~/workspace/openfallout3/work/p3/Fallout3.exe`): **cca1519163124089e768cfe336c416a5** ✓ (matches the required canon MD5).
- Row-list reconstruction, three independent sources, full agreement:
  1. Impl status table (78 rows, lines 40–555).
  2. Census data (`step2-scratch-mech-census-2/rows_clustered.json`): filtering on the exact skeleton string `mov eax,MEM ; mov ecx,MEM ; push eax ; push IMM ; push IMM ; push ecx ; call IMM ; add esp,IMM ; ret` yields exactly 78 rows, all ledger-S008, VA set identical to the impl list.
  3. Ledger file `audit/chunks/ledger-S008.tsv`: every impl (line, VA) pair matches the ledger file line number for that VA (0 mismatches), and every ledger canon_trace for these rows names the same callee VA as the binary call target with argument pattern `(arg3, 0, 0, arg7)` (0 mismatches; row 0x0052b780's trace uses cast spellings `(void*)a3` / `(double*)a7`, same pattern).
  No disagreement between any sources.
- Binary verification (auditor's own script, `step2-scratch-ra-opadapt/verify_binary.py` + `my_binary_verify.json`): PE section mapping computed from the exe itself; for all 78 VAs the 23 body bytes match the exact template `8b 44 24 1c | 8b 4c 24 0c | 50 | 6a 00 | 6a 00 | 51 | e8 <rel32> | 83 c4 10 | c3` — i.e. exactly the 9-instruction skeleton `mov eax,[esp+0x1c]; mov ecx,[esp+0xc]; push eax; push 0; push 0; push ecx; call CALLEE; add esp,0x10; ret`, no extra/missing instruction, exact offsets 0x1c/0xc, both zero pushes in order, plain `ret` (0xc3, not ret-imm). Skeleton failures: **0/78**. Callee VAs computed from each call's rel32 independently; they agree with the impl's binary_verify.json on all 78 (that file was used only as a cross-check, not as evidence).
- Hand verification (objdump, Intel syntax, instruction by instruction) of 10 bodies spanning the range: 0x00521740, 0x005222a0, 0x00524c90, 0x00525200, 0x00529f50, 0x0052a760, 0x0052dad0, 0x0052e990, 0x0052f6c0, 0x00530380 — each exactly the 9-instruction skeleton with the callee shown in the table below.
- Committed code identity: PC `git show --stat d4c9e935` = 2 files, 1099 insertions (opcode_adapters.rs 1098 new, lib.rs +1). Working-tree `crates/fo3_script/src/opcode_adapters.rs` MD5 on PC = D92D5DFD68C82D600757ADE091FF3F88, identical to the copy audited line-by-line in the impl scratch — so the audited text is the committed text. lib.rs diff is exactly one added line, `pub mod opcode_adapters;`, in alphabetical position — wired exactly as claimed.
- Decompiler identifiers: grep of the new module for `FUN_`, `DAT_`, `Cls_`, `param_` = 0 occurrences each, in code and comments ✓.
- Test reproduction (auditor-run, PC, windowless via SSH, private `CARGO_TARGET_DIR=A:\Project\openfo3-s2-w117\target-ra-opadapt`, left untracked on PC like the impl lane's target dir): `cargo test -p fo3_script` → **120 passed / 0 failed**, reproducing the impl's claim exactly (42 baseline + 78 new).

## Blast-radius statement (shared core)
`forward_opcode_call` is the ONLY marshalling code; all 78 entry functions are one-line delegations passing their own descriptor constant (verified mechanically: 78/78 delegations, each fn paired with its own same-VA constant, no exceptions). Verified against the binary at source level:
- Binary stack layout at thunk entry: return address at [esp+0], so handler arg *n* sits at [esp+4n]. [esp+0xc] = arg 3 (index 2), [esp+0x1c] = arg 7 (index 6). Port: `REFERENCE_ARG_INDEX = 2`, `RESULT_ARG_INDEX = 6` ✓.
- Binary push order `push result; push 0; push 0; push reference` leaves the callee's stack args in order (reference, 0, 0, result), and `add esp,0x10` cleans exactly those 4 slots. Port hook is invoked as `hook(callee_address, args[2], 0, 0, args[6])` — same order, same values, both middle slots literal 0 ✓.
- Return pass-through: binary is `call; add esp,0x10; ret` (eax untouched). Port's core is the tail expression `hook(...)`, returned unchanged ✓.
- Per-row variation is ONLY the callee constant: confirmed in the binary (all 78 bodies byte-identical except the call rel32) and in the port (all 78 constants mechanically compared against the binary call targets: 78/78 equal; all 78 doc comments state the same callee as their constant).
- Note (not a divergence): canon signatures vary in declared return type (bool/int/void/etc.), but at the thunk's own trace level the binary uniformly passes eax through with a plain `ret`; the port's uniform u32 pass-through matches that register-level trace for every row.

## Test-adequacy findings
The shared test helper `check_adapter` drives each adapter with distinct per-slot sentinels (reference slot = 0x2222_0003, result slot = 0x3333_0007, all other slots distinct 0x1111_xxxx values), records hook observations, and asserts (i) exactly one hook call, (ii) the observed tuple equals `(expected_callee, 0x2222_0003, 0, 0, 0x3333_0007)`, (iii) the return equals the hook's distinct return sentinel 0x4444_0009. Each test's `expected_callee` is an independent literal in the test (not read from the descriptor constant), and all 78 test literals were mechanically checked against the binary call targets (78/78 equal). Mutation coverage, for **every one of the 78 rows**:
- (a) wrong callee VA → observed callee ≠ expected literal → FAILS the test ✓
- (b) swapped [esp+0xc]/[esp+0x1c] slots → sentinels 0x2222_0003/0x3333_0007 exchange positions in the observed tuple → FAILS ✓
- (c) a zero push becoming non-zero → observed zero_a/zero_b ≠ 0 → FAILS ✓
- (d) return value not passed through → returned ≠ 0x4444_0009 → FAILS ✓
No test gaps on any trace element for any row or group.

## Per-row verdict table
Callee column = binary call target measured by this auditor (identical to the port's descriptor constant and to the test's expected literal for every row). Skeleton column is covered globally: all 78 bodies byte-match the 9-instruction skeleton (see Evidence).

| ledger-S008 line | VA | callee (binary = port) | verdict |
|---|---|---|---|
| 40 | 0x00521740 | 0x50ef60 | PASS |
| 51 | 0x00522180 | 0x50f130 | PASS |
| 52 | 0x005221a0 | 0x50f190 | PASS |
| 54 | 0x00522220 | 0x512ee0 | PASS |
| 56 | 0x005222a0 | 0x512f90 | PASS |
| 57 | 0x005222c0 | 0x513000 | PASS |
| 81 | 0x00523270 | 0x50f2a0 | PASS |
| 107 | 0x00523f10 | 0x50f4d0 | PASS |
| 119 | 0x005246f0 | 0x50f530 | PASS |
| 120 | 0x00524710 | 0x50f570 | PASS |
| 121 | 0x00524730 | 0x50f5e0 | PASS |
| 129 | 0x00524930 | 0x50f840 | PASS |
| 135 | 0x00524c30 | 0x50f8b0 | PASS |
| 136 | 0x00524c50 | 0x50f930 | PASS |
| 137 | 0x00524c70 | 0x50f9d0 | PASS |
| 138 | 0x00524c90 | 0x50fa70 | PASS |
| 141 | 0x00524d70 | 0x50fb60 | PASS |
| 152 | 0x00525160 | 0x50fe20 | PASS |
| 153 | 0x00525180 | 0x514880 | PASS |
| 154 | 0x005251a0 | 0x514900 | PASS |
| 155 | 0x005251c0 | 0x514980 | PASS |
| 156 | 0x005251e0 | 0x5149e0 | PASS |
| 157 | 0x00525200 | 0x511990 | PASS |
| 158 | 0x00525220 | 0x514a40 | PASS |
| 160 | 0x005252a0 | 0x50fea0 | PASS |
| 161 | 0x005252c0 | 0x50ff10 | PASS |
| 173 | 0x00525720 | 0x510490 | PASS |
| 181 | 0x005259e0 | 0x5106b0 | PASS |
| 184 | 0x00525ac0 | 0x510770 | PASS |
| 185 | 0x00525ae0 | 0x5107c0 | PASS |
| 193 | 0x00526000 | 0x514260 | PASS |
| 196 | 0x005260e0 | 0x510a50 | PASS |
| 197 | 0x00526100 | 0x510ab0 | PASS |
| 198 | 0x00526120 | 0x510b20 | PASS |
| 207 | 0x00526720 | 0x510bf0 | PASS |
| 208 | 0x00526740 | 0x513230 | PASS |
| 320 | 0x00529f50 | 0x5122d0 | PASS |
| 321 | 0x00529f70 | 0x514fc0 | PASS |
| 333 | 0x0052a430 | 0x512350 | PASS |
| 334 | 0x0052a450 | 0x512360 | PASS |
| 335 | 0x0052a470 | 0x5123c0 | PASS |
| 336 | 0x0052a490 | 0x5124a0 | PASS |
| 339 | 0x0052a5f0 | 0x512500 | PASS |
| 342 | 0x0052a760 | 0x514c10 | PASS |
| 344 | 0x0052a810 | 0x514ca0 | PASS |
| 347 | 0x0052aa20 | 0x512570 | PASS |
| 350 | 0x0052aba0 | 0x512600 | PASS |
| 353 | 0x0052adf0 | 0x512aa0 | PASS |
| 354 | 0x0052ae10 | 0x512b00 | PASS |
| 355 | 0x0052ae30 | 0x512b40 | PASS |
| 356 | 0x0052ae50 | 0x512670 | PASS |
| 357 | 0x0052ae70 | 0x512690 | PASS |
| 362 | 0x0052b090 | 0x5126f0 | PASS |
| 376 | 0x0052b760 | 0x5127f0 | PASS |
| 377 | 0x0052b780 | 0x512890 | PASS |
| 378 | 0x0052b7a0 | 0x512950 | PASS |
| 412 | 0x0052c630 | 0x512d10 | PASS |
| 455 | 0x0052dad0 | 0x515720 | PASS |
| 456 | 0x0052daf0 | 0x515770 | PASS |
| 467 | 0x0052e150 | 0x513280 | PASS |
| 474 | 0x0052e420 | 0x513310 | PASS |
| 475 | 0x0052e440 | 0x513390 | PASS |
| 476 | 0x0052e460 | 0x5133f0 | PASS |
| 489 | 0x0052e8d0 | 0x5135e0 | PASS |
| 490 | 0x0052e8f0 | 0x513650 | PASS |
| 492 | 0x0052e990 | 0x513740 | PASS |
| 493 | 0x0052e9b0 | 0x5137c0 | PASS |
| 496 | 0x0052ea50 | 0x5157c0 | PASS |
| 497 | 0x0052ea70 | 0x5136b0 | PASS |
| 503 | 0x0052ee90 | 0x513870 | PASS |
| 511 | 0x0052f100 | 0x513ae0 | PASS |
| 520 | 0x0052f6c0 | 0x513c30 | PASS |
| 521 | 0x0052f6e0 | 0x513ce0 | PASS |
| 527 | 0x0052f970 | 0x513d60 | PASS |
| 530 | 0x0052fa40 | 0x513df0 | PASS |
| 531 | 0x0052fa60 | 0x514320 | PASS |
| 554 | 0x00530360 | 0x5143b0 | PASS |
| 555 | 0x00530380 | 0x514400 | PASS |

## Scratch
- `~/workspace/openfallout3/step2-scratch-ra-opadapt/verify_binary.py`, `my_binary_verify.json`, `table.md`.
- PC side effect: `target-ra-opadapt/` build dir left untracked in A:\Project\openfo3-s2-w117 (auditor's private target dir; no source files touched, nothing committed).
