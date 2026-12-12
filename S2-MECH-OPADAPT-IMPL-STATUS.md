# S2-MECH-OPADAPT-IMPL — STATUS

Lane: implement OPADAPT family (78 script-opcode adapter thunks, ledger-S008) element-exact, with tests, PC worktree A:\Project\openfo3-s2-w117, branch port/s2-w117, base 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c.

## Stage log
- 2026-12-06 start: census read (CENSUS.md §3 OPADAPT, 78 rows, ledger-S008 only).
- Row list reconstructed exactly from rows_clustered.json: skeleton `mov eax,MEM ; mov ecx,MEM ; push eax ; push IMM ; push IMM ; push ecx ; call IMM ; add esp,IMM ; ret` = exactly 78 rows, all ledger-S008. ✓
- Exe MD5 verified on VM copy: cca1519163124089e768cfe336c416a5 ✓
- Binary verification (objdump, VM, all 78 VAs): EVERY body is exactly
  `mov eax,[esp+0x1c]; mov ecx,[esp+0xc]; push eax; push 0; push 0; push ecx; call CALLEE; add esp,0x10; ret`
  (9 instructions, single shape for all 78 — blast-radius: one shape only).
  Callee VAs recorded in step2-scratch-mech-opadapt-impl/binary_verify.json.
  Rejects so far: NONE.

## Exact 78-row list (ledger-S008, line, VA -> callee VA)
| line | VA | callee |
|---|---|---|
| 40 | 0x00521740 | 0x0050ef60 |
| 51 | 0x00522180 | 0x0050f130 |
| 52 | 0x005221a0 | 0x0050f190 |
| 54 | 0x00522220 | 0x00512ee0 |
| 56 | 0x005222a0 | 0x00512f90 |
| 57 | 0x005222c0 | 0x00513000 |
| 81 | 0x00523270 | 0x0050f2a0 |
| 107 | 0x00523f10 | 0x0050f4d0 |
| 119 | 0x005246f0 | 0x0050f530 |
| 120 | 0x00524710 | 0x0050f570 |
| 121 | 0x00524730 | 0x0050f5e0 |
| 129 | 0x00524930 | 0x0050f840 |
| 135 | 0x00524c30 | 0x0050f8b0 |
| 136 | 0x00524c50 | 0x0050f930 |
| 137 | 0x00524c70 | 0x0050f9d0 |
| 138 | 0x00524c90 | 0x0050fa70 |
| 141 | 0x00524d70 | 0x0050fb60 |
| 152 | 0x00525160 | 0x0050fe20 |
| 153 | 0x00525180 | 0x00514880 |
| 154 | 0x005251a0 | 0x00514900 |
| 155 | 0x005251c0 | 0x00514980 |
| 156 | 0x005251e0 | 0x005149e0 |
| 157 | 0x00525200 | 0x00511990 |
| 158 | 0x00525220 | 0x00514a40 |
| 160 | 0x005252a0 | 0x0050fea0 |
| 161 | 0x005252c0 | 0x0050ff10 |
| 173 | 0x00525720 | 0x00510490 |
| 181 | 0x005259e0 | 0x005106b0 |
| 184 | 0x00525ac0 | 0x00510770 |
| 185 | 0x00525ae0 | 0x005107c0 |
| 193 | 0x00526000 | 0x00514260 |
| 196 | 0x005260e0 | 0x00510a50 |
| 197 | 0x00526100 | 0x00510ab0 |
| 198 | 0x00526120 | 0x00510b20 |
| 207 | 0x00526720 | 0x00510bf0 |
| 208 | 0x00526740 | 0x00513230 |
| 320 | 0x00529f50 | 0x005122d0 |
| 321 | 0x00529f70 | 0x00514fc0 |
| 333 | 0x0052a430 | 0x00512350 |
| 334 | 0x0052a450 | 0x00512360 |
| 335 | 0x0052a470 | 0x005123c0 |
| 336 | 0x0052a490 | 0x005124a0 |
| 339 | 0x0052a5f0 | 0x00512500 |
| 342 | 0x0052a760 | 0x00514c10 |
| 344 | 0x0052a810 | 0x00514ca0 |
| 347 | 0x0052aa20 | 0x00512570 |
| 350 | 0x0052aba0 | 0x00512600 |
| 353 | 0x0052adf0 | 0x00512aa0 |
| 354 | 0x0052ae10 | 0x00512b00 |
| 355 | 0x0052ae30 | 0x00512b40 |
| 356 | 0x0052ae50 | 0x00512670 |
| 357 | 0x0052ae70 | 0x00512690 |
| 362 | 0x0052b090 | 0x005126f0 |
| 376 | 0x0052b760 | 0x005127f0 |
| 377 | 0x0052b780 | 0x00512890 |
| 378 | 0x0052b7a0 | 0x00512950 |
| 412 | 0x0052c630 | 0x00512d10 |
| 455 | 0x0052dad0 | 0x00515720 |
| 456 | 0x0052daf0 | 0x00515770 |
| 467 | 0x0052e150 | 0x00513280 |
| 474 | 0x0052e420 | 0x00513310 |
| 475 | 0x0052e440 | 0x00513390 |
| 476 | 0x0052e460 | 0x005133f0 |
| 489 | 0x0052e8d0 | 0x005135e0 |
| 490 | 0x0052e8f0 | 0x00513650 |
| 492 | 0x0052e990 | 0x00513740 |
| 493 | 0x0052e9b0 | 0x005137c0 |
| 496 | 0x0052ea50 | 0x005157c0 |
| 497 | 0x0052ea70 | 0x005136b0 |
| 503 | 0x0052ee90 | 0x00513870 |
| 511 | 0x0052f100 | 0x00513ae0 |
| 520 | 0x0052f6c0 | 0x00513c30 |
| 521 | 0x0052f6e0 | 0x00513ce0 |
| 527 | 0x0052f970 | 0x00513d60 |
| 530 | 0x0052fa40 | 0x00513df0 |
| 531 | 0x0052fa60 | 0x00514320 |
| 554 | 0x00530360 | 0x005143b0 |
| 555 | 0x00530380 | 0x00514400 |

## Execution-risk note
- 2026-12-06: a tool result carrying this project's own git clone output was flagged as an execution risk. Per owner standing pre-authorization (2026-11-26 + 2026-12-04, AGENTS.md execution-risk rule), noted here and CONTINUED — not parked.

## Worktree
- PC A:\Project\openfo3-s2-w117 created as LOCAL clone from A:\Project\openfo3-int6, branch port/s2-w117 at 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (int6 HEAD verified == base before cloning). git user.name/email set. Origin re-pointed to https://github.com/sofia-gros/openfallout3.git. Never pushed.

## Implementation
- Placement: new module `crates/fo3_script/src/opcode_adapters.rs` (registered in `src/lib.rs`).
  Shared core `forward_opcode_call(callee_address, args, hook)` models the exact trace:
  callee arguments = (args[2] = value from [esp+0x0c], 0, 0, args[6] = value from [esp+0x1c]),
  callee return value passed through unchanged. Callees are hooks
  (`OpcodeCalleeHook`, receives callee address + the 4 marshalled args) since callee bodies
  are not themselves ported in this slice.
- One named entry per row: `script_opcode_adapter_<VA>` + descriptor constant
  `SCRIPT_OPCODE_ADAPTER_<VA>` holding the binary-measured callee VA (table above).
- Blast radius: all 78 bodies verified from the binary are ONE shape (9 instructions,
  identical except callee VA) — evidence: per-row callee table above +
  step2-scratch-mech-opadapt-impl/binary_verify.json. No other callee shape exists in the family.
- No decompiler identifiers (FUN_/DAT_/Cls_/param_) in code or comments (grep-verified).
- Rejects: NONE — all 78 bodies matched the measured skeleton exactly.

## Tests (PC, cargo test -p fo3_script, CARGO_TARGET_DIR=target-w117 under worktree)
- Baseline (before change, base commit): 42 passed / 0 failed. ✓ (matches INT-39 baseline)
- After: **120 passed / 0 failed** = 42 + 78 new, exactly as expected.
- Test-pin: each of the 78 tests drives its adapter with distinct per-slot sentinels and
  asserts the hook observed exactly (expected callee VA, sentinel reference, 0, 0, sentinel
  result) once, and the return value passes through — a wrong callee VA or swapped slot fails.

## Commit (recorded immediately after committing)
- Branch port/s2-w117, commit **d4c9e935d5b62fcec53026aaf4a3fbc7cefdd1c3**
  "fo3_script: add 78 script-opcode adapter thunks (OPADAPT, ledger-S008)"
  2 files changed, 1099 insertions (opcode_adapters.rs new, lib.rs +1 line). Not pushed.
- Full row list: the 78-row table above (ledger-S008 lines 40..555, VAs 0x00521740..0x00530380).
- No ledger rows flipped. STEP2-STATUS.md untouched. target-w117/ left untracked on PC (not committed).
