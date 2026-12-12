# S2-MG-64 STATUS — merge lane: land RA-136/137/138/140/141/142/143/144/145 confirmed 239 rows of f3blk_00520000_o2.cpp (PASS 235 + バグ修正済み 4) + ledger flip (reflect-111)

- Started: 2026-12-08 07:49 JST (brief). Owner standing pre-authorization 2026-11-26 applies. No push by this lane. No exe. FULLTEST not run (owner stop order). No schtasks. All PC work windowless via ssh-pc.sh / direct cargo.exe. scp inline-quoted options, explicit project file paths only.
- Latest ledger-reflect at start = reflect-110 (MG-63) → this lane uses reflect-111.

## Step 1 — current ledger labels of the 239 target rows (MEASURED, mg-64/targets.json, mg-64/step1_labels.tsv)
- Target set built from the verdicts.tsv files themselves (RA-136 PASS 156 / RA-137 PASS 32 / RA-138 PASS 19 / RA-140 PASS 6 + バグ修正済み候補 005234a0 / RA-141 PASS 4 + バグ修正済み確定可 0052aae0 / RA-142 PASS 3 / RA-143 PASS 13 / RA-144 バグ修正済み確定可 2 / RA-145 PASS 2) = 239 unique VAs, PASS 235 + バグ修正済み 4, no overlaps.
- All 239 present exactly once, all in audit/chunks/ledger-S008.tsv, canon = src/f3staging/f3blk_00520000_o2.cpp.
- Labels: **関数がない未実装 168 / 関数あるが中身が違う 71 / 合格 0 / バグ修正済み 0** → no already-flipped rows; all 239 flip after landing + PC tests. Expected totals: 合格 11,452+235 = 11,687 / バグ修正済み 10+4 = 14.

## 0052b400 landing judgment (per brief, from S2-RA-141-STATUS.md)
- RA-141: VV-132 made NO code change for 0052b400 (part02.rs unchanged vs crate-original); the existing form was confirmed correct (RA-136's MISMATCH was wrong). BUT the vv-126/vv-132 crate has never been landed on PC — this lane lands the whole vv-132 crate (incl. part02.rs) as a new module, so 0052b400's confirmed form lands as part of that crate. → Landing required and performed as part of the vv-132 crate; flip to 合格.

## Step 2 — PC pre-state (MEASURED)
- Tree clean (0 dirty), branch integrate, HEAD integrate = feea0e7 (MG-63), main = 59327bb (MG-63), origin/main..main = 0, no cargo/rustc processes → direct landing in A:\Project\openfo3-integrate, no local-clone fallback needed.

## Step 3 — judged forms / slots (plan, file = landing unit, MG-61/63 precedent)
- vv-132/crate (RA-136 156 + RA-141 PASS 3 new + 0052b400 + バグ修正済み 0052aae0 = 161 rows) → NEW crates/fo3_script/src/vv132_520000/ (mod.rs = crate lib.rs, part01–12). Mechanical placement rewrite only: `crate::part01::Slots` → `crate::vv132_520000::part01::Slots` (11 files).
- vv-135/crate (successor of vv-131 ← vv-127; RA-137 32 + RA-140 6 + バグ修正済み 005234a0 + RA-145 2 = 41 rows) → NEW crates/fo3_script/src/vv135_520000/ (mod.rs + part01–03, no crate:: refs to rewrite; parse_c_int/parse_c_double land in vv-135 form only, namespaced inside the module — no conflict with any other form).
- vv-133/crate (successor of vv-128; RA-138 19 + RA-142 3 = 22 rows; diff vs vv-128 = exactly part01/part02/tests per RA-142) → NEW crates/fo3_script/src/vv133_520000/ (mod.rs + part01–02, rewrite `crate::part01::Colour` → `crate::vv133_520000::part01::Colour`) + tests/smoke.rs → crates/fo3_script/tests/vv133_520000_smoke.rs (`use vv128::` → `use fo3_script::vv133_520000::`).
- vv-134/crate (RA-144 バグ修正済み 2 rows) → NEW crates/fo3_script/src/vv134_520000/ (mod.rs + part01) + tests/smoke.rs → crates/fo3_script/tests/vv134_520000_smoke.rs (`use vv134::` → `use fo3_script::vv134_520000::`).
- vv-129 forms (RA-143 13 rows) → REPLACE landed files: crates/fo3_script/src/reatk_b141/{m1_axis,m2_modes,m4_misc,m5_files}.rs (m3_values/support/mod.rs unchanged in vv-129 — verified byte-equal to PC pre-forms before replacing the changed ones) + crates/fo3_script/src/functions/blk52_eval_handlers2.rs (uses crate::extract_args, resolves verbatim on PC) + NEW crates/fo3_script/tests/reatk_b141_tests.rs (vv-129 test file already imports fo3_script::reatk_b141::* — verbatim).
- Registrations: fo3_script/src/lib.rs +4 lines (pub mod vv132_520000; vv133_520000; vv134_520000; vv135_520000;) after `pub mod reatk_b141;`, built per-branch from each branch's own lib.rs (MG-61 lesson).

## Step 3 (cont.) — payload assembled + per-row slot check (MEASURED)
- Payload: 30 files (mg-64/manifest.tsv, tar SHA256 e2cbb383…): 4 new module dirs (vv132_520000 13 files, vv135_520000 4, vv133_520000 3, vv134_520000 2) + 2 smoke-test files + vv-129 replacement files (reatk_b141 m1/m2/m4/m5, functions/blk52_eval_handlers2.rs) + NEW tests/reatk_b141_tests.rs. Placement rewrites only as listed in Step 3 (crate::part01 paths, vv128::/vv134:: test imports); all other bytes verbatim from the judged crates.
- Per-row slot check: function-name presence verified in payload for 161 rows (verdicts-basis names) + 17 named checks (RA-140/141/143/144/145 functions incl. parse_c_int/parse_c_double in vv135_520000, cmd_0052c100 + out_float in blk52_eval_handlers2.rs, ForwardCallee in m5_files.rs); notes VA→part-file mapping covers all 41 vv-127-lineage rows and all 22 vv-128-lineage rows with the part file present in payload → **着地保留 0 行**.
- VM pre-test of the landed form (scratch crate mg-64/vmtest, flock + CARGO_BUILD_JOBS=2 + dedicated target, deleted after; log mg-64/vm_test_full.log): **81 passed / 0 failed** (lib 55 = vv132 26 + vv135 29; vv133 smoke 12; vv134 smoke 14 — matches the RA lanes' own counts).

## Landing (DONE, mg-64/pc_land_out.txt)
- PC pre-form check: the 5 replacement targets on PC (reatk_b141 m1/m2/m4/m5 + blk52_eval_handlers2.rs) are byte-identical (CR-stripped) to vv-129/originals, and m3/support/mod identical to vv-129 crate forms → replacement diff = exactly the audited fixes.
- Payload tar SHA256 E2CBB383… verified on PC before extraction; per-file SHA-256 of all 30 payload files verified on PC on BOTH branches before commit (script threw on any mismatch — none).
- PC commits (no push): **integrate = f57ea38**, **main = e8db0e2**. Each commit: 31 files (30 payload + fo3_script/src/lib.rs +4 registration lines, each branch's own lib.rs as base). Final state: branch integrate, tree clean.

## PC scoped tests (DONE; logs mg-64/test_integrate.log / mg-64/test_main.log fetched from PC)
- cargo = C:\Users\metal\.cargo\bin\cargo.exe direct, `cargo test --offline -p fo3_script --no-fail-fast`, FULLTEST not run.
- integrate: EXIT=0 — **251 passed / 0 failed** (lib 151 = pre 94 + vv132 26 + vv135 29 + gamma tests 2; reatk_b141_tests 74; vv133 smoke 12; vv134 smoke 14).
- main: EXIT=0 — **251 passed / 0 failed** (identical breakdown).

## Ledger reflect-111 (step2-verify-coord/ledger-reflect-111/, backup backup-before/ledger-S008.tsv.mg64-pre, change_log_mg64.tsv)
- Change: the 239 target rows only, field idx 4 only → 合格 235 / バグ修正済み 4 (005234a0, 0052aae0, 0052db10, 0052dc00). Machine-verified vs backup: exactly 239 lines changed, field idx 4 only, line count invariant.
- Raw recount MEASURED (python + independent awk, two methods agree): total 81,416 / PASS 11,452 → **11,687** (+235 exactly) / バグ修正済み 10 → **14** (+4 exactly).
- Canon file census post-flip (ledger-S008.tsv): 合格 559 / バグ修正済み 5 / 関数がない未実装 79 / 関数あるが中身が違う 40 / 現代化層 15 / 移植側にのみ存在 3 = 701 data rows. Remaining 119 unflipped rows (79+40) = the VV-130 in-progress set, untouched as required.

## STATE: DONE
- Landed 239 rows (both branches), landing-held 0, flipped 239 (reflect-111). Measured totals: 81,416 / PASS 11,687 / バグ修正済み 14.
- **Push pending: YES — main: 1 commit (e8db0e2) pending vs origin/main (measured on PC after landing: origin/main..main = 1). integrate: 1 commit (f57ea38) on top of feea0e7; integrate has no origin/integrate ref (per MG-59..63).** This lane did not push.
