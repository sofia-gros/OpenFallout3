# S2-MG-52 STATUS — merge lane: land + flip RA-46 26 rows (vv-13f fo3_esm) + RA-31 3 rows (b050 fo3_physics)
Started: 2026-12-08 00:59 JST (brief). Predecessor MG-51 DONE (PASS 9,761, PC integrate=c069a9b, main=411aa04, pushed, pending 0, GitHub main=411aa04). Owner standing pre-authorization 2026-11-26 applies. No push by this lane. No exe. FULLTEST not run. Ledger reflect = reflect-99.

## Flip set (from brief + RA records, verified against source STATUS files)
- RA-46 (S2-RA-46-STATUS, vv-13f @9daa48a, canon src/f3staging/f3blk_00440000_o2.cpp): 26 PASS = 00448b50 00448da0 004490f0 0044a2d0 0044f4b0 00453590 00453630 00453760 004537a0 004537b0 00453800 00453960 0045aa10 0045aab0 0045ab80 0045ad10 0045add0 0045ae40 0045af20 0045afe0 0045b310 0045b430 0045b4b0 0045b6e0 0045e890 0045edf0. NOT in set: 00448f60 + 0045ae90 (RA-46 MISMATCH). Diagnostics sink-family rows are among RA-46's 37 UNJUDGED holds — not touched. Exclusion-4 re-check for 00448b50 (per MG-51 note): RA-46 §A records 00448b50 PASS with no ledger-vs-canon discrepancy (its format is an opaque global in both; its second report is a distinct seam method carrying both arguments); the shared-seam conflation is the mechanism of 00448f60's MISMATCH only. 00448b50 itself is not a sink-family hold row (it is in the judged 28 (b) rows). -> flip proceeds for all 26.
- RA-31 (S2-RA-31-STATUS, mech-01 @2c93807): 3 PASS flip-ready = 00e48b90 00d9e4a0 00d9e680. NOT in set: 00d9ea80 (MISMATCH, merge key).
- Expected raw recount: PASS 9,761 -> 9,790 (+29 exactly).

## Judged forms (VM, measured)
- vv-13f @9daa48a: the 5 fo3_esm modules (chunk_scan/singletons/scratch_text/spell_list/slot_save) are NEW files vs base da77641 (pure additions, +3092 lines with lib.rs +5 registrations after `pub mod file_state;`). Files are self-contained (no crate:: cross-refs beyond std). ra-46 clone @9daa48a holds the identical judged form.
- mech-01 @2c93807: b050_group_filter.rs + b050_end_of_step.rs are NEW files vs base; b050_end_of_step.rs re-exports quick_sort_entries from b050_end_of_step_sort.rs (compile dependency, must land with it). lib.rs adds 5 registrations in mech-01, but b050_bvtree_agent / b050_convex_list_agent are NOT part of RA-31's judged form (not referenced by the judged files; their rows are not in the flip set) -> NOT landed by this lane (scope record).
- Landing form follows MG-45F..51 precedent: new files as-is (no placement rewrite needed — flat crate src layout matches PC crates), lib.rs built per-tree from hash-verified fetched PC copies with registrations inserted only.

## PC pre-state (MEASURED, mg-52/pc_pre_out.txt) — matches brief exactly
- integrate=c069a9b, main=411aa04=origin/main, PENDING=0, both trees clean. All 8 target module files ABSENT on both trees. lib.rs hashes identical on both trees: fo3_esm 728FEA65..., fo3_physics EAB1B3AD... (fetched copies in mg-52/pc-fetch/ hash-match).

## Diff accounting (MEASURED)
- Judged-clone identity: vv-13f files byte-identical to ra-46 clone files (5/5 cmp OK); mech-01 files byte-identical to ra-31 clone files (3/3 cmp OK). Both source clones clean at judged commits (9daa48a / 2c93807).
- vv-13f vs base da77641: the 5 modules are pure new-file additions; lib.rs +5 registrations after `pub mod file_state;` — the PC esm lib.rs has the identical context at line 23, so the same insertion was applied to the fetched PC copy (CRLF preserved). No unexplained hunk.
- mech-01 vs base: b050 files pure additions; PC phys lib.rs tail differs from mech-01 base lib, so the 3 registrations (group_filter/end_of_step/end_of_step_sort, mech-01 relative order) were appended at the PC file's end. b050_bvtree_agent/b050_convex_list_agent NOT landed (not in RA-31's judged form, not referenced by judged files, their rows not in flip set).
- VM clone tests (flock, JOBS=2, 1.99.1, private targets deleted after): vv-13f fo3_esm filtered modules 25 passed / 0 failed (= RA-46's own leg); mech-01 fo3_physics b050 20 passed / 0 failed (= RA-31's own leg).

## Transfer + PC scoped tests + commits (DONE)
- Payload: 10 files per tree (8 new modules + 2 lib.rs). VERIFY int files=10 BAD=0, main files=10 BAD=0; git status after extraction on both trees = exactly those 10 (2 M lib.rs + 8 new).
- PC scoped tests (cargo = C:\Users\metal\.cargo\bin\cargo.exe direct; FULLTEST not run): fo3_esm integrate 477 passed / 0 failed EXIT=0; fo3_esm main 477 / 0 EXIT=0; fo3_physics integrate 398 / 0 EXIT=0; fo3_physics main 398 / 0 EXIT=0.
- PC commits (no push): integrate = 08e1b23, main = 1868083 (10 files, 3,885 insertions each). Final re-check: integrate at 08e1b23, main = 1868083, pending = 1, tree clean.
- NOTE (process): the first main-commit attempt staged 0 files because the branch-carry of the extracted working tree had already been committed on integrate; recovered by re-extracting + committing on main inside a single script (pc_extract_commit_main.ps1, VERIFY BAD=0 before commit). No content difference resulted.

## Ledger reflect-99 (step2-verify-coord/ledger-reflect-99/, script mg-52/reflect.py, backups backup-before/{ledger-S003,ledger-G206,ledger-G255}.tsv.mg52-pre)
- Scope: S003 (26 RA-46 rows), G206 (00e48b90), G255 (00d9e4a0/00d9e680). Pre-flip asserts passed (each VA once in the whole ledger, canon file match, current verdict 関数がない未実装 for all 29).
- Machine diff vs backups = exactly the 29 flip rows, field idx 4 only, all -> 合格 (script-asserted per chunk: S003 changed 26, G206 changed 1, G255 changed 2).
- Raw recount MEASURED: total 81,416 data rows / PASS 9,761 -> 9,790 (+29 exactly) / バグ修正済み 8.
- Post census of canon file src/f3staging/f3blk_00440000_o2.cpp: 619 合格 / 39 関数がない未実装 / 28 現代化層 — remaining 39 target rows = RA-46's 37 unjudged holds (incl. diagnostics sink-family) + 2 MISMATCH (00448f60, 0045ae90), untouched as required. Completed-file census unchanged: 593/1,747 loose, 143/1,747 strict (same ledger-derived definition as MG-51).

## STATE: DONE
- 29 rows flipped (reflect-99), judged forms landed on both PC trees, PC integrate = 08e1b23, main = 1868083, push pending = 1 commit. No push by this lane. No exe work.
