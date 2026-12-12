# S2-RA-DELDTOR — STATUS (independent re-audit)
Started 2026-12-06 08:40 JST. Auditing draft commit dad0e5e (branch deldtor-draft, vm-work/).
VM only. Steps: own disasm of 9 shells+cores, RTTI owners, hold sampling, test adequacy, verdicts.
- [x] setup / exe verify (md5 cca1519163124089e768cfe336c416a5 ✓, own objdump disasm + own RTTI parser, scratch audit.py/holds.py)
- [x] 9 implemented rows: all PASS (details in final report)
- [x] 34 holds: 14 full sample + remaining 20 shell-verified; all correctly held
- [x] test adequacy + mutation reasoning: adequate
- [x] verdict: 9/9 PASS; holds 34/34 correctly held; tests adequate (independent re-run of bhk file: 151 passed/0 failed, matching draft claim; live mutation category 0x21→0x22 fails the axis-sweep test as required). PC sync + CK remain PC-window work.
