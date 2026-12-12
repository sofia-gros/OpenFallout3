# S2-RA-183 STATUS (f3blk_00420000_o2.cpp 9-row re-audit of VV-169)
- Started 2026-12-08 13:10 JST. Judgment only; no code edits, no ledger flips, no PC access.
- Binary md5 cca1519163124089e768cfe336c416a5 verified by md5sum (matches task).
- Binary disasm done (ra-183/disasm.txt, ra-183/d.txt): A 6 rows dec->store->inc + same/null skip + DeleteThis confirmed; 00427050 2nd type dec at +0x20 with NO DeleteThis confirmed. B: helper frees at 0x421668/0x421697, item free 0x421dd6 after helper call 0x421dcb. C: sub 0x42107b / add 0x42107e / jb 0x421084 confirmed.
- D: pattern "Bip[0-9][0-9]" decoded at file off 0x9b6404; matcher call 0x425254; setter 0x8e9650 called at 0x425293 AND 0x4252b5 (additional discovery CONFIRMED); notify guard cmp *(node+8),0 at 0x42540c.
- In progress: canon matcher reading + own test run + same-id assign_node check.

## Verdicts: PASS 8 / MISMATCH 1 / HOLD 0 (detail: ra-183/verdicts.tsv) — COMPLETE 2026-12-08
- A 004250d0 PASS (dec 0x425149/store 0x42515e/inc 0x425167, DeleteThis at dec==0; canon :18325)
- A 004258e0 PASS (dec 0x425945/store 0x42595a/inc 0x425963; canon :1905)
- A 00426480 PASS (dec 0x426506/inc 0x426524, dec 0x42653d/inc 0x42655b; canon :26161)
- A 004266b0 PASS (dec 0x4266ed/DeleteThis 0x4266fe/store 0x426702/inc 0x42670b; canon :14154)
- A 00426d80 PASS (dec 0x426de8/store 0x426dfd/inc 0x426e06; canon :6747)
- A 00427050 PASS (per-type difference CONFIRMED: A dec+4 with DeleteThis 0x4270c8; B dec+0x20 at 0x4270ee with NO DeleteThis; canon :6974)
- B 00421d90 PASS (helper frees node 0x421668/0x421697, item free 0x421dd6 after call 0x421dcb; canon :24273)
- C 00421010 PASS (sub 0x42107b/add 0x42107e/jb 0x421084 wrap re-examination; canon :5565)
- D 00425190 MISMATCH (residual only): RA-176 items + additional discovery all fixed and binary-verified (pattern decoded at file off 0x9b6404, matcher call 0x425254, canon matcher f3blk_00bc0000_o2.cpp:5562/fold :24404, my 23-case acceptance run matched; Notify guard cmp *(node+8),0 at 0x42540c; setter 0x8e9650 called 0x425293+0x4252b5 and inlined in scan branch dec 0x42534d/inc 0x42536c — additional discovery CONFIRMED; fresh-node name = non-null [0xe207a8] at +8 via 0x824ea3; normalization pre-pass :3057 leaves pattern invariant in all modes). Residual: assign_node replaces held NodeModel on old_id==new_id, canon setter 0x8e9650 is a total no-op there (cmp 0x8e965b/je 0x8e968a). Self-run counterexample (ra-183/check): held node id1 attached=[(0,1)] child=Some(3) count3 -> impl returns attached=[] child=None (counts correct).
- Self-run tests (corroboration only): VV-169 suite 21 passed/0 failed (flock, CARGO_BUILD_JOBS=2, dedicated target, deleted after). RA-176 local-RAII PASS line re-checked: all 6 A rows are persistent member assignments; line applied correctly.
