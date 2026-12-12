# S2-GEN-ACC-3-IMPL STATUS
Lane: S2-GEN-ACC-3-IMPL (ACC-3, 56 rows, canon file src/f3staging/f3blk_00720000_o2.cpp)
Worktree: A:\Project\openfo3-s2-w32 branch port/s2-w32 (to create, base int6 HEAD must be 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed)
Exe MD5 re-verified VM copy: cca1519163124089e768cfe336c416a5 OK
Scratch: ~/workspace/openfallout3/step2-scratch-gen-acc-3/

## Scope
56 rows, all ledger-S018.tsv, canon f3blk_00720000_o2.cpp, slice ACC-3 per
prep slice plan + classid.tsv (56/56 IDENTIFIED: HighProcess 45, MiddleHighProcess 11).
Skeletons (own sweep): mov eax,MEM 22, mov al,MEM 15, fld MEM 14, lea eax,MEM 3,
movzx eax,MEM 1, mov eax,MEM ret-imm 1. All this-field loads on ecx.

## Per-ledger baseline (before coding)
- ledger-S018.tsv: 659 data rows; verdict census recounted by this lane: 合格 0.
  All 56 ACC-3 candidate rows: verdict 関数がない未実装 (verified per row).
  No already-合格 / 現代化層 rows in the slice — none excluded on that ground.

## Flags
- 2026-12-05: the git clone exec result for w32 was flagged by an execution-risk
  check. This is the project's own git output on its own worktree; per owner
  standing pre-authorization (2026-11-26 / 2026-12-04) noted here and CONTINUED.

## Stages
- [x] Inputs read (PREP-REPORT, CLASSID-REPORT + classid.tsv, RULES, brief template, ACC-1 + S001-GA precedents); exe MD5 verified
- [x] STEP 0 own exe sweep (scratch sweep.py -> own_sweep.json): 56/56 skeletons + displacements + retimm confirmed byte-exact vs classid.tsv params; all bases ecx; widths from capstone operand sizes
- [x] Worktree w32 created + HEAD verified (12498f1f8fa1e0e9f1fefec476bee247ea2b0fed, branch port/s2-w32, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity set). Telemetry before clone: RAM free 64.9%, A: 107 GB, C: 30.9 GB, GPU 42 C.
- [x] Crate-home decision recorded (below)

## Crate-home decision
NEW module `crates/fo3_combat/src/ai_process.rs` (+ `pub mod ai_process;` in lib.rs).
Evidence: (1) grep of the whole w32 tree for HighProcess/MiddleHighProcess/BaseProcess
= zero hits — no landed type exists, nothing to re-implement or extend.
(2) No S018 row in any ledger carries a real port_location precedent.
(3) fo3_combat is the actor-gameplay crate (combat resolution / V.A.T.S.); the
High/MiddleHigh process classes are the actor AI process levels that own this
state, and fo3_combat's lib.rs already consumes an accessor from this same
canon block (the weapon governing-skill value at object+0x15c).
(4) Flag for coordinator: ACC-2 (first half of the same block) must use the
same home; if ACC-2 chose differently, integration reconciles to one module.
- [x] Implementation + tests (generated from own_sweep.json, no hand-typed constants)
- [x] Scoped cargo check+test fo3_combat: 56 passed
- [x] Local commit recorded below immediately

## STEP 0 — per-row table (own sweep; identity from classid.tsv M1 RTTI)
Full machine table: scratch own_sweep.json. Summary: every row is
load [ecx+disp] ; ret (row 589: ret 4, SIG int(int) — one stack arg, ignored by body).
Return channels: eax dword 23 (incl. ret-imm row), al byte 15, x87 f32 14,
lea address 3, movzx byte->eax 1. Ledger SIG return types parsed per row by the
generator (int / unsigned int / unsigned char / float / pointer for the lea rows
and the dword-pointer row at disp 0x40c).
Field identity: ledger traces name fields only as unk<disp>; decomp owners are
stand-ins. Fields are therefore named by displacement (field_0xNNN) on the
RTTI-identified defining class — no invented semantic names.

## Result — COMMITTED
**40a3662fe6a1a71361ff9024470654c3e059d7b4** on port/s2-w32 (parent 12498f1f), local only, tree clean after commit.
Files: crates/fo3_combat/src/ai_process.rs (new, 821 lines) + crates/fo3_combat/src/lib.rs (+1 line). One crate touched, one commit.
Scoped verification: cargo test -p fo3_combat ai_process (CARGO_TARGET_DIR=A:\tmp\s2t-w32, CARGO_BUILD_JOBS=3) — 56 passed, 0 failed. No cargo/rustc running against w32 at commit time.
Excluded rows: NONE. All 56 implemented; own sweep matched classid on every row.
Ledger defects found: none new in the ACC-3 set (prep D2 touches ACC-2's VA 0x00727070, not this slice).

## Implemented rows (56) — ledger-S018.tsv, canon f3blk_00720000_o2.cpp
| line | VA | skeleton (own sweep) | param | identity | port |
|---|---|---|---|---|---|
| 522 | 0x0073b4d0 | fld + ret | [ecx+0x23c] | MiddleHighProcess | MiddleHighProcessState::field_0x23c |
| 524 | 0x0073b4f0 | mov + ret | [ecx+0x240] | MiddleHighProcess | MiddleHighProcessState::field_0x240 |
| 525 | 0x0073b500 | mov + ret | [ecx+0x244] | MiddleHighProcess | MiddleHighProcessState::field_0x244 |
| 527 | 0x0073b520 | mov + ret | [ecx+0x248] | MiddleHighProcess | MiddleHighProcessState::field_0x248 |
| 529 | 0x0073b540 | mov + ret | [ecx+0x24c] | MiddleHighProcess | MiddleHighProcessState::field_0x24c |
| 531 | 0x0073b560 | mov + ret | [ecx+0x250] | MiddleHighProcess | MiddleHighProcessState::field_0x250 |
| 534 | 0x0073b5b0 | movzx + ret | [ecx+0x144] | MiddleHighProcess | MiddleHighProcessState::field_0x144 |
| 535 | 0x0073b5c0 | mov + ret | [ecx+0x218] | MiddleHighProcess | MiddleHighProcessState::field_0x218 |
| 536 | 0x0073b5d0 | mov + ret | [ecx+0x21c] | MiddleHighProcess | MiddleHighProcessState::field_0x21c |
| 538 | 0x0073b5f0 | mov + ret | [ecx+0x394] | HighProcess | HighProcessState::field_0x394 |
| 541 | 0x0073b620 | mov + ret | [ecx+0x2ec] | HighProcess | HighProcessState::field_0x2ec |
| 544 | 0x0073b670 | lea + ret | [ecx+0x2f8] | HighProcess | HighProcessState::field_0x2f8 |
| 546 | 0x0073b690 | mov + ret | [ecx+0x449] | HighProcess | HighProcessState::field_0x449 |
| 548 | 0x0073b6b0 | mov + ret | [ecx+0x364] | HighProcess | HighProcessState::field_0x364 |
| 550 | 0x0073b6d0 | mov + ret | [ecx+0x304] | HighProcess | HighProcessState::field_0x304 |
| 554 | 0x0073b750 | mov + ret | [ecx+0x324] | HighProcess | HighProcessState::field_0x324 |
| 556 | 0x0073b770 | fld + ret | [ecx+0x308] | HighProcess | HighProcessState::field_0x308 |
| 558 | 0x0073b790 | fld + ret | [ecx+0x328] | HighProcess | HighProcessState::field_0x328 |
| 560 | 0x0073b7b0 | mov + ret | [ecx+0x341] | HighProcess | HighProcessState::field_0x341 |
| 562 | 0x0073b7d0 | fld + ret | [ecx+0x32c] | HighProcess | HighProcessState::field_0x32c |
| 564 | 0x0073b7f0 | mov + ret | [ecx+0x36c] | HighProcess | HighProcessState::field_0x36c |
| 566 | 0x0073b810 | fld + ret | [ecx+0x344] | HighProcess | HighProcessState::field_0x344 |
| 569 | 0x0073b850 | fld + ret | [ecx+0x334] | HighProcess | HighProcessState::field_0x334 |
| 571 | 0x0073b870 | fld + ret | [ecx+0x370] | HighProcess | HighProcessState::field_0x370 |
| 573 | 0x0073b890 | mov + ret | [ecx+0x398] | HighProcess | HighProcessState::field_0x398 |
| 576 | 0x0073b8c0 | mov + ret | [ecx+0x3b1] | HighProcess | HighProcessState::field_0x3b1 |
| 577 | 0x0073b8d0 | mov + ret | [ecx+0x3c8] | HighProcess | HighProcessState::field_0x3c8 |
| 579 | 0x0073b8f0 | mov + ret | [ecx+0x3c4] | HighProcess | HighProcessState::field_0x3c4 |
| 582 | 0x0073b920 | mov + ret | [ecx+0x3c9] | HighProcess | HighProcessState::field_0x3c9 |
| 583 | 0x0073b930 | mov + ret | [ecx+0x340] | HighProcess | HighProcessState::field_0x340 |
| 585 | 0x0073b950 | mov + ret | [ecx+0x3cc] | HighProcess | HighProcessState::field_0x3cc |
| 586 | 0x0073b960 | fld + ret | [ecx+0x2c0] | HighProcess | HighProcessState::field_0x2c0 |
| 589 | 0x0073b990 | mov + ret 4 | [ecx+0x3d4] | HighProcess | HighProcessState::field_0x3d4 |
| 590 | 0x0073b9a0 | lea + ret | [ecx+0x384] | HighProcess | HighProcessState::field_0x384 |
| 591 | 0x0073b9b0 | lea + ret | [ecx+0x38c] | HighProcess | HighProcessState::field_0x38c |
| 592 | 0x0073b9c0 | fld + ret | [ecx+0x2f0] | HighProcess | HighProcessState::field_0x2f0 |
| 593 | 0x0073b9d0 | mov + ret | [ecx+0x348] | HighProcess | HighProcessState::field_0x348 |
| 595 | 0x0073b9f0 | mov + ret | [ecx+0x3d8] | HighProcess | HighProcessState::field_0x3d8 |
| 599 | 0x0073ba30 | fld + ret | [ecx+0x3bc] | HighProcess | HighProcessState::field_0x3bc |
| 601 | 0x0073ba50 | fld + ret | [ecx+0x3c0] | HighProcess | HighProcessState::field_0x3c0 |
| 603 | 0x0073ba70 | mov + ret | [ecx+0x35c] | HighProcess | HighProcessState::field_0x35c |
| 606 | 0x0073baa0 | fld + ret | [ecx+0x3b4] | HighProcess | HighProcessState::field_0x3b4 |
| 607 | 0x0073bab0 | fld + ret | [ecx+0x3b8] | HighProcess | HighProcessState::field_0x3b8 |
| 608 | 0x0073bac0 | mov + ret | [ecx+0x3dc] | HighProcess | HighProcessState::field_0x3dc |
| 610 | 0x0073bae0 | mov + ret | [ecx+0x435] | HighProcess | HighProcessState::field_0x435 |
| 611 | 0x0073baf0 | mov + ret | [ecx+0x444] | HighProcess | HighProcessState::field_0x444 |
| 613 | 0x0073bb10 | mov + ret | [ecx+0x414] | HighProcess | HighProcessState::field_0x414 |
| 617 | 0x0073bb50 | mov + ret | [ecx+0x434] | HighProcess | HighProcessState::field_0x434 |
| 618 | 0x0073bb60 | fld + ret | [ecx+0x408] | HighProcess | HighProcessState::field_0x408 |
| 623 | 0x0073bbe0 | mov + ret | [ecx+0x410] | HighProcess | HighProcessState::field_0x410 |
| 624 | 0x0073bbf0 | mov + ret | [ecx+0x40c] | HighProcess | HighProcessState::field_0x40c |
| 626 | 0x0073bc10 | mov + ret | [ecx+0x368] | HighProcess | HighProcessState::field_0x368 |
| 631 | 0x0073bc90 | mov + ret | [ecx+0x138] | MiddleHighProcess | MiddleHighProcessState::field_0x138 |
| 633 | 0x0073bd50 | mov + ret | [ecx+0x220] | MiddleHighProcess | MiddleHighProcessState::field_0x220 |
| 634 | 0x0073bd60 | mov + ret | [ecx+0x34c] | HighProcess | HighProcessState::field_0x34c |
| 635 | 0x0073bd70 | mov + ret | [ecx+0x354] | HighProcess | HighProcessState::field_0x354 |
