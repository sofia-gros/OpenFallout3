# S2-RA-SHORT4-2 — STATUS (independent delta re-audit of SHORT4 fix 6cb8834)

## OVERALL VERDICT: PASS — SHORT4 reaches audit 141/141; all 6 holds remain justified (unchanged, not in the fix diff).

Lane: RA-SHORT4-2 (VM-only, adversarial; not the fix author). Audited commit `6cb8834` on branch `short4-draft` vs base `217d863`. Binary: p12-3-scratch/Fallout3.exe, my own md5 check cca1519163124089e768cfe336c416a5 ✓. PC untouched throughout. Audited clone left clean at 6cb8834; all mutations ran only in my throwaway clone (step2-scratch-ra-short4-2/work) and were restored (clean tree, HEAD 6cb8834).

## 1. Diff scope: PASS
- `git diff --stat 217d863 6cb8834`: exactly ONE file, `crates/fo3_gamebryo_core/src/short_rows_4.rs`, +85/−85. lib.rs untouched.
- Changed `pub fn` set (removed lines vs added lines): identical set of exactly 28 functions = the 15 NULLGET + 13 FLAGSET rows. Changed tests: exactly the same 28 `t_short4_*`. Plus the 1 header line ("one-way flag latches" → "flag set/clear switches…").
- 0 lines mentioning IGNORED_STACK_ARG in the diff → all 46 ret-N const pairs unchanged in substance (the ret-N aggregate test line appears only as unchanged context). None of the 6 hold VAs (006f58d0, 006f7ba0, 004c8f00, 004c8f20, 00625ae0, 0076ff90) appears in the diff. The 113 RA-PASS rows are byte-identical outside the 28 rows' hunks (8 hunks total, all within the 28 rows + header).

## 2. Independent binary verification: PASS (28/28)
My own capstone disassembly (step2-scratch-ra-short4-2/mydis.py → mydis.txt; PE image base handled, md5 asserted in-script) of all 28 bodies + every je-target block:
- NULLGET 15/15: second-`mov` offset in the binary equals the fixed code's off2 — 00756610→0x18, 007650b0→0x28, 007706a0→0x10, 00b35590→0x8, 00b35650→0x8, 00b35c70→0x8, 00423840→0x3c, 00432f50→0x194, 005685e0→0x310, 00619b50→0x6c, 0063d270→0x80, 006e24c0→0x10, 006f55f0→0xc, 00728c30→0x8, 00731a50→0x2c. Null blocks: 14× `xor eax,eax`→0 and 007650b0 `or eax,-1`→0xffffffff, matching the code's else values.
- FLAGSET 13/13: set branch (width/offset/or-mask from body) and clear branch (width/offset/AND mask from the je-target block) both equal the fixed code — 00422820 u8+0xc 1/0xfe; 00422850 u8+0xc 2/0xfd; 004229d0 u16+0x18 1/0xfffe; 004229f0 u16+0x18 0x200/0xfdff; 00432c90 u32+0x30 1/0xfffffffe; 004b7c40 u8+0x84 8/0xf7; 004d3320 u8+0x24 1/0xfe; 004d3b40 u8+0x24 0x10/0xef; 00501140 u8+0x4c 8/0xf7; 005a3b30 u32+0x1c 0x100000/0xffefffff; 005a4a00 u32+0x1c 0x4000/0xffffbfff; 006a8f80 u32+0x294 0x100000/0xffefffff; 006fa6a0 u32+0x294 0x40000/0xfffbffff. All bodies end `ret 4`, consistent with the unchanged ret-N consts.

## 3. Test discrimination + reproduced runs: PASS
- From the diff itself: all 15 NULLGET tests place 0xa5c31234 at PTR+off2 with decoy 0xdeadbeef at PTR+0; all 13 FLAGSET false-case tests pre-fill with the masked bit SET and assert the cleared value (incl. the two set-case pre-fill repairs 004229f0/004d3b40).
- My own runs (throwaway clone, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in my scratch): scoped `cargo test -p fo3_gamebryo_core --lib short4` = **142 passed / 0 failed**; full crate lib = **1155 passed / 0 failed** — the fix lane's claimed counts reproduce exactly.
- My own mutations (different rows than the fix lane used; throwaway only, restored after):
  - NULLGET 0063d270 off2 0x80→0 → t_short4_0063d270 **FAILED** ✓
  - FLAGSET 005a4a00 else clear write removed → t_short4_005a4a00 **FAILED** ✓

## 4. Regression spot-check: PASS
Re-ran the RA-SHORT4 mutations against the fixed tree:
- M1 BITGET 0074a010 shift 9→8 → t_short4_0074a010 **FAILED** ✓
- M2 RANGESET 00641f80 bound 7→8 → t_short4_00641f80 **FAILED** ✓
PASS families still bite; full-suite count identical to draft baseline (1155) confirms no PASS row regressed.

## 5. Hygiene: PASS
- Warnings referencing short_rows_4.rs in my full build log: **0** (17 warnings total, all pre-existing in other files: stdcall_noops.rs ×9, bs_simple_array_dtors.rs ×2, geometry.rs, lib.rs, records/dial.rs, records/image_space.rs, reserved_noops.rs).
- Decompiler-identifier grep (FUN_/DAT_/Cls_/param_) over short_rows_4.rs at 6cb8834: **0**.

## Conclusion
Both systematic defects from RA-SHORT4 (NULLGET off2, FLAGSET clear branch) are correctly and completely repaired, verified against my own binary reading, with discriminating tests and no collateral change. **SHORT4: 141/141 PASS, 6 holds justified.** The two repair-round-8 ledger items from RA-SHORT4 (ledger-S014.tsv:52 / 00625ae0, ledger-G020.tsv:268 / 0076ff90) are ledger-side corrections, untouched by this code fix and still outstanding for the ledger owner — they do not block this verdict. Non-blocking observation carried over: short_rows_4.rs remains 973 lines (over the repo 400-line file guideline); a finisher may split it.
