# S2-RA-192-STATUS
- Lane: RA-192 independent re-verification, f3blk_00420000_o2.cpp 10 rows (VV-178 fixes of RA-182 MISMATCH)
- Binary md5 self-verified: cca1519163124089e768cfe336c416a5 (~/workspace/openfallout3/work/p3/Fallout3.exe) MATCHES brief
- Started: 2026-12-08 JST. In progress: canon+binary element traces.
- Targets: 00421cf0 00422420 004224d0 00425620 00422ba0 00422d70 00427bc0 0042be50 0042d8b0 0042d4e0
- Binary: md5 cca1519163124089e768cfe336c416a5 CONFIRMED by me. Canon read by me (brace scope checked). Binary disassembled by me (objdump, ra-192/scratch/dis_*.txt). Strings verified at file offsets.
- Diff vv-165->vv-178 (run by me): only 8 src files (f00421cf0, f00422420[+24d0], f00425620, f00422ba0[+2d70], f00427bc0, f0042be50, f0042d8b0, f0042d4e0) + Cargo.toml/lock package-name-only (vv165->vv178). lib.rs identical; other 63 src files identical => RA-182 PASS 70 rows unchanged.
- Tests run by me (flock, JOBS=2, dedicated target, deleted after): 97 passed / 0 failed (ra-192/logs/test.log). Verdicts rest on element traces, not tests.
- RESULT: PASS 10 / MISMATCH 0. No bug-fixed special handling needed (unconditional-copy structure itself reproduced; alloc 0x86b930 falls back to CRT malloc 0xc063f5 which can return null, so the null-dest copy path is reachable original behaviour, RA-149 line).
