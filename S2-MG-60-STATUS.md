# S2-MG-60 STATUS — merge lane: apply VV-122 fixes (8 rows, f3blk_00480000_o2.cpp) to landed vv119_480000 + ledger flip (reflect-107)

- Started: 2026-12-08 06:25 JST (brief). Predecessors: MG-59 (landing of VV-119 forms, integrate=ccc89aa / main=ef93358, reflect-106), VV-122 (fixes for RA-128 MISMATCH 8), RA-131 (independent re-verification PASS 8 / MISMATCH 0, ra-131/verdicts.tsv).
- Latest ledger-reflect at start verified by directory listing: ledger-reflect-106 → this lane uses ledger-reflect-107.
- No push by this lane. No exe. FULLTEST not run (owner stop order). No schtasks used. All PC work windowless via ssh-pc.sh / direct cargo.exe.

## Step 1 — current ledger labels of the 8 rows (MEASURED at start)
- All 8 present exactly once in audit/chunks/ledger-G012.tsv, canon = src/f3staging/f3blk_00480000_o2.cpp.
- Labels: 関数あるが中身が違う 3 (0048bb10, 0048c130, 0049ffc0) + 関数がない未実装 5 (00492e70, 0049b240, 0049c490, 0049dec0, 0049df50). None already 合格 → no MG-58-style no-op case; all 8 flipped after landing + PC tests.

## Step 2 — PC pre-state (MEASURED, mg-60/pc_pre_out.txt)
- Tree clean, branch integrate, HEAD integrate = ccc89aa, main = ef93358 (both exactly the MG-59 commits), no cargo/rustc processes → direct landing in A:\Project\openfo3-integrate, no local-clone fallback needed.

## Step 3 — landed-vs-VV-119 check + application (DONE, mg-60/pc_land_out.txt)
- Pre-landing SHA-256 of the 5 target files on PC (integrate) matched vv-119/impl byte-for-byte (lip AD2F0966…, splatter F227B209…, region_load 2597E09A…, misc5 00B322CA…, scene 659C4B19…) → the landed form differed from vv-119 only by nothing, so applying vv-122 changes exactly the VV-122 8-row delta and nothing else.
- Payload: vv-122/impl/src/{lip,splatter,region_load,misc5,scene}.rs only, tar SHA256 76389E60… verified on PC before extraction (mg-60/manifest.tsv).
- Per branch: checkout → clean check → copy 5 files into crates/fo3_esm/src/vv119_480000/ → post hashes match vv-122/impl byte-for-byte on BOTH branches (lip 1E8EFB55…, splatter 40F9C3DF…, region_load AD6AB881…, misc5 FF784065…, scene 4F6E9DC7…) → git add (explicit 5 paths only) → commit. Each commit: 5 files, 234 insertions, 46 deletions — identical to the vv-119→vv-122 patch scope.
- PC commits (no push): **integrate = 29a465b**, **main = 7c4e778**. Final state: branch integrate, tree clean.
- No other code touched; lib.rs and all other module files unchanged.

## Step 4 — PC scoped tests (DONE, mg-60/pc_test_out.txt; full logs mg-60/mg60_test_integrate.log / mg60_test_main.log fetched from PC)
- cargo = C:\Users\metal\.cargo\bin\cargo.exe direct, `cargo test --offline -p fo3_esm --no-fail-fast`, FULLTEST not run.
- integrate: EXIT=0 — 827 passed / 0 failed total across suites (lib 656 incl. vv119_480000's 72 tests = vv-119's 65 + VV-122's 7 new).
- main: EXIT=0 — identical totals, 827 passed / 0 failed.
- (MG-59 baseline was 820; +7 = exactly VV-122's new tests.)

## Ledger reflect-107 (step2-verify-coord/ledger-reflect-107/, script reflect_mg60.py, backup backup-before/ledger-G012.tsv.mg60-pre)
- Change: the 8 RA-131 PASS rows only, field idx 4 only → 「合格」 (3 from 関数あるが中身が違う, 5 from 関数がない未実装). Machine-verified vs backup: exactly 8 lines changed, field idx 4 only, line count invariant (423 split lines in ledger-G012.tsv).
- change_log_mg60.tsv records all 8 rows with the source chain (VV-119 impl → RA-128 MISMATCH → VV-122 fix → RA-131 PASS → this landing, PC commits 29a465b / 7c4e778).
- Raw recount MEASURED (script + independent awk, two methods agree): total 81,416 / PASS 10,906 → **10,914** (+8 exactly) / バグ修正済み 9 unchanged.
- Canon file census post-flip (ledger-G012.tsv): 合格 157 / 関数がない未実装 162 / 関数あるが中身が違う 25 / 現代化層 71 / バグ修正済み 2 / データ差異 1 / 移植側にのみ存在 3 = 421 data rows.

## STATE: DONE
- Applied 8 rows' fixes (5 files, both branches), flipped 8 (reflect-107). Measured totals: 81,416 / PASS 10,914 / バグ修正済み 9.
- **Push pending: YES — main: 1 commit (7c4e778) pending vs origin/main (measured on PC after landing; the MG-59 main commit ef93358 was pushed by the coordinator in the meantime, origin/main..main = 1). integrate: 1 commit (29a465b) on top of ccc89aa; integrate has no origin/integrate ref (per MG-59).** This lane did not push.
