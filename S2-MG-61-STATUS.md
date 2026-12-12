# S2-MG-61 STATUS — merge lane: land PASS-confirmed 294 rows of f3blk_00660000_o2.cpp (RA-129 223 + RA-130 47 + RA-132 8 + RA-133 16) + ledger flip (reflect-108)

- Started: 2026-12-08 06:40 JST (brief). Predecessors: VV-120 (primary audit), RA-129 (PASS 223 / MISMATCH 16 of VV-120 forms), VV-121 (impl 55 rows), RA-130 (PASS 47 / MISMATCH 8), VV-123 (fix of the 8), RA-132 (PASS 8), VV-124 (fix of RA-129's 16), RA-133 (PASS 16). MG-60 (reflect-107) was the latest ledger-reflect at start — verified by directory listing (dirs go up to ledger-reflect-107) → this lane uses ledger-reflect-108.
- Owner standing pre-authorization 2026-11-26 applies. No push by this lane. No exe. FULLTEST not run (owner stop order). No schtasks used. All PC work windowless via ssh-pc.sh / direct cargo.exe. scp used inline-quoted options with explicit project file paths only.

## Step 1 — current ledger labels of the 294 rows (MEASURED at start, mg-61/step1_labels.tsv, mg-61/all294.txt)
- Target set = RA-129 PASS 223 + RA-130 PASS 47 + RA-132 PASS 8 + RA-133 PASS 16 = 294 unique VAs (no overlap between groups, verified by sort/uniq).
- All 294 present exactly once in audit/chunks/ledger-G016.tsv, canon = src/f3staging/f3blk_00660000_o2.cpp.
- Labels: **関数がない未実装 294 / 合格 0** → no MG-58-style already-arrived case; all 294 flipped after landing + PC tests.

## Step 2 — PC pre-state (MEASURED)
- Tree clean, branch integrate, HEAD integrate = 29a465b (MG-60), main = 7c4e778-lineage with origin/main..main = 0 at start, no cargo/rustc processes → direct landing in A:\Project\openfo3-integrate, no local-clone fallback needed.

## Step 3 — receiving slots (受け皿) and judged-form determination
- Judged forms per row group (mg-61/va_map.tsv): RA-129 rows → vm-drafts forms (b122 fo3_ui 13 modules / wv-b14 m01–m16 / reatk-r5 2 files / wv-d wvd3_cg・cl・cn); RA-133 rows → vv-124 fixed forms; RA-130 47 rows → vv-121 forms; RA-132 8 rows → vv-123 fixed forms.
- vv-124's trees (b122 / wv-b14 / wv-d) are byte-identical to the vm-drafts originals EXCEPT exactly the 10 files containing the 16 fixed functions (registration.rs, m01/m09/m11/m13/m15/m16.rs, wvd3_cf/r/s.rs — cmp-verified on VM), so the vv-124 file versions are the judged form for every row in those files (RA-129 PASS rows unchanged inside them, RA-133 rows fixed). Payload sourced from vv-124 trees for b122/wv-b14/wv-d.
- vv-123/impl is vv-121/impl + fixes confined to the 8 RA-130 MISMATCH functions (diff-vs-vv121.patch touches array_ops/lib/menus/misc/nav only); the 47 RA-130 PASS functions are byte-identical between vv-121 and vv-123. Payload therefore lands the vv-123 crate form once, covering all 55 VV-121系 rows in their judged forms.
- Slots (file = landing unit, MG-59 precedent; lib.rs registration minimal):
  - crates/fo3_ui/src/ top level (same pattern as the already-landed b122 modules barter.rs etc.): array_ops, delegation, filter_list, list_destroy, navigation, registration, reindex, scroll, select_scroll, selection, small_ops, sort_array, tile_state (13 files; their only cross-ref is `crate::tile_state`, which resolves verbatim at crate root — zero path rewrite).
  - crates/fo3_ui/src/wv_b14/ (mod.rs + m01–m16, 17 files) + `pub mod wv_b14;`.
  - crates/fo3_ui/src/vv123_660000/ (mod.rs = vv-123 lib.rs + lists/array_ops/nav/sliders/misc/menus, 7 files) + `pub mod vv123_660000;`.
  - crates/fo3_gamebryo_core/src/ top level: wvd3_cf, wvd3_cg, wvd3_cl, wvd3_cn, wvd3_r, wvd3_s (their dependency `crate::wvd_model` already landed on PC and is byte-identical to the draft's modulo CRLF — verified by SHA-256 after CR strip: 980E66BB…) + reatk_r5_blk0066, reatk_r5_blk0066b (8 files, registered after `pub mod wvd3_d;`).
  - Registration lines added: fo3_ui lib.rs +15 (13 b122 + wv_b14 + vv123_660000, after `pub mod token_reader;`), fo3_gamebryo_core lib.rs +8.
- Per-row slot check: every target row's function (incl. family forms 〜系 / Type::name) is present in the payload (mg-61/manifest.tsv, 45 files) → **着地保留 0 行**.
- VV-124 signature changes (11 items, vv-124/FIXES.md): caller follow-up checked by grep over all three draft trees — the changed functions (destruct_clear_field, fill_notes_tab, update_world_map, racesex_key, face_morph, book_playback_update, book_menu_action, rebuild_options, repair_blocked, und_668e80, und_669d30, und_676b70) have NO callers outside their defining files and their own tests, in either the drafts or the PC tree (the functions were not previously landed). No follow-up needed; nothing held back for this reason.
- VM pre-check: payload assembled as two scratch crates in landed module form, tested under flock + CARGO_BUILD_JOBS=2 + dedicated target dirs: ui 31 passed / 0 failed, gb 7 passed / 0 failed (= all 38 #[test] in payload; mg-61/vm_test.log). Scratch targets deleted after.

## Landing (DONE, mg-61/pc_land_out.txt)
- Payload tar SHA256 55961E5D… verified on PC before extraction; per-file SHA-256 of all 45 payload files verified on PC on BOTH branches before commit (script threw on any mismatch — none).
- PC commits (no push): **integrate = 558e247**, **main = 6d854ba** (see fix note below). Each commit: 47 files, 11,995 insertions, lib.rs diffs +15 (fo3_ui) / +8 (fo3_gamebryo_core) only. Final state: branch integrate, tree clean.

## Fix note — main lib.rs base divergence (found by PC test, fixed same lane)
- First main commit (bbd4a31) mistakenly reused integrate's lib.rs files as the edit base for main. Main's lib.rs files legitimately differ (main lacks the integrate-only declarations exit_cleanup_thunks / menu_dtors_extra / tes_small_form_dtors / misc_single_dtors / magic_dtors / combat_package_dtors), so main failed to compile with E0583 file-not-found for those 6 modules (mg-61/mg61_test_main_utf8.log). The payload files themselves were unaffected.
- Fix: rebuilt main's lib.rs edits from main's own pre-landing lib.rs (git show HEAD~1:…, LF blobs) with only the same registration insertions, and amended the main commit → **main = 6d854ba** (47 files, lib.rs +15/+8, verified by git show --stat). Main retest green (below). Integrate was never affected (its lib.rs was the true base there).

## PC scoped tests (DONE; full logs mg-61/mg61_test_integrate.log / mg61_test_main2.log fetched from PC)
- cargo = C:\Users\metal\.cargo\bin\cargo.exe direct, `cargo test --offline -p fo3_ui -p fo3_gamebryo_core --no-fail-fast`, FULLTEST not run.
- integrate: EXIT=0 — **3,144 passed / 0 failed**.
- main: EXIT=0 — **2,744 passed / 0 failed** (total differs from integrate because main is behind integrate by earlier landings; both include the payload's 38 tests). No environment-dependent failures encountered in scope.

## Ledger reflect-108 (step2-verify-coord/ledger-reflect-108/, script reflect_mg61.py, backup backup-before/ledger-G016.tsv.mg61-pre)
- Change: the 294 target rows only, field idx 4 only → 「合格」 (all 294 from 関数がない未実装). Machine-verified vs backup: exactly 294 lines changed, field idx 4 only, line count invariant (395 split lines in ledger-G016.tsv).
- change_log_mg61.tsv records all 294 rows with per-group source chains (RA-129 / RA-130 / RA-132 / RA-133).
- Raw recount MEASURED (script + independent awk, two methods agree): total 81,416 / PASS 10,914 → **11,208** (+294 exactly) / バグ修正済み 9 unchanged.
- Canon file census post-flip (ledger-G016.tsv): 合格 317 / 関数がない未実装 64 / 現代化層 3 / 移植側にのみ存在 6 / データ差異 3 = 393 data rows.

## STATE: DONE
- Landed 294 rows (both branches), landing-held 0, flipped 294 (reflect-108). Measured totals: 81,416 / PASS 11,208 / バグ修正済み 9.
- **Push pending: YES — main: 1 commit (6d854ba) pending vs origin/main (measured on PC after landing: origin/main..main = 1). integrate: 1 commit (558e247) on top of 29a465b; integrate has no origin/integrate ref (per MG-59/60).** This lane did not push.
- Note for coordinator: the amended main commit 6d854ba replaces the initially reported bbd4a31 (never pushed, amend only rewrote the two lib.rs files to main-based registrations; payload files identical).
