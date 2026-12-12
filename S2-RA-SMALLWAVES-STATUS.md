# S2-RA-SMALLWAVES — STATUS (independent re-audit, read-only)

Lane: RA audit of branch `smallwaves-draft` (111 rows: REGCALL 36 / VTWRAP 24 / PREDWRAP 19 / PACK3CALL 17 / GLOBAL2CALL 15).
Machine: VM only. Owner pre-authorization: git/build/test on project worktrees pre-approved; 2026-12-06 11:48 go-ahead covers commits + scoped cargo in VM draft trees. No execution-risk notice has blocked this lane.

## Progress
- [x] Read RULES.md, FIN2 draft status, predecessor DRAFT status.
- [x] Own clone (git clone --local), commits c0265f7/81afd99/b1d4b8c/f386fdd/706c763 on da77641 verified; diff confined to 5 new modules + 2 lib.rs registrations (578 insertions, 0 deletions).
- [x] Independent disassembly: MY OWN capstone sweep (fresh script ra_disasm.py, PE-section VA mapping, exe MD5 cca1519163124089e768cfe336c416a5 = census) of ALL 111 bodies with strict per-instruction skeleton assertions — parameters extracted from the binary compared against the module tables: REGCALL 36/36, VTWRAP-A 12/12, VTWRAP-B 12/12, PREDWRAP 19/19, PACK3CALL 17/17, GLOBAL2CALL 15/15 — 111/111 PASS, zero disagreements (so no family needed escalation beyond the full sweep, which was done anyway). PREDWRAP formula (returned & 0xFFFFFF00) | (low!=0) confirmed against `test al,al; setne al` for every row; both chains (0x008cb0c0→0x008ca9b0, 0x00aa0ac0→0x00aad610) present with in-family callees. GLOBAL2CALL arg order (first, second, constant) confirmed from push order. PACK3CALL VA set verified independently from the binary (all 17 row VAs decode to the exact skeleton).
- [x] Row identity: module row sets == per_row.md row sets exactly per family (36/24 with A/B split 12/12 disjoint, 19/17/15), AND == the census sets in step2-scratch-mech-census-3/family_rows.json (REGCALL36/VTWRAP/PREDWRAP/PACK3CALL/GLOBAL2CALL) — all five IDENTICAL, no extras, no omissions.
- [x] Seam discipline: grep FUN_/DAT_/Cls_/sub_ over the 5 modules = 0 hits; all unmodelled callees behind named seam traits (LookupRegisterSeam, VtableCallSeam, PredicateSeam, FourArgumentSeam, ThreeArgumentSeam); addresses only as table keys/constants; no fabricated bodies (every body is the generic family trace driven by the row's own table entry).
- [x] Tests reproduced in my clone (flock, CARGO_BUILD_JOBS=2, private target): new tests regcall 4 + vtable 4 + predicate 5 + global 4 = 17/17 fo3_gamebryo_core, four_argument_forwards 4/4 fo3_physics (21 new total, as claimed). Full packages: 1077 passed / 0 failed. (FIN2's "broader filter 108/0" filter string could not be identified; the full-package run supersedes it.)
- [x] Mutations (both in my clone only, both reverted, tree clean @ 706c763): (1) swapped REGCALL register constants of rows 0x00a9f480↔0x00a9f4c0 → spot_rows_match_independent_literals FAILED (got 0x823d60, expected 0x823d00) as required; (2) flipped PREDWRAP predicate (!= 0 → == 0) → 3 tests FAILED as required.
- [x] Warnings: cargo check -p fo3_gamebryo_core -p fo3_physics = 11 warnings total, 0 in the five touched modules.

## VERDICT — ALL FAMILIES PASS, flip-eligible = 111 rows
- REGCALL 36/36 PASS · VTWRAP 24/24 PASS (A 12 + B 12) · PREDWRAP 19/19 PASS · PACK3CALL 17/17 PASS · GLOBAL2CALL 15/15 PASS.
- Defects found: none.
- Note: intermittent "Disk quota exceeded" errors hit scratch writes during this lane (shared VM quota, other lanes' trees total ~177G under openfallout3/); all runs were retried to completion and the audited tree was never modified (mutations reverted; final git status clean).
