# S2-MG-48 STATUS — merge lane: flip all 516 rows of f3blk_00bc0000_o2.cpp

Started: 2026-12-07 23:32 JST (brief). Owner pre-authorization applied (standing, 2026-11-26) — project build/test/git output warnings do not stop this lane. No push by this lane. No exe work. FULLTEST not run (owner stop order).

## STATE: DONE (see bottom)

## Flip set verification (MEASURED, VM)
- Union of RA PASS sets: RA-88 337 + RA-90 26 + RA-96 5 (00bc04d0,00bd4200,00bd8f90,00bd9640,00bdccc0; ra-96 has no verdicts.tsv, VAs from S2-RA-96-STATUS.md) + RA-93 114 + RA-99 33 + RA-103 1 (00bce9e0) = 516, no overlaps.
- Ledger candidates in ledger-S023.tsv for canon src/f3staging/f3blk_00bc0000_o2.cpp with verdict not in (合格,現代化層,SPLIT-FOLDED,移植側にのみ存在): exactly 516 (未実装 509 + 中身が違う 6 + データ差異 1). Union == candidate set exactly (both differences empty, script-measured).
- Pre recount expectation: PASS 8,648 -> 9,164 (+516).

## Code systems (VM, measured)
- wv-b03: scratch step2-scratch-wv-b03/crate/src vs clone vm-drafts/wv-b03 (4b169d4, clean). Differing: batch3,batch4,batch5,batch9,batch10,batch11,batch12 + lib.rs; new: vv82_a..i (9 files). All other scratch files byte-identical to clone.
- b137: clone vm-drafts/b137 HEAD 10b7459 (905fec7 VV-81 + 10b7459 VV-84 on top of 3a807c9 draft). Files vs base da77641: b137_inits.rs, b137_loops.rs, b137_values.rs, lib.rs, tests/b137_draft_tests.rs.
- reatk-bc: scratch step2-scratch-reatk-b1-bc0000/crate/src vs clone vm-drafts/reatk-b1-bc0000 (2c375a4, clean). Differing among its 12 modules: msg_dispatch.rs, msg_dispatch2.rs, msg_dispatch_tests.rs, position_update.rs, target_update.rs (+ lib.rs placement form). Others identical.
- BASE (divergent 4 rows): clone vm-drafts/BASE commit 087c855 (VV-81): new crates/fo3_bsa/src/canon_archive.rs, fo3_bsa/src/lib.rs +1, fo3_render/src/facegen.rs +200, fo3_render/src/lib.rs. NOTE: BASE HEAD is 5450799 (VV-91 pipboy, unrelated file fo3_viewer/src/pipboy.rs) — only 087c855's 4 files are in scope here.

## Next: PC pre-state hash measurement on both trees for all candidate files; hunk-by-hunk diff accounting vs VV-81/82/84/89/93 specs before any sync.

## PC pre-state (measured, mg-48/pc_pre.ps1 -> mg-48/pc_pre_out.txt) — matches brief exactly
- integrate HEAD = 9d7db9b, clean; main = 7c97eb0 = origin/main, PENDING = 0, clean.
- ALL candidate module files ABSENT on both PC trees (batch3/4/5/9/10/11/12, vv82_a-i, b137_*, reatk-bc 12 modules, canon_archive.rs, b137 tests): this is a new landing for every system, no already-landed case, no same-name/different-content case. Existing files: GBC lib.rs (int 7D2A4B07..., main 600849CC...), GBC common.rs = reatk-540000 form FBA36DFB... on both trees (bc reatk common DIFFERS from it — root placement of bc modules would collide), fo3_bsa lib.rs BDF4E493... (both), fo3_render facegen.rs D9AE19FC... (both) + render lib.rs CEE8FA20... (both). Fetched copies: mg-48/pc-int/, mg-48/pc-main/ (hashes re-verified == pc_pre).
- BASE accounting: PC facegen.rs == BASE da77641 base form exactly (LF-normalised byte equality) -> landing the 087c855 form (+200 lines) is the intended update. PC render lib = base + appended b022_grass/lighting_info registrations; its facegen pub-use block is in base form. PC bsa lib = base + appended b069 registrations. PC GBC lib (both trees) = base + many appended registrations; none of this lane's registrations present.

## VM diff accounting (DONE, before any sync) — no unexplained hunk
- wv-b03 scratch vs clone: batch3 = VV-81 test-only (00bc8f60, no code change); batch5 = VV-81 00bc2170 + test; batch9 = VV-81 00bd0510 + test; batch12 = VV-81 00bc6640 + 00bc1a70 + 00bcb4c0 + tests; batch4 = VV-81 BSA lookup rewrite 00bc95f0/97a0/99d0 + tests; batch10 = VV-81 00bd82e0 + VV-84 00bdccc0 + tests; batch11 = VV-81 00bc58c0/00bcd6e0/00bc5570 + VV-82's recorded RefCell repair of the convert test. vv82_a-i are VV-82's new modules as fixed by VV-89 (34 rows) and VV-93 (00bce9e0). Diffs in mg-48/diff_wv_batch*.txt.
- reatk-bc scratch vs clone: exactly VV-84's fixes — msg_dispatch case37 thread condition, msg_dispatch2 types24/25 double refresh, target_update span/gate precision, position_update span-test precision, msg_dispatch_tests = VV-84's 4 new tests. Diffs in mg-48/diff_rk_*.txt.
- b137 clone: HEAD 10b7459 already carries VV-81 (905fec7) + VV-84 (10b7459); no sync needed.
- BASE clone: 087c855 carries VV-81's divergent-4 implementation; HEAD 5450799 (VV-91 pipboy) is out of scope and NOT transported.

## Clone syncs (DONE, VM)
- vm-drafts/wv-b03: 8893a14 (17 files: 7 batch syncs + vv82_a-i new + lib registrations).
- vm-drafts/reatk-b1-bc0000: d7b485e (5 files, VV-84 sync).

## Placement decisions (mechanical only, to be recorded as deviations)
1. wv-b03 -> crates/fo3_gamebryo_core/src/wv_b03/ subdir (30 files incl. mod.rs from scratch lib.rs), following the wv_b07 subdir precedent on PC. Root placement would be the clone form, but the subdir form isolates the lane's generic module names (batch*, events, small_*) — same treatment class as wv_b07. Internal `crate::` references rewritten to `crate::wv_b03::` (blanket, all occurrences are intra-lane: small_a/small_b/events/batch9/batch10/vv82_a). Registration: one appended line `pub mod wv_b03;` in each PC tree's GBC lib.rs.
2. reatk-bc -> crates/fo3_gamebryo_core/src/reatk_b1_bc0000/ subdir (13 files incl. mod.rs). REQUIRED, not optional: its common.rs differs from the PC root common.rs (reatk-540000 form), and its modules reference `crate::common::{Vec3,Atten,attenuation,SeamLog}` which the 540000 common does not provide. Internal `crate::` rewritten to `crate::reatk_b1_bc0000::` (common/msg_dispatch/msg_dispatch2/msg_dispatch3 only). Registration appended in GBC lib.rs.
3. b137 -> clone root form: b137_inits.rs / b137_loops.rs / b137_values.rs + tests/b137_draft_tests.rs; registrations appended in GBC lib.rs (clone form, 3 lines).
4. BASE divergent -> fo3_bsa/src/canon_archive.rs (new, byte copy of 087c855 form) + registration `pub mod canon_archive;` APPENDED to PC bsa lib.rs (BASE inserts it mid-file before crc32; append is functionally identical and follows the append-only lib precedent). fo3_render/src/facegen.rs = 087c855 full-file form (PC == base form proven). fo3_render lib.rs: the VV-81 pub-use facegen block replacement applied byte-exactly to the PC form (old 2-line block occurs once; this is the one mid-file lib edit, mirroring the BASE commit itself).

## VM clone tests in landing form (DONE, logs in mg-48/vm_clone_test_*.log; private targets deleted after)
- wv-b03 clone (root sync 8893a14 + wv_b03 subdir placement): fo3_gamebryo_core 1,387 passed / 0 failed.
- reatk-bc clone (root sync d7b485e + reatk_b1_bc0000 subdir placement): fo3_gamebryo_core 1,195 passed / 0 failed.
- b137 clone (10b7459): 1,013 + 45 passed / 0 failed.
- BASE clone: fo3_bsa 18 passed, fo3_render 74 + 1 passed / 0 failed.
- Placement commits: wv-b03 (subdir form), reatk-b1-bc0000 (subdir form) — see git logs.

## Transfer + PC scoped tests + commits (DONE)
- Payload: 52 files per tree (48 new + GBC/BSA/render lib.rs + facegen.rs modified), mg-48/payload-{int,main}/ + manifests; tars mg48_payload_{int,main}.tar via scp (inline-quoted options, explicit project paths only). PC Get-FileHash verification: integrate VERIFY-BAD=0, main VERIFY-BAD=0 (mg-48/pc_verify_{int,main}_out.txt); git status after extraction on both trees = exactly the expected set (4 M + new files/dirs), nothing else.
- One extra documented deviation: PC fo3_render/src/lib.rs is LF-only on disk (hash-verified anomaly vs the CRLF norm); its payload keeps LF endings (use-block replacement applied in LF form). Git noted "LF will be replaced by CRLF" on commit but the committed content matches the payload hash verification pre-commit and tests pass on both trees.
- PC scoped tests (cargo = C:\Users\metal\.cargo\bin\cargo.exe direct; -p fo3_gamebryo_core -p fo3_bsa -p fo3_render; FULLTEST not run):
  - integrate: EXIT=0 — GBC lib 1,897 + tests 2+9+4+45, BSA 54, render 98+1; 0 failed (mg-48/mg48_test_int.utf8.log). GBC delta vs MG-47 integrate (1,634) = +263 (wv_b03 + reatk_b1_bc0000 subdir tests + b137 tests file 45 included in the 60 test-file lines; lib delta +263).
  - main: EXIT=0 — GBC lib 1,727 + tests 2+9+4+45, BSA 54, render 98+1; 0 failed (mg-48/mg48_test_main.utf8.log). Same +263 GBC delta vs MG-47 main (1,464).
- PC commits (no push): integrate = 3a48d4a, main = 618356a (618356a90866abbfab09a4020639710678cb9e40) — 52 files, +21,390/−2 each. Final re-check: back on integrate at 3a48d4a, main = 618356a, pending = 1, status clean.

## Ledger reflect-95 (step2-verify-coord/ledger-reflect-95/, script mg-48/reflect.py, backup-before/ledger-S023.tsv.mg48-pre)
- Pre-flip asserts all passed (every flip VA found once in ledger-S023.tsv only, live verdict == flip-list value and non-合格, canon_file match).
- Machine diff vs backup = exactly the 516 flip rows, field idx 4 only, all -> 合格 (script-asserted, changed == flip set).
- Raw recount MEASURED: total 81,851 / PASS 9,164 / バグ修正済み 8 — 8,648 -> 9,164, +516 exactly. change_log_mg48.tsv written with per-row proof + PC commit IDs.
- Post census: target file src/f3staging/f3blk_00bc0000_o2.cpp: 630 rows {合格 533, 現代化層 75, SPLIT-FOLDED 19, 移植側にのみ存在 3} — 合格 17 -> 533. All 516 target rows flipped; no target row remains unflipped.

## STATE: DONE
- Ledger reflect-95 applied; raw recount MEASURED PASS 8,648 -> 9,164 (+516 exactly).
- PC integrate = 3a48d4a, PC main = 618356a (52 files each). Push pending: main 1 commit. No push by this lane. No exe work.
