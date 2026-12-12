# S2-MG-44 STATUS — merge lane: flip 2 rows of f3blk_00640000_o2.cpp (00644100 RA-81 + 00645920 RA-80)

Start: 2026-12-07 21:33 JST. Owner pre-authorization applied (standing 2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39) — no execution-risk stop encountered. No push by this lane (coordinator batches). No exe work (BL lane's job).
Test-evidence rule applied: counts only from log files actually read; command + log path stated.

## Proof chain (verified from the records, not the brief alone)
- 00644100: VV-71 (factor f32-divide) + VV-73 (π addend float-π) fixes → RA-81 PASS (S2-RA-81-STATUS.md; own test run ra-81/cargo-test.log 18/18; old-form reproduction failed only the witness test).
- 00645920: VV-71 f32 conversion → RA-80 PASS (S2-RA-80-STATUS.md; ra-80/cargo-test.log 17/17).
- RA-80/RA-81 note carried forward (not a flip blocker, per both RAs' own judgment): the port returns the f64 product through the normalize seam; canon's float return rounds at the signature boundary. Both RAs judged this a signature-boundary conversion to be applied when real signatures are restored at integration, not an element of these rows' internal computation traces. Recorded here for the parent/coordinator exactly as RA-80 and RA-81 recorded it.

## Pre-state (VM, verified) — mg-44/precheck.py, mg-44/flip-list.tsv
- Ledger raw recount (glob audit/chunks/ledger-*.tsv, verdict = field idx 4): total 81,851 / PASS 8,181 / バグ修正済み 8 — matches brief exactly.
- Both flip rows asserted: chunk ledger-G015.tsv only, canon_file = src/f3staging/f3blk_00640000_o2.cpp, live verdict non-合格 for both.
- Target-file census pre = 262 rows {合格 62, 現代化層 9, 関数あるが中身が違う 10, 関数がない未実装 181}.
- Next free reflect number: 91 (highest on disk = ledger-reflect-90) ✓
- Scratch sha256: core 33cd1ba8… ✓ (brief), tests 39820902… ✓ (brief), extra **64eee3b8…** (measured by me, as instructed). Scratch lib.rs unchanged 9910c563… (same as MG-43).
- vm-drafts/b111 pre: core 34fc2f29… / extra dd5281cb… / tests 298142d2… (all stale = MG-43 payload source forms), branch nextwave-b111-draft @ 09984ec clean.

## PC pre-state (verified, mg-44/pc_pre.ps1)
- A:\Project\openfo3-integrate @ integrate 71d4615 clean; main 03b00a8; origin/main 03b00a8; **push pending 0** ✓ (MG-43's pending commit has been pushed by the coordinator's batch, as the brief expected).
- Both trees' current nw_b111_core/extra/tests hashes == MG-43 payload CRLF hashes (95469925… / 14d74c30… / 17e6bc0a…) — the two trees carry byte-identical forms of all three files, so one payload serves both.

## vm-drafts/b111 sync (DONE)
- Copied nw_b111_core.rs / nw_b111_extra.rs / nw_b111_tests.rs from scratch; post-copy hashes == scratch (33cd1ba8… / 64eee3b8… / 39820902…). lib.rs untouched (registration done by MG-43; scratch lib.rs hash also unchanged).
- Commit on nextwave-b111-draft: **b371942** (3 files, +54/−7), tree clean.

## Machine-diff accounting (BEFORE replacement, both trees)
Normalized (LF) diff of PC current form (MG-43 payload) vs new scratch form, identical to the vm-drafts git diff, hunk by hunk:
- nw_b111_core.rs — exactly ONE hunk, inside b111_00644100_angle_degrees only: doc comment +3 lines (factor/π precision note), π addend line `3.14159265358979323846f64` → `(3.14159265358979323846f32 as f64)`, factor line `(180.0f64 / 3.14159265f64)` → `((180.0f32 / 3.14159265f32) as f64)`. Nothing else.
- nw_b111_extra.rs — exactly ONE hunk, inside b111_00645920_compare_distance only: doc +1 line, signature (f64,f64,f64)×3 → (f32,f32,f32)×3, d1/d2 lines gain the widen-to-f64 abs round-trip `((… as f64).abs()) as f32`. Nothing else.
- nw_b111_tests.rs — exactly ONE hunk: +43 lines = the 3 new regression tests (angle_644100_factor_precision_f32, angle_644100_pi_addend_is_float_pi_widened, compare_distance_645920_f32_rounding), inserted after angle_644100; zero changed/deleted lines.
- No unexplained hunk in either tree (both trees' pre-hashes were identical, and both post-transfer `git diff --stat` = 3 files +54/−7, matching the accounting exactly).

## Payload (mg-44/payload/, CRLF forms; roundtrip CRLF→LF == scratch bytes asserted per file)
- nw_b111_core.rs 021c60eb… / nw_b111_extra.rs ea5fe222… / nw_b111_tests.rs a11855b1…

## PC transfer + tests + commits (DONE)
- Transfer: scp, explicit project file paths only, options inline-quoted on every call; no key material touched. Windowless (SSH session).
- Integrate: PC Get-FileHash == payload hashes (all 3); git status = exactly the 3 expected modified files.
  - Test: `cargo test --offline -p fo3_ui` (cargo = C:\Users\metal\.cargo\bin\cargo.exe) EXIT 0. Log A:\Project\mg44_test_int.log; VM copy mg-44/mg44_test_int.utf8.log, read by me: fo3_ui lib **471 passed / 0 failed** + integration 1 + 2, doc 0. The 3 new tests ok by name (angle_644100_factor_precision_f32, angle_644100_pi_addend_is_float_pi_widened, compare_distance_645920_f32_rounding). (MG-43 integrate was 468; +3 = exactly the new tests.)
  - Commit integrate: **8951eac** (3 files, +54/−7), tree clean.
- Main: payload transferred after checkout main; Get-FileHash == payload hashes; git status/diff --stat identical to integrate's.
  - Test EXIT 0. Log A:\Project\mg44_test_main.log; VM copy mg-44/mg44_test_main.utf8.log, read by me: fo3_ui lib **241 passed / 0 failed** + 1 + 2, doc 0; same 3 new tests ok by name. (MG-43 main was 238; +3.)
  - Commit main: **1ffb875** (3 files, +54/−7). PC left on integrate @ 8951eac, clean.
- Push pending: **1** (main 1ffb875; origin/main still 03b00a8). Integrate is a local-only branch. NOT pushed by this lane.

## Ledger reflect-91 (step2-verify-coord/ledger-reflect-91/)
- Script mg-44/reflect.py (copy in the reflect dir); backup backup-before/ledger-G015.tsv.mg44-pre; change_log_mg44.tsv (2 rows).
- Pre-flip asserts re-run inside the script: every row's live verdict non-合格, == flip-list value, canon_file match, chunk match.
- Machine diff vs backup = exactly the 2 rows, field idx 4 only, all → 合格.
- Raw recount post: PASS 8,181 → **8,183 (+2 exactly)**; バグ修正済み 8 unchanged; total 81,851 unchanged.
- Per-file census post: f3blk_00640000_o2.cpp = 262 rows {合格 64, 現代化層 9, 関数あるが中身が違う 10, 関数がない未実装 179} → file NOT complete; standing completed-file count stays **118** (raw all-合格/現代化層 file count 560, unchanged method note as MG-42/MG-43).

## (a)/(b) preliminary observation (formal judgment = BL lane)
- (a) indication: on the PC integrate tree, `git grep -l 'nw_b111' -- crates/` returns only crates/fo3_ui/src/lib.rs (registration) and the module's own nw_b111_tests.rs — no live call path from the int6 game body into these modules yet; unchanged situation from MG-43. Recorded as preliminary observation only; (b) determination belongs to the build lane.

## Bottom line
2 rows of f3blk_00640000_o2.cpp (00644100, 00645920) integrated on both PC trees (integrate 8951eac / main 1ffb875, fo3_ui tests green on both: 471 and 241 passed, 0 failed, incl. all 3 new regression tests), flipped in ledger reflect-91, PASS 8,183, target-file census 合格 64, completed files unchanged at 118. vm-drafts/b111 synced at b371942. Push pending 1 (coordinator's batch). No deviations from the brief's pre-state figures. DONE 2026-12-07 ~21:4x JST.
