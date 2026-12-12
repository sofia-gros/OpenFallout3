# S2-MECH-SHORT4-FIX — STATUS (FINISHER-READY)

Lane: SHORT4-FIX (VM-only). Base: commit 217d863, branch `short4-draft`, clone ~/workspace/openfallout3/step2-scratch-mech-short4-draft/work (verified HEAD=217d863, clean tree at start). PC untouched throughout (owner gaming; PC builds/tests banned). Local commit only, NO pushes.

## Result
- **Fix commit: `6cb8834`** on branch `short4-draft`, on top of 217d863. Tree clean after commit and after mutation restore. Diff scope: exactly ONE file, `crates/fo3_gamebryo_core/src/short_rows_4.rs`, 85 insertions / 85 deletions (85 lines: 1 header + 15 NULLGET × (doc+fn+test) + 13 FLAGSET × (doc+fn+test)). lib.rs untouched; the 113 RA-PASS rows, the 46 ret-N const pairs and the 6 holds are unchanged in substance (full-suite count identical to draft baseline, see below).
- Independent verification: my own capstone disassembly of all 28 bodies + branch-target blocks (scratch `step2-scratch-mech-short4-fix/mydis.py` → `mydis.txt`; exe `p12-3-scratch/Fallout3.exe` md5 cca1519163124089e768cfe336c416a5 asserted in-script). Expected values were derived from the binary first; the RA table was used only as a cross-check and agreed on all 28 rows.

## Defect 1 — NULLGET off2 corrections (15 rows; second `mov eax,[eax+off2]`, null branch unchanged)
| VA | first load | off2 (was 0) | null ret |
|---|---|---|---|
| 00756610 | [ecx+0x118] | 0x18 | 0 |
| 007650b0 | [ecx+0x60] | 0x28 | 0xffffffff (`or eax,-1`) |
| 007706a0 | [ecx+0x918] | 0x10 | 0 |
| 00b35590 | [ecx+0x84] | 0x8 | 0 |
| 00b35650 | [ecx+0x88] | 0x8 | 0 |
| 00b35c70 | [ecx+0x104] | 0x8 | 0 |
| 00423840 | [ecx] | 0x3c | 0 |
| 00432f50 | global 0x010762b4 | 0x194 | 0 |
| 005685e0 | argument [esp+4] | 0x310 | 0 |
| 00619b50 | global 0x010760a4 | 0x6c | 0 |
| 0063d270 | global 0x01076138 | 0x80 | 0 |
| 006e24c0 | global 0x0107a0d4 | 0x10 | 0 |
| 006f55f0 | [ecx+0x60] | 0xc | 0 |
| 00728c30 | [ecx+0x38] | 0x8 | 0 |
| 00731a50 | [ecx+0x118] | 0x2c | 0 |
Tests regenerated: expected value 0xa5c31234 placed at PTR+off2 with DECOY 0xdeadbeef at PTR+0 — a model reading +0 fails. Null-path halves kept (poison at address 0).

## Defect 2 — FLAGSET clear branch added (13 rows; `and [ecx+off], and-mask` from the je target block)
| VA | width+off | or-mask | and-mask |
|---|---|---|---|
| 00422820 | u8+0xc | 0x1 | 0xfe |
| 00422850 | u8+0xc | 0x2 | 0xfd |
| 004229d0 | u16+0x18 | 0x1 | 0xfffe |
| 004229f0 | u16+0x18 | 0x200 | 0xfdff |
| 00432c90 | u32+0x30 | 0x1 | 0xfffffffe |
| 004b7c40 | u8+0x84 | 0x8 | 0xf7 |
| 004d3320 | u8+0x24 | 0x1 | 0xfe |
| 004d3b40 | u8+0x24 | 0x10 | 0xef |
| 00501140 | u8+0x4c | 0x8 | 0xf7 |
| 005a3b30 | u32+0x1c | 0x100000 | 0xffefffff |
| 005a4a00 | u32+0x1c | 0x4000 | 0xffffbfff |
| 006a8f80 | u32+0x294 | 0x100000 | 0xffefffff |
| 006fa6a0 | u32+0x294 | 0x40000 | 0xfffbffff |
Each function now: read field, `if enabled { field | or } else { field & and }` at the row's width. Header doc fixed: "one-way flag latches" → "flag set/clear switches (a true argument sets the bit, a false argument clears it)"; per-row docs rewritten to match. False-case tests regenerated with the masked bit SET in the sentinel pre-fill (pre-fill → post-clear): 00422820 0x…35→0x…34, 00422850 0x…36→0x…34, 004229d0 0x…35→0x…34, 004229f0 0xa5c31234→0xa5c31034, 00432c90 0x…35→0x…34, 004b7c40 0x…3c→0x…34, 004d3320 0x…35→0x…34, 004d3b40 0xa5c31234→0xa5c31224, 00501140 0x…3c→0x…34, 005a3b30 0xa5d31234→0xa5c31234, 005a4a00 0xa5c35234→0xa5c31234, 006a8f80 0xa5d31234→0xa5c31234, 006fa6a0 0xa5c71234→0xa5c31234. (The old sentinel 0xa5c31234 had the masked bit CLEAR for 9 of the 13 rows — those false cases were vacuous; all 13 are now discriminating.) Set cases kept, except 004229f0/004d3b40 whose old set-case pre-fill already had the bit set (OR unobservable): pre-fills changed to bit-clear (0xa5c31034→0xa5c31234 and 0xa5c31224→0xa5c31234).

## Tests actually run (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in step2-scratch-mech-short4-fix/target)
- Scoped `cargo test -p fo3_gamebryo_core --lib short4`: **142 passed / 0 failed**.
- Full crate lib `cargo test -p fo3_gamebryo_core --lib`: **1155 passed / 0 failed** — identical to the draft baseline (1013 pre-existing + 142), so no PASS row regressed. Re-run after mutation restore: again **1155 / 0**, tree clean at 6cb8834.
- Warnings in touched file short_rows_4.rs: **0** (17 warnings in the full build log, all pre-existing in other files: stdcall_noops.rs, reserved_noops.rs, bs_simple_array_dtors.rs, geometry.rs, fo3_esm dial.rs/image_space.rs).

## Mutation evidence (discrimination proof, both restored after)
- (i) NULLGET 00756610 off2 set back to 0 → `t_short4_00756610` **FAILED** (assertion at the non-null check: model returned the PTR+0 decoy 0xdeadbeef instead of 0xa5c31234 at +0x18). Restored via git checkout.
- (ii) FLAGSET 004d3b40 else clear write removed → `t_short4_004d3b40` **FAILED** (left 2781024820 = 0xa5c31234 bit still set, right 2781024804 = 0xa5c31224 expected cleared). Restored via git checkout; final full run green.

## Notes
- Root cause addressed as instructed: regenerated tests take their expectations from my own binary reading (decoy/bit-set pre-fills make both defects observable), not from the code's parameters.
- File remains 973 lines (pre-existing over-limit size noted by RA as non-blocking); not split — out of this lane's fix scope.
- Scratch (disasm, fix script, logs, target dir) under ~/workspace/openfallout3/step2-scratch-mech-short4-fix/. Nothing pushed; PC untouched.
