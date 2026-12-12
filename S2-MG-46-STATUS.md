# S2-MG-46 STATUS — merge lane: flip 27 rows of f3blk_00540000_o2.cpp (RA-85 9 + RA-86 18)

Date: 2026-12-07 JST. Owner pre-authorization applied (standing) — no execution-risk stop encountered. No push by this lane. No exe work. FULLTEST not run (owner stop order respected).

## STATE: DONE

- Ledger reflect-93 applied; raw recount MEASURED: total 81,851 / PASS 8,613 → **8,640** (+27 exactly) / バグ修正済み 8.
- PC integrate = **300788c**, PC main = **e8c5232** (16 files, +367/−72 each). Push pending: main **2** commits (MG-45F 1805600 + this lane e8c5232; origin/main still 1ffb875). No push by this lane.

## PC pre-state (measured, mg-46/pc_pre.ps1 → mg-46/pc_pre_out.txt) — matches brief exactly

- integrate HEAD = 2539381, branch integrate, clean. main = 1805600342d3e7941e1d3929be02f7675bcf0683, origin/main = 1ffb875, PENDING = 1.
- RA-85 landing verification (PC, both trees): SHA-256 of fo3_esm/src/adep_predicate_users.rs and fo3_gamebryo_core/src/{g1a,g1b,g1f,g1g,g1h,g1i}.rs on integrate AND main all match the MG-45F payload manifests (mg-45/payload-int-manifest.tsv / payload-main-manifest.tsv) — 46/46 hash checks OK including the wv_b07 pre-state below. The 9 RA-85 rows' code (adep2 005552e0; reatk-b1 00554dc0/0055dbc0/00550950/0055a790/00555db0/00559110/0055b110/0055b750) is landed on both PC trees; this lane transferred nothing for them.
- wv_b07 pre-state (PC, both trees): the 16 RA-86 target files hash-match the MG-45F landed forms exactly (old clone 544c487 forms). So replacing them with the VV-75F forms is the intended update, not an unexpected same-name/different-content case — no stop condition hit.

## Ledger pre-state (measured)

- Raw recount pre: total 81,851 / PASS 8,613 / バグ修正済み 8. All 27 flip rows located in ledger-S009.tsv only, canon_file = src/f3staging/f3blk_00540000_o2.cpp, live verdict non-合格 for every row (26 × 関数がない未実装 + 005400f0 関数あるが中身が違う). Target-file census pre: 602 rows {合格 473, 未実装 78, 現代化層 50, 中身が違う 1}. Next free reflect = 93 ✓. Flip list with proof sources: mg-46/flip-list.tsv.

## Clone sync (RA-86, step ①–②) — machine diff accounted BEFORE copying

- Mechanical diff scratch (step2-scratch-wv-b07/crate/src) vs clone (vm-drafts/wv-b07/crates/fo3_gamebryo_core/src/wv_b07): exactly 16 differing files — m01, m02, m08, m12, m14, m15, m17, m20, m23, m28, m32, m42, m44, m45, m49, tests.rs; the other 38 files byte-identical; no clone-only file except mod.rs (placement form). Full diff saved: mg-46/scratch_vs_clone.diff (796 lines).
- Every hunk read and matched to VV-75F's fix spec: m01 part_present gate (00544390); m02 callee_result (00554c90); m08 fallback + clone_quest data/flag0c (005422c0/00546070); m12 splice insertion both branches (00559c90); m14 ref_value seam (005400f0); m15 every-node decrement + (bool, Option) return (00541a00); m17 counter clamps + restore-before-log (0055e560); m44 same shape (00543df0); m20 next_exists gate + clone_idle fallback (00552d40/005535e0); m23 resolved write-back (00541e80); m28 count equality (00547010); m32 flattened payload test (00545380); m42 endian-fix before scatter (0054d590); m45 v094_result/node_id (00555360); m49 TypeByte(i8) + note_type &mut + create-path true (00545660/00556050); tests.rs = the one updated read_script_token call + the 18 vv75_* discriminating tests. **No unexplained hunk.** No new module files — lib.rs untouched (per brief).
- Synced (16 files copied) and committed on vm-drafts/wv-b07: **49b0a6c** (16 files, +367/−72), tree clean.

## Placement deviation (recorded, mechanical only)

- First PC scoped test on integrate FAILED (exit 101, log mg-46/mg46_test_int_gbc.log first run): 13 × E0432 unresolved import `crate::m08/m15/m17/m44/m20/m28/m32/m42/m45/m49` from the vv75 tests in tests.rs. Cause (verified from sources): in the scratch crate tests.rs sits at the crate root so `crate::mXX` resolves; in the PC/clone placement tests.rs lives inside `wv_b07`, and the PC lib.rs re-exports only m01,m02,m03,m04,m05,m06,m07,m09,m10,m12,m13,m14,m18,m23,m30,m39 at the crate root (MG-45F form) — the 10 modules above have no crate-root re-export.
- Fix applied (placement form only, same class as MG-45's adep2 tests crate-name rewrite): inside the vv75 test section of the clone's tests.rs only, the 18 inner `use crate::mXX::*;` lines were rewritten to `use crate::wv_b07::mXX::*;`. No test logic, no assertion, no production code changed; lib.rs NOT touched. Clone commit **0db16c7** (1 file, +18/−18).
- VM-side validation before re-transfer: `cargo test --offline -p fo3_gamebryo_core` in the clone (flock, CARGO_BUILD_JOBS=2, private target under mg-46/, deleted after): EXIT=0, 1,054 passed / 0 failed (mg-46/vm_clone_test.log).

## Transfer (step ③) — payload mg-46/payload/, manifest mg-46/payload-manifest.tsv

- 16 files, CRLF-converted from the synced clone forms (49b0a6c + 0db16c7 for tests.rs); per-file CRLF→LF roundtrip == clone bytes asserted in the builder.
- Shipped as mg-46/mg46_payload.tar via scp (inline-quoted options, explicit project paths only, no key material). PC Get-FileHash verification (mg-46/pc_verify.ps1): integrate VERIFY-BAD=0, main VERIFY-BAD=0 (mg-46/pc_verify_int_out.txt / pc_verify_main_out.txt). git status after extraction on both trees = exactly the 16 expected modified files, nothing else.
- (Bookkeeping note: the first re-verify after the tests.rs fix showed VERIFY-BAD=1 because the VM-side manifest update script initially failed to replace the tests.rs line and the stale manifest was uploaded; the PC file itself already carried the correct new hash 586DA015…. Manifest corrected, re-uploaded, re-verify = BAD=0 on both trees.)

## PC scoped tests (cargo = C:\Users\metal\.cargo\bin\cargo.exe direct; fo3_gamebryo_core only — no fo3_esm file changed by RA-86, and RA-85 rows needed no transfer)

- integrate (mg46_run_test.ps1 -Tree integrate): GBC EXIT=0 — **1,565 passed / 0 failed** (5 result lines: 1550+2+9+4+0; log on PC A:\Project\mg46_test_int_gbc.log, copy mg-46/mg46_test_int_gbc.utf8.log). MG-45F integrate was 1,547; +18 vv75 tests = 1,565 ✓.
- main (mg46_run_test.ps1 -Tree main): GBC EXIT=0 — **1,395 passed / 0 failed** (1380+2+9+4+0; mg-46/mg46_test_main_gbc.utf8.log). MG-45F main was 1,377; +18 = 1,395 ✓.

## PC commits (step ④, no push)

- integrate: **300788c** — 16 files changed, 367 insertions(+), 72 deletions(-), tree clean after, back on integrate at end.
- main: **e8c5232** (e8c52320925a326652a9aa4d067604c268e79c4a) — 16 files changed, 367 insertions(+), 72 deletions(-). Final re-check after all work: integrate = 300788c623985e229c556d302bd23fb7649d917d, main = e8c5232…, pending = 2, status clean.
- Push pending after this lane: main = **2** (origin/main..main, measured in mg-46/commit_main_out.txt).

## Ledger reflect-93 (step2-verify-coord/ledger-reflect-93/, script mg-46/reflect.py, backup-before/ledger-S009.tsv.mg46-pre)

- Pre-flip asserts all passed inside the script (every flip VA found once, live verdict == flip-list value and non-合格, canon_file match, chunk == ledger-S009.tsv).
- Machine diff vs backup = exactly the 27 flip rows, field idx 4 only, all → 合格 (script-asserted, changed == flip set).
- Raw recount MEASURED: total 81,851 / PASS **8,640** / バグ修正済み 8 — i.e. 8,613 → 8,640, +27 exactly. change_log_mg46.tsv written with per-row proof + PC commit IDs.
- Post census (same recount): target file src/f3staging/f3blk_00540000_o2.cpp: 602 rows {合格 500, 関数がない未実装 52, 現代化層 50} — 合格 473 → 500, and the file's last 中身が違う row (005400f0) is gone. File NOT complete (52 rows remain); completed-file count unchanged.

## Bottom line (MG-46)

The 27-row flip is landed and flipped: RA-85's 9 rows verified already-landed on both PC trees by hash (MG-45F forms, 46/46 checks OK, no transfer); RA-86's 18 rows landed via clone sync (vm-drafts/wv-b07 49b0a6c + placement commit 0db16c7) → PC integrate 300788c / PC main e8c5232 (16 files, +367/−72 each; scoped fo3_gamebryo_core tests green on both trees, logs in mg-46/); ledger reflect-93 applied with measured recount PASS 8,613 → **8,640** (+27), target-file census 合格 473 → 500 of 602 (file not complete). Push pending: main 2 commits (coordinator batch push); no push and no exe update by this lane.
