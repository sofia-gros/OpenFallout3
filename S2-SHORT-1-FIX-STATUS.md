# S2-SHORT-1-FIX — Status (DONE)

Lane: fix RA-SHORT-1 findings in w114. Date: 2026-12-06.
Worktree: A:\Project\openfo3-s2-w114, branch port/s2-w114. Base verified before work: HEAD == 089f6b8, clean (only untracked target-w114*/ build dirs).

## Commit
- **ae13a8e** "SHORT-1 fix: model ret-N ignored stack args (12 rows), strengthen vacuous/width-weak tests" — on top of 089f6b8, local only, never pushed.
- Diff: 1 file changed, 140 insertions(+), 63 deletions(-) — only `crates/fo3_gamebryo_core/src/short_rows_1.rs`. fo3_physics file untouched (none of the 12 ret-N rows and none of the listed weak tests live in it — verified by VA grep over both files).
- Diff summary proving scope: changed `pub fn` lines are exactly the 12 ret-N rows (signature + doc only; bodies byte-identical); new lines outside tests are exactly the 24 per-row consts (2 per ret-N row); changed test lines are exactly the 15 vacuous zero-store tests (#12,13,28,58,59,93,132,137,146,163,165,184,185,190,218), the 12 width-weak load tests (#7,21,66,67,77,111,117,125,149,242,247,248), the 12 ret-N rows' call sites, plus 1 new combined const test. The other 230 rows' function bodies and tests are untouched.

## Fix 1 — ret-N model (12 rows)
Each row now carries, in `short_rows_1.rs` (fo3_gamebryo_core):
- `pub const SHORT_<VA>_IGNORED_STACK_ARGS: usize` and `pub const SHORT_<VA>_IGNORED_STACK_ARG_BYTES: u32`
- an added function parameter `_ignored_stack_args: [u32; COUNT]` (values never read; arity enforced at compile time by every call site), and a doc line recording the canon `ret N`.
Values pinned against the RA table: #2 00404d90 (5, 0x14), #146 005abc80 (1, 0x4), #182 0068b850 (2, 0x8), #186 006a0250 (2, 0x8), #194 006b75f0 (3, 0xc), #198 006be840 (1, 0x4), #225 00721a40 (4, 0x10), #226 00727080 (6, 0x18), #227 007270e0 (2, 0x8), #230 00727170 (1, 0x4), #231 00727190 (13, 0x34), #232 007271b0 (3, 0xc). A new test `short_rows_1_ignored_stack_args_match_ret_n` asserts all 12 (count, bytes) pairs as independent literals; the 12 per-row tests pass sentinel arrays `[0xa5c31234; N]`, proving the values are ignored.

## Fix 2 — vacuous zero-store tests rewritten (15)
Dword stores: target pre-filled 0xa5c31234, neighbouring dword at target+4 pre-filled 0x0badf00d; test asserts target == 0 AND neighbour unchanged (fails for no-op and for wrong-offset/wrong-width stores). Byte stores: target dword pre-filled 0xa5c31234; test asserts the full dword reads 0xa5c31200 (only the target byte cleared — fails for no-op, wrong offset, and over-wide stores). #59: both targets pre-filled (0xa5c31234 at +0x178, 0x0badf00d at +0x54). #218: sentinel written through the pointer target (0x30000000+0x72). #146's rewritten test also passes its ignored stack arg.

## Fix 3 — width-weak load tests strengthened (12)
Word loads (#7, #21): dword sentinel 0xa5c31234 written at the field, expected result is the low word 0x1234 (a dword load would return 0xa5c31234). Byte loads (#66, #67, #77, #111, #125, #149): dword sentinel 0xa5c31234, expected low byte 0x34. Masked/shifted (#117 &0x3f, #247 &1, #248 >>7): dword sentinels 0xa5c312ff / 0xa5c312ff / 0xa5c31280 put non-zero bytes in every neighbouring byte. #242: non-zero neighbour bytes 0xa5/0xc3 at p+1/p+2, expected result still 0x3000007d (a wider load would pull them in).
Note: for #117 (&0x3f) and #247 (&1) the mask mathematically discards all bits above the low byte, so no value-based test can distinguish load width for those two in isolation; the non-zero neighbours are in place as instructed, and width there is additionally pinned by the RA binary comparison of the impl body.

## Measured tests (PC, CARGO_TARGET_DIR=target-w114, CARGO_BUILD_JOBS=2, RAM 57.5% before run)
- fo3_gamebryo_core: **1076 passed / 0 failed** (1075 before + 1 new combined ret-N test)
- fo3_physics: **53 passed / 0 failed** (50 + 1 + 2 across suites; file untouched, count unchanged from impl lane)
- Warnings in the touched file: **0** (the 12 initial unused-variable warnings from the new parameter were removed by naming it `_ignored_stack_args`; the sole remaining fo3_gamebryo_core lib warning, "value assigned to `world` is never read", is pre-existing in another file).

## Mutation demonstration (strengthened tests bite)
Scratch copy on the PC (A:\tmp\short1fix-mut, standalone `rustc --test` build of the file, deleted after): the bodies of short_004272d0 (#12, byte store), short_004280b0 (#13, dword store) and short_006f8d00 (#218, byte store through pointer) were replaced with no-ops. Result: exactly those 3 tests FAILED (panicked on the sentinel assertions), the other 230 tests passed; the unmutated control build passed all 3. By construction every other rewritten zero-store test has the same sentinel pre-fill, so a no-op leaves the non-zero sentinel in place and fails identically.

No ledgers or STEP2-STATUS.md edited. No key material touched; all scp calls used inline quoted options.
