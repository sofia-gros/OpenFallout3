# S2-RA-S003-NEXT11 re-audit status (VM lane)

- Target: PC A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD 92afc5f5c2ef40e871d00772bc13e085c434fa88 (on 5ef4ce3). Verified on PC: git log/diff — diff is exactly component_state.rs +460 and lib.rs +1, status clean.
- Code audited: VM scratch copy step2-scratch-s003-next11/component_state.rs; `git hash-object` = 970ca9571539be9292dda1ea03fb8516449520e2, matching the committed blob recorded by the implementation lane. lib.rs carries only `pub mod component_state;` (line 13 of the staged copy).
- Method: per-row element comparison against ledger-S003.tsv canon traces + my own objdump disassembly of the VM Fallout3.exe copy for every arbitration-dependent row (be60, bf10, bf90, bfa0, c0a0, c0c0, c0f0, c160, c1c0, c200, c230, c310, c320, c330, c390, c3c0, c3e0, c500, c7c0, c7d0, c7f0, c830, c980) and a direct read of the sentinel bytes at 0xdb7268.
- Binary arbitrations independently re-verified (all hold): 0045bfa0 flds/fstps float copy at +0x04 after cast 0xc0050a with pair 0xf46040/0xf4621c; 0045c3c0 fldz on null, else flds +0x30 / fsubs +0x2c; 0045c3e0 byte stored at +0xcc; 0045c390 key = dword +0x04, on match call through vtable slot +0x04 with (0, value); 0045c7d0 short at entry+0x04 then dword at entry+0x08; 0045c830 cmpb gate byte +0x68, movzwl count +0x3e, array +0x38, first non-null item's dword +0x60; 0045c160 fcompl against the 8 bytes at 0xdb7268 = double -3.4028234663852886e38 (read from .rdata myself), and the port's `(f32 as f64) != const` also matches the binary on the NaN/unordered case (returns 1/true); 0045c330 instruction-level: notify singleton 0x427160 with (object+0x08, 1) only when notify, InterlockedDecrement of object+0x04, destroy via vtable slot +0x04 exactly when the decrement returns 0, new object stored unconditionally, InterlockedIncrement when non-null — port order and conditions identical.

## Per-row verdicts (23 rows)

| row | verdict | element trace |
|---|---|---|
| 0045be60 | PASS | result 0; testb flags&2 → result 4; port identical |
| 0045bf10 | PASS | vtable 0xdbdf90 = type identity (standing ctor precedent); dword +0x04 = 0 in new() |
| 0045bf90 | PASS | fldz/fstps +0x04; port value = 0.0 |
| 0045bfa0 | PASS | cast pair verified; on success FLOAT +0x04 copied (flds/fstps), on failure nothing; port Option copy identical |
| 0045c0a0 | PASS | float +0x04 = 0.0 then vtable 0xdbdfbc (type identity); port new() identical |
| 0045c0c0 | PASS | reciprocal 1.0/scale computed once, stored, then +0x00/+0x04/+0x08 multiplied in order, returns this; port identical |
| 0045c0f0 | PASS | supplied stored at +0x1c first, then 0.0 stored when supplied < 0.0; NaN keeps supplied in both; port identical order |
| 0045c160 | PASS | float +0x00 promoted to double vs double at 0xdb7268 = -3.4028234663852886e38 (bytes read by this lane); unequal → true, incl. NaN; port identical |
| 0045c1c0 | PASS | index 0x14→1, 0x15→4, else unchanged; dword at +0xe0+index*4 read unconditionally; port direct indexing (panic = crash-equivalent) |
| 0045c200 | PASS | flags call 1: &0x400 set only then call 2; true iff second &0x800 clear; port && short-circuit identical, call count/order preserved |
| 0045c230 | PASS | one call; (value & 0xF) != 0 (binary tests low byte only, equivalent); port identical |
| 0045c310 | PASS | returns dword +0x04; argument never read (ret $4), not carried — NEXT10 seam precedent |
| 0045c320 | PASS | or al,0xff → -1; port i8 -1; argument never read, not carried |
| 0045c330 | PASS | every element binary-verified above: notify (token +0x08, 1) → atomic decrement +0x04 → destroy via vtable +0x04 iff result 0 → unconditional store → atomic increment iff non-null; port identical order/conditions via host traits |
| 0045c390 | PASS | key dword +0x04 vs match; on match virtual slot +0x04 called with (0, value) → true; mismatch → false, no call; port trait seam identical |
| 0045c3c0 | PASS | null → 0.0; else float(+0x30) − float(+0x2c); port identical |
| 0045c3e0 | PASS | argument byte stored at +0xcc; port u8 store identical byte |
| 0045c500 | PASS | stream at 0x1079ca4 reads 2-byte id (006db490, size 2 pushed); id tested as u16 (test ax); non-zero → 006db810(target, id); port GlobalIdStream seam carries exactly these elements |
| 0045c7c0 | PASS | movzwl key; unsigned div by dword +0x04, remainder returned; port (key as u32) % hash_size; div-by-zero crash ↔ Rust panic |
| 0045c7d0 | PASS | short stored at entry+0x04, then int at entry+0x08 (binary order verified); port identical |
| 0045c7f0 | PASS | count dword +0x4c (unsigned loop), array +0x44, each item's vtable slot +0x8c called with (time, false) in index order, items dereferenced unconditionally (Box model, no null case exists in the port model); port identical |
| 0045c830 | PASS | gate BYTE +0x68, count u16 +0x3e, array +0x38, first non-null item's dword +0x60, else 0; port gate bool / Vec length carry exactly the branched-on values |
| 0045c980 | PASS | both dwords (+0x108 checked first, +0x104) zero → intermediate 1, return its negation; port identical |

## Naming grep

grep of the committed component_state.rs for FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ / canon addresses (0045…): **zero matches** (grep exit 1).

## Exclusions check

- Already-合格 rows 0045be80, 0045bea0, 0045bed0, 0045bef0, 0045bf30, 0045bfd0: NOT touched — the commit diff contains only the new file and the lib.rs registration line; their ledger verdicts remain 合格.
- Named exclusions 0045c110, 0045c240, 0045c3f0, 0045c480, 0045c530, 0045c660, 0045c6e0, 0045c740, 0045c870, 0045c9b0: all still 関数がない未実装 in ledger-S003.tsv, none present in the diff; grounds recorded in the implementation status file remain intact.

## Summary

**23 / 23 rows PASS — 23 rows flip-ready.** No NOT-PASS rows. No ledger rows flipped by this lane; no PC builds/tests run (VM-side audit only, plus the implementation lane's recorded VM cargo check PASS).
