# S2-MG-53 STATUS — merge lane: land + flip 576 rows of f3blk_004a0000_o2.cpp
Started: 2026-12-08 03:09 JST (brief). Predecessors MG-45..MG-52 DONE (MG-52: PASS 9,790, PC integrate=08e1b23, main=1868083). Owner standing pre-authorization 2026-11-26 applies. No push by this lane. No exe. FULLTEST not run (owner stop order). Ledger reflect = reflect-100.

## Flip set (from brief, verified against RA verdicts.tsv files, MEASURED)
- RA-109 PASS 261 + RA-112 PASS 281 + RA-113 PASS 17 + RA-116 PASS 3 + RA-117 PASS 7 + RA-118 PASS 7 = 576 distinct VAs, no overlaps (mg-53/flip-list.json, script-verified).
- 004a2370 (in RA-112's 281) flipped as special class バグ修正済み (NOT 合格).
- Conditional PASS (landed; condition recorded in change_log): 004abfa0 and 004b1580 (RA-118: seam / runtime-global values unproven, supplier-side responsibility).
- Judged forms: VV-98 drafts (RA-109), VV-100 fixes (RA-113), VV-101 crate (RA-112), VV-106 fixes (RA-116), VV-107 fixes (RA-117), VV-108 fixes (RA-118).
- Ledger pre-check (MEASURED): all 576 rows live only in audit/chunks/ledger-S004.tsv with canon src/f3staging/f3blk_004a0000_o2.cpp; current verdicts 未実装 521 + 現代化層 44 + 中身が違う 11, none already 合格. Canon non-flip non-PASS rows = exactly 7 (004a29f0 SPLIT-FOLDED + 6 VV-101 holds 004b1cc0 004b2df0 004bb660 004bb9a0 004bcd80 004be1a0) — untouched.

## Judged forms / landing sources (VM, measured)
- b136 clone @266ed08 (VV-106 HEAD): nw_b136_* 8 modules + tests/nw_b136_expectations.rs, pure additions vs base. All B136 drafted rows are in the flip set.
- wv-f4a clone @9cdd117 (VV-106 HEAD): wv_f4a_g1..g11,g2b + tests/wv_f4a_expectations.rs, pure additions; scratch-vs-clone diff = placement path rewrites + VV-106 g3 fix only.
- reatk-b1-4a0000 clone: records diff vs base = VV-100+VV-107 pure additions (10 record files + NEW load_body.rs + records/mod.rs +2). g1a..g1g+common.rs from B1-25 FIN placement @2ae3c0a. VV-100's 004b92b0 fix existed only in scratch -> synced into the clone by this lane (commit 7e1c200: g1g.rs = scratch form exactly, tests2 += door_canon_fixes_vv100 verbatim).
- wv-d clone @88d7267: only wvd3_d.rs (4 flip rows) + its seam support wvd_model.rs landed (be_a precedent); other wvd_* modules are other canon files' rows, NOT landed.
- vv-101 crate (git-external, VV-108 form): m1..m12 + tests1..12 landed as NEW subdir crates/fo3_esm/src/vv101_a0000/ (mod.rs = crate lib.rs). Placement rewrite (mechanical, tests only): crate::mX -> crate::vv101_a0000::mX (m*.rs have no crate:: refs).
- cparent rest.rs: PC form == clone 469b826 form (both trees, hash-verified). Function-level landing ONLY: make_ammo line -> VV-100 audited form (memset0(0x9c,8) before clear_string). Scratch-vs-469 diffs in make_resource / make_sandbox / destroy_dialogue are other files' rows (VV-86 audited forms already on PC) and were NOT touched.
- BASE @7e54659: fo3_ui hacking.rs (VV-100 difficulty_tier form) + tests/golden_formulas.rs/.tsv/gen.py. PC pre-forms == da77641 base on both trees (hash-verified incl. golden files). difficulty_tier's only external caller is the golden test (updated together); lib.rs re-export is name-only.
- PC pre-state (MEASURED, mg-53/pc_pre_out.txt + pc_fetch): integrate=08e1b23, main=1868083=origin/main, PENDING=0, clean; records/* == base, rest.rs == 469b826, hacking.rs == base on both trees; nw_b136_*/wv_f4a_*/g1*/common/wvd*/vv101_a0000 all ABSENT.
- Payload audit: 75 payload files byte-identical (LF-normalized) to judged forms; rest.rs differs from PC pre-form by exactly the make_ammo line; lib.rs x2 = fetched PC copies + appended registrations only (ESM +33 lines, GBC +2). 78 files per tree.

## VM clone tests (flock, JOBS=2, cargo 1.99.1, private targets deleted after; logs mg-53/vm_test_*.log)
- b136 fo3_esm 421 passed / 0 failed; wv-f4a fo3_esm 457 / 0; reatk fo3_esm 427 / 0 (426 + new vv100 test); wv-d GBC 1201 / 0; vv101 crate 158 / 0; cparent scratch crate 65 / 0; BASE fo3_ui 453 / 0. All match the VV/RA lanes' own measured counts.

## CONCURRENCY INCIDENT + resolution (recorded in full)
- While this lane worked, a parallel lane (fo3_combat VV-103/104/109 work) was using the shared PC tree: it held branch main with 33 uncommitted files. This lane's first extraction into the shared tree landed on that dirty main checkout; it was FULLY reverted within the same hour (only this lane's 78 paths; the other lane's files untouched, verified by status diff).
- Landing therefore proceeded in a PC-side local clone A:\Project\openfo3-mg53work (clone --local from openfo3-integrate; commits 730cea0 integrate / 9702046 main), with all scoped tests run there. After the parallel lane finished (shared tree clean on integrate), the two commits were fetched and cherry-picked into the shared tree with zero conflicts: integrate = 1f57f0f, main = 71aef8a (78 files, 18,573 insertions, 26 deletions each). Shared-tree hash re-verify: 77/78 byte-exact; rest.rs differs only by CRLF normalization (LF-normalized content identical; PC git stores CRLF per tree convention). Temporary remote mg53w removed afterwards; final shared state: branch integrate, DIRTY=0, PENDING=3 (parallel lane's 2 commits + this lane's 1 on main).

## PC scoped tests (in openfo3-mg53work clone, cargo = C:\Users\metal\.cargo\bin\cargo.exe direct; FULLTEST not run)
- integrate: fo3_esm EXIT=0 — 755+ tests all green (lib 584, wv_f4a_expectations 62/62, nw_b136_expectations 26/26, real-data suites included); fo3_gamebryo_core EXIT=0 (lib 1,979 + 33 suites, 0 failed); fo3_ui EXIT=0 (517 passed / 0 failed).
- main: fo3_esm EXIT=0 — 755 passed / 0 failed; fo3_gamebryo_core EXIT=0 — 2,352 / 0; fo3_ui EXIT=0 — 287 / 0.
- ONE initial failure, resolved: wv_f4a_expectations angle_body_double_precision_acos failed on Windows ONLY at its premise assertion assert_ne!(r, 0.003999f32.acos()) — MSVC acosf returns 1.5667974, identical to the canon f64 form, so the glibc-only discriminating premise does not hold on Windows. The implementation and the canon-value assertion (assert_eq vs (0.003999f64).acos() as f32 = 1.5667974) pass. Landing-copy adjustment (precedent: MG-50 test adjustments): that single premise line was dropped from the PC landing copy of the test file (assemble.py, asserted count==1); implementation untouched. VM clone keeps the original test (green there). Recorded here as the lane's only deviation from the judged form, test-only.

## Ledger reflect-100 (step2-verify-coord/ledger-reflect-100/, script mg-53/reflect.py, backup backup-before/ledger-S004.tsv.mg53-pre)
- Scope: ledger-S004.tsv only (all 576 rows). Pre-flip asserts passed (each VA once in the whole ledger, canon match, current verdict in {未実装, 現代化層, 中身が違う}).
- Machine diff vs backup = exactly the 576 flip rows, field idx 4 only, line count invariant: 575 -> 合格, 004a2370 -> バグ修正済み.
- Raw recount MEASURED: total 81,416 data rows / PASS 10,123 -> 10,698 (+575 exactly) / バグ修正済み 8 -> 9 (+1). NOTE: baseline at lane start was PASS 9,790; the +333 difference is the parallel combat lane's own flip during this lane's run (measured at reflect time, not part of this lane's set — this lane's delta is exactly +575/+1 against the reflect-time baseline).
- Post census of canon file src/f3staging/f3blk_004a0000_o2.cpp: 621 合格 / 1 バグ修正済み / 6 関数がない未実装 / 1 SPLIT-FOLDED = 629. Remaining 7 = the 6 VV-101 holds + 004a29f0 SPLIT, untouched as required. Completed-file census unchanged: 593/1,747 loose, 143/1,747 strict.
- change_log_mg53.tsv records the VA set with RA sources; 004abfa0 and 004b1580 carry their conditional-PASS notes (seam / runtime-global values unproven); 004a2370 carries the special-class note.

## STATE: DONE
- 576 rows flipped (reflect-100): 575 合格 + 1 バグ修正済み. Judged forms landed on both PC trees via cherry-picked commits: shared integrate = 1f57f0f, main = 71aef8a (originals 730cea0 / 9702046 in A:\Project\openfo3-mg53work). Push pending = 3 commits on main (coordinator batches; this lane did not push). No exe work.
- 着地保留: NONE — all 576 rows landed (no missing-slot rows; every system found a landing slot).
- Remaining for future lanes: the 7 non-flip rows of this file (6 holds need producer-path evidence; 004a29f0 SPLIT-FOLDED needs boundary evidence).
