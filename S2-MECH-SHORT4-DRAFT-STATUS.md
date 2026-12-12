# S2-MECH-SHORT4-DRAFT — STATUS

Lane: SHORT-4 wave DRAFT (VM-only). 147 rows: BITGET 61 / NULLGET 23 / CMPGET 19 / RANGESET 17 / FLOAD 14 / FLAGSET 13.
Workdir: ~/workspace/openfallout3/step2-scratch-mech-short4-draft/work — local clone of vm-drafts/BASE (da77641), branch `short4-draft`, git identity sofia-gros <sofiagros4@gmail.com>, local commits only, NO pushes. PC untouched (owner gaming; PC builds/tests banned).
Exe: VM copy p12-3-scratch/Fallout3.exe md5 cca1519163124089e768cfe336c416a5 ✓ (asserted in disasm script).
Model: address-keyed byte memory (Short4RowMemory), per SHORT-1 / RA-SHORT-1 precedent. ret-N rows carry IGNORED_STACK_ARGS / IGNORED_STACK_ARG_BYTES consts (SHORT-1-FIX shape). Tests use sentinel pre-fill (no vacuous zero tests) and independent literal expectations computed from my own disassembly (disasm147.json / bodies.txt in scratch).

## Stage checklist
- [x] SPEC.md + family_rows.json read; SHORT-1 impl/RA/FIX statuses read
- [x] VM-local clone + branch + identity
- [x] Own capstone disassembly of all 147 full bodies + branch-target blocks (scratch disasm147.json, bodies.txt)
- [x] Per-row disposition decided (below)
- [x] Generator + Rust module written (scratch gen.py, strict shape assertions over disasm147.json)
- [x] Scoped VM test (flock, CARGO_BUILD_JOBS=2, private target dir in scratch)
- [x] Local commit recorded below; warnings in touched files = 0

## Result (FINISHER-READY)
- Commit: **217d863** on branch `short4-draft` (local only, never pushed), on top of BASE da77641. Tree clean after commit.
- Files: `crates/fo3_gamebryo_core/src/short_rows_4.rs` (new, 141 functions + Short4RowMemory model + 46 ret-N const pairs) and one `pub mod short_rows_4;` line in `crates/fo3_gamebryo_core/src/lib.rs`.
- Per-family outcome: BITGET 59/61 implemented (2 held), NULLGET 20/23 (3 held), CMPGET 18/19 (1 held), RANGESET 17/17, FLOAD 14/14, FLAGSET 13/13 → **141 implemented / 6 held** (held list with reasons above).
- Tests actually run (VM, scoped): `cargo test -p fo3_gamebryo_core --lib short4` → **142 passed / 0 failed** (141 per-row tests + 1 combined ret-N const test). Full crate lib suite: **1155 passed / 0 failed** (1013 pre-existing + 142 new, exact).
- Warnings in touched files: **0** (verified by grepping the build log for short_rows_4 warning blocks; pre-existing warnings in other files untouched).
- Mutation spot-check: shifting short4_0074a010 by 8 instead of 9 and widening short4_00641f80's bound 7→8 made exactly those 2 tests FAIL (140 others passed); file restored and re-verified green before commit.
- One test-literal error was caught by the run itself (00984190 first pattern: bit 9 of 0xa5c31234 is 1, not 0) — fixed to an independent literal pattern pair (0xa5c31034 → 0, 0xa5c31234 → 1, 0x00000200 → 1).
- Naming hygiene: grep for decompiler identifiers (FUN_/DAT_/Cls_/param_) over the new file = 0 hits; function names are short4_<VA> only.
- No ledger flips, no STEP2-STATUS.md edits (draft lane). PC untouched throughout.

## Remaining checklist for finisher/RA
- [ ] Independent element re-audit (RA) of the 141 rows against the binary + ledger traces.
- [ ] PC-window build/test reproduction when the PC is free (VM counts above are the draft record).
- [ ] Ledger arbitration items: 00625ae0 (trace names a helper the binary lacks) and 0076ff90 (trace names GetBaseNode(); binary else path is fs-TLS) — trace↔binary disagreements for the repair queue.
- [ ] Held rows 006f58d0 / 006f7ba0 / 004c8f00 / 004c8f20 need their callees modelled before they can be claimed.

## Dispositions (from my own disassembly; binary governs)
- IMPLEMENT 141 rows.
- HOLD 6 rows:
  - BITGET 006f58d0 — body calls through a vtable slot (`call edx` after loading [eax+0x20]); the call is a trace element and the callee is unmodelled (ledger trace itself says CALL Flags()).
  - BITGET 006f7ba0 — outer-null path tail-jumps (`add ecx,0x40; jmp 0x40aec0`) to an unmodelled function; ledger trace likewise claims RET extra.FUN_0040aec0().
  - NULLGET 004c8f00 — null path loads a second pointer and tail-jumps to 0x4d3430 (unmodelled callee).
  - NULLGET 004c8f20 — null path tail-jumps to 0x4d3450 (unmodelled callee).
  - NULLGET 00625ae0 — ledger trace claims RET Current_625ae0(pThis) (a helper call the binary body does not contain); binary null path instead clears a global dword at 0x116d104 and returns its value — trace↔binary disagreement, needs ledger arbitration.
  - CMPGET 0076ff90 — ledger trace claims RET GetBaseNode() (a call); binary else path is an fs-segment TLS access sequence ([0x1179af4] + fs:[0x2c]), not representable in the flat address memory model.
- Notable implemented shapes beyond the plain skeleton:
  - BITGET 00984190 — two pointer arguments, indexed load (index*4 + 0x110), ret 0xc with 1 ignored stack argument (modelled as an explicit ignored parameter + consts).
  - BITGET 004e69d0 / 0054a8f0 / 0054a910 / 0054a950 — type-byte guard, else 0 (xor al,al block verified).
  - BITGET 00bc8770 / 00bc8790 — global == 1 guard; else block is `test eax,eax; setne al` → returns (global != 0), matching the ledger trace.
  - BITGET 006f5f50 — default 1; type byte in {0x15, 0x27, 0x30} selects bit 0x1d of the referenced dword; ret 4 (argument used, 0 ignored).
  - BITGET 006f4a40 — two-level pointer chase, no null guard in the binary.
  - NULLGET 007650b0 — null returns -1 (or eax,0xffffffff block verified); all other simple NULLGET rows return 0.
  - NULLGET 0082f100 / 0082f130 — full three-stage fallback pointer chains (verified stage blocks at +0x38/+0x64-or-0x68 and +0x3c/+0x54-or-0x58, final else xor eax,eax); ledger traces describe exactly these chains.
  - CMPGET 0076fed0 — else branch returns the second field at +0x1a0 (verified block; ledger trace agrees). All other CMPGET rows return 0 on mismatch.

## Test counts / warnings
- See Result section above: scoped 142/0, full crate lib 1155/0, warnings in touched files 0.
