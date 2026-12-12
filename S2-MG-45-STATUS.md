# S2-MG-45 STATUS — merge lane: flip 430 rows of f3blk_00540000_o2.cpp (RA-82 407 + RA-83 non-cparent 22 + RA-84 1)

Start: 2026-12-07 21:46 JST. Owner pre-authorization applied (standing 2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39) — no execution-risk stop encountered. No push by this lane. No exe work.
Test-evidence rule: no PC test has run yet (see BLOCKER); no test counts are claimed anywhere in this file.

## STATE: BLOCKED on PC connectivity (2026-12-07 ~21:5x JST) — VM-side work complete, PC steps not started

- 4 connection attempts via ~/workspace/horizon-pc-setup/ssh-pc.sh between ~21:47 and ~21:58 JST all failed identically: `proxy closed connection / Connection closed by UNKNOWN port 65535` (the Tailscale tunnel proxy closes immediately; the PC side never answers). The PC pre-state (integrate 8951eac / main 1ffb875 / push pending 0) is therefore NOT yet verified by this lane — those figures are the brief's, unverified.
- Resume point: run mg-45/pc_pre.ps1 on the PC, then follow the "Remaining steps" section below. Everything VM-side (precheck, flip list, clone syncs, payload) is done and verified; do NOT redo it, only re-verify hashes if time has passed.

## Pre-state (VM, verified) — mg-45/precheck.py, mg-45/flip-list.tsv

- Ledger raw recount (glob audit/chunks/ledger-*.tsv, verdict = field idx 4, standing MG-43/44 method incl. the 435 chunk header lines): total 81,851 / PASS 8,183 / バグ修正済み 8 — matches brief exactly.
- Flip list = 430 rows, built mechanically with proof source per row in mg-45/flip-list.tsv:
  - RA-82 PASS 407 (ra-82/verdicts.tsv, wv-b07).
  - RA-83 PASS non-cparent 22 (ra-83/judgments.tsv: adep2 14 + reatk-b1 7 + reatk-a2 1; the 38 cparent PASS rows excluded per brief — no PC receiving slot, placement undecided; their code was NOT transported).
  - RA-84 PASS 1 (0055ac50, reatk-b1).
- All 430 rows asserted inside the script: chunk = ledger-S009.tsv only (matches brief), canon_file = src/f3staging/f3blk_00540000_o2.cpp, live verdict non-合格 for every row.
- Target-file census pre = 602 rows {合格 43, 現代化層 50, 関数あるが中身が違う 3, 関数がない未実装 506} — matches brief (43 → 473 expected post-flip).
- Next free reflect number: 92 (highest on disk = ledger-reflect-91) ✓
- Non-flip landing rows (code lands, rows NOT flipped, re-audit pending — MG-40 007d6300 treatment): RA-82 MISMATCH 18 (wv-b07 modules) + VV-74-fixed adep2/reatk rows among the transported code (adep2 005552e0; reatk-b1 00554dc0, 0055dbc0, 00550950, 0055a790, 00555db0, 00559110, 0055b110, 0055b750). VV-74's 4 cparent fixes were NOT transported (cparent excluded).

## Clone syncs (DONE, VM) — scratch → vm-drafts clones, machine-diff accounted BEFORE copying

- **wv-b07**: NO sync needed. All 55 payload files (common.rs, m01–m52, tests.rs) in step2-scratch-wv-b07/crate/src are byte-identical to vm-drafts/wv-b07/crates/fo3_gamebryo_core/src/wv_b07/. Only difference anywhere: scratch lib.rs vs clone wv_b07/mod.rs = the known registration form (clone adds a 3-line doc header, moves the `#[cfg(test)] mod tests;` block) — placement form, not content. Clone stays at 544c487, clean.
- **adep2**: diff scratch vs clone = exactly the VV-74 005552e0 fix (predicate_users.rs: doc 3 lines + the two lookup lines 0x10→0x0F / 0x0F→0x10) + VV-74's corrected test assertions (2 lines in trace_tests.rs) + the known 3 use-line crate-name rewrite in the clone's tests form. Synced (predicate_users.rs copied; tests regenerated from scratch with adep2_scratch:: → fo3_esm:: rewrite). Commit on vm-drafts/adep2: **bb0c480** (2 files, +7/−6), tree clean.
- **reatk-b1**: diff scratch vs clone confined to exactly the 8 files VV-74 lists as changed (g1a, g1b, g1f, g1g, g1h, g1i, tests, tests2); every hunk read and matched to its VV-74 fix spec (g1a 00554dc0 ai-call gate; g1b 0055dbc0 item_index u8 wrap + consumed=item; g1f 0055a790 selected-template reset + 00550950 creature fallback kind; g1g 0055b110 f32 hair-colour compare + 0055b750 integer sex-byte compare; g1h 00559110 eye_swap last-match-wins + hide fall-through; g1i 00555db0 prior_allowed input; tests = vv74_* additions + the one corrected assertion). No unexplained hunk. Synced and committed on vm-drafts/reatk-b1-540000: **dd14744** (8 files, +296/−33), tree clean.
- **reatk-a2**: NO sync needed. scratch explicit_callees.rs byte-identical to vm-drafts/reatk-a2 clone; tests differ only by the single crate-name use line (clone placement form). Clone stays at d4fd99b, clean.

## Placement decisions (from the records, per brief)

- wv-b07 → crates/fo3_gamebryo_core/src/wv_b07/ {common, m01–m52, tests}.rs + mod.rs (clone's committed layout); registration in fo3_gamebryo_core lib.rs = clone form: `pub mod wv_b07;` + the #[doc(hidden)] pub use re-export block for common/m01,m02,m03,m04,m05,m06,m07,m09,m10,m12,m13,m14,m18,m23,m30,m39.
- adep2 → crates/fo3_esm/src/ as **adep_chunk_loaders_a.rs / adep_chunk_loaders_b.rs / adep_predicate_users.rs** (brief + PLACEMENT.md suggested names), registered in fo3_esm lib.rs; tests at crates/fo3_esm/tests/adep2_trace_tests.rs. Two mechanical rewrites required by the rename and documented here: (1) chunk_loaders_b's single use line `crate::chunk_loaders_a::` → `crate::adep_chunk_loaders_a::`; (2) the tests' 3 use lines → `fo3_esm::adep_*`. Everything else byte-identical to scratch.
- reatk-b1 → crates/fo3_gamebryo_core/src/ {common, g1a–g1k}.rs + tests_reatk_b1_540000.rs + tests2_reatk_b1_540000.rs (clone's committed FIN layout, multi-crate PLACEMENT split consolidated to fo3_gamebryo_core per the FIN commit record); registration = clone form (pub mod common; g1a..g1k; two #[cfg(test)] test mods).
- reatk-a2 → crates/fo3_esm/src/explicit_callees.rs + crates/fo3_esm/tests/explicit_callees_trace_tests.rs; registration `pub mod explicit_callees;` (clone form).
- UNVERIFIED until PC access returns: whether the PC trees already contain any of these paths (notably fo3_gamebryo_core/src/common.rs, g1*.rs, fo3_esm/src/explicit_callees.rs) or any of the lib.rs registrations. mg-45/pc_pre.ps1 checks exactly this (file listings + hashes on both branches). If a path already exists on PC with different content, STOP and report — do not overwrite or invent an alternate placement.

## Payload (BUILT, VM) — mg-45/build_payload.py, mg-45/payload/

- 75 new files, CRLF-converted from the synced clone/scratch forms; per-file roundtrip CRLF→LF == source bytes asserted in the builder; sha256 (LF source + CRLF payload) printed per file in the builder output (rerun prints them again).
- lib.rs payloads NOT yet built: they must be built from each PC tree's own current lib.rs bytes (byte-preserving prefix + missing registrations only), per tree, after pc_pre verification (MG-43 found integrate/main lib.rs differ — expect the same class of difference here, for both fo3_gamebryo_core and fo3_esm).

## Remaining steps (resume checklist)

1. PC pre-state via mg-45/pc_pre.ps1 (already written; scp to A:\Project\mg45_pc_pre.ps1 — the first scp attempt failed with the same proxy error, so re-send it): verify integrate 8951eac / main 1ffb875 / pending 0 / clean, and the payload-path existence checks above.
2. Machine-diff accounting vs PC current forms for both lib.rs files (both trees); build per-tree lib.rs payloads (strict byte prefix + only the missing registration lines, forms taken from the clones as listed above).
3. Transfer all payload files (scp, explicit project paths only, options inline-quoted every call, no key material), PC Get-FileHash == payload hashes, git status == expected set only.
4. PC scoped tests, both trees: `cargo test --offline -p fo3_gamebryo_core` and `-p fo3_esm` (cargo = C:\Users\metal\.cargo\bin\cargo.exe), logs A:\Project\mg45_test_*.log, copies under mg-45/, counts only from logs actually read. FULLTEST stays stopped per owner order.
5. PC commits on integrate and main; no push; record push-pending count.
6. Ledger reflect-92 (step2-verify-coord/ledger-reflect-92/): pre-flip asserts (live verdict non-合格, == flip-list, canon_file + S009 chunk match), machine diff = exactly the 430 rows, field idx 4 only, all → 合格; raw recount must show PASS 8,183 → 8,613 (+430 exactly) — if it deviates, stop and report; do not treat 8,613 as official before measuring.
7. Post census: target file 合格 43 → 473 of 602 expected; file not complete, completed-file count stays 118. Record (a)/(b) preliminary observations for the BL lane.
8. Update this file with all evidence (hashes, log paths, commit IDs, recount) and report DONE.

## Bottom line (as of the blocker)

VM-side preparation for the 430-row flip is complete and verified: flip list with proof sources (mg-45/flip-list.tsv), ledger pre-state exactly as briefed (81,851 / 8,183 / 8; S009; census 602 / 合格 43; reflect next 92), clones synced (adep2 bb0c480, reatk-b1 dd14744; wv-b07 and reatk-a2 already in sync), 75-file CRLF payload built with roundtrip proofs. **No PC transfer, no PC test, no PC commit, and NO ledger flip has happened** — the PC is unreachable through the Tailscale proxy (4 failed attempts, ~21:47–21:58 JST). PASS count remains 8,183. Resume from the checklist above once PC connectivity returns.

---

## RESUMED AND COMPLETED — MG-45F, 2026-12-07 22:42–23:2x JST (PC connectivity restored)

State: DONE. All resume-checklist steps executed in order. No push by this lane. No exe work. FULLTEST not run (owner stop order respected).

### Payload re-verification (VM, before PC work)
- Payload on disk = 75 files; every file CRLF-roundtrip-verified, and every file's LF form byte-compared against its designated source form (wv-b07/reatk-b1/reatk-a2 clone forms, adep2 scratch + documented renames): MISMATCHES: none. Full CRLF sha256 manifest: mg-45/payload-sha256.txt; per-tree manifests mg-45/payload-int-manifest.tsv / payload-main-manifest.tsv (77 rows each incl. lib.rs).
- NOTE (not a redo): re-running build_payload.py now fails its scratch==clone assert for wv-b07 — scratch step2-scratch-wv-b07/crate/src was modified at 21:54 JST (16 files: m01,m02,m08,m12,m14,m15,m17,m20,m23,m28,m32,m42,m44,m45,m49,tests) AFTER the payload freeze, while this lane was blocked. The payload corresponds to the committed clone forms (wv-b07 544c487), which are what this lane was briefed to land. See preliminary observation (b) below.

### Step 1 — PC pre-state (mg-45/pc_pre.ps1, output mg-45/pc_pre_out.txt) — matches brief exactly
- integrate HEAD = 8951eac (MG-44 landing), branch integrate, clean. main = 1ffb87562ffa0c9ef511fde189b57aa65a0a77f1 = origin/main, PENDING = 0.
- No payload path exists on either tree: wv_b07 dir absent (both), fo3_esm chunk_loaders_a/b, predicate_users, explicit_callees absent (both), fo3_gamebryo_core common.rs absent (both), no g1*.rs / adep_*.rs / tests_reatk* in the src listings. No same-name/different-content case — no stop condition hit.
- lib.rs pre hashes: GBC integrate FBEFD763… / main 0FB3ACC7… (trees differ); ESM both EA05E456… (identical). Fetched copies in mg-45/pc-int/ and mg-45/pc-main/, sha256 re-verified equal to the pc_pre hashes.

### Step 2 — lib.rs machine-diff accounting + per-tree payloads (mg-45/build_lib_payloads.py)
- Neither lib.rs (either crate, either tree) contained ANY MG-45 registration — all are missing-only additions. integrate vs main GBC lib.rs differ by one pre-existing block (menu_dtors_extra / tes_small_form_dtors / misc_single_dtors / magic_dtors / combat_package_dtors present only on integrate); ESM lib.rs byte-identical across trees.
- Payloads = PC bytes as strict byte prefix (asserted in the builder) + appended registration lines only, CRLF: GBC +49 lines (reatk `pub mod common; g1a..g1k;` + 2 cfg(test) test mods, clone form; wv_b07 `pub mod wv_b07;` + 16 #[doc(hidden)] re-exports m01,m02,m03,m04,m05,m06,m07,m09,m10,m12,m13,m14,m18,m23,m30,m39, clone form), ESM +4 lines (adep_chunk_loaders_a/b, adep_predicate_users, explicit_callees).
- ONE documented deviation from the literal clone form: the wv-b07 clone's `pub use wv_b07::common;` root re-export was NOT appended. Reason (mechanical, verified from sources): reatk-b1's `pub mod common;` binds the same root name in the same lib.rs — both together are a duplicate-binding compile error. wv-b07 modules use `crate::common::*` for exactly `Trace` (Vec<String>) and `ev`, which reatk-b1's common.rs defines identically (it is a strict superset); wv_b07/common.rs itself landed and is registered inside wv_b07/mod.rs. Both crates' scoped tests pass with this form (step 4).
- Payload trees: mg-45/payload-int/ and mg-45/payload-main/, 77 files each; the only int-vs-main difference is GBC lib.rs (mirrors the PC tree difference).

### Step 3 — Transfer (tar archives mg45_payload_int.tar / mg45_payload_main.tar, scp with inline-quoted options, explicit project paths only)
- PC-side Get-FileHash verification (mg-45/pc_verify.ps1 against the manifests): integrate VERIFY-BAD=0, main VERIFY-BAD=0 (mg-45/pc_verify_int_out.txt, pc_verify_main_out.txt).
- git status on both trees after extraction = exactly the expected set: M fo3_esm/src/lib.rs, M fo3_gamebryo_core/src/lib.rs, + 75 new files (incl. wv_b07/ dir). Nothing else.

### Step 4 — PC scoped tests (cargo = C:\Users\metal\.cargo\bin\cargo.exe, direct; logs on PC A:\Project\mg45_test_*.log, copies in mg-45/)
- integrate (mg45_run_test_int.ps1): fo3_gamebryo_core EXIT=0 — 1,547 passed / 0 failed (5 result lines, mg-45/mg45_test_int_gbc.utf8.log); fo3_esm EXIT=0 — 441 passed / 0 failed (12 result lines, mg-45/mg45_test_int_esm.utf8.log).
- main (mg45_run_test_main.ps1): fo3_gamebryo_core EXIT=0 — 1,377 passed / 0 failed (mg-45/mg45_test_main_gbc.utf8.log); fo3_esm EXIT=0 — 441 passed / 0 failed (mg-45/mg45_test_main_esm.utf8.log). (GBC totals differ int vs main because the trees themselves differ pre-MG-45; ESM identical.)

### Step 5 — PC commits (no push)
- integrate: **2539381** — 77 files changed, 16,244 insertions(+), tree clean after.
- main: **1805600** (1805600342d3e7941e1d3929be02f7675bcf0683) — 77 files changed, 16,244 insertions(+).
- Push pending after this lane: main = 1 (this lane's commit; origin/main still 1ffb875). integrate has no origin/integrate ref (rev-list vs origin failed with unknown revision) — integrate pending is not countable against a remote; coordinator's batch push handles both as before.

### Step 6 — Ledger reflect-92 (step2-verify-coord/ledger-reflect-92/, script mg-45/reflect.py, backup-before/ledger-S009.tsv.mg45-pre)
- Pre-flip asserts all passed inside the script (every flip VA found once, live verdict == flip-list value and non-合格, canon_file == src/f3staging/f3blk_00540000_o2.cpp, chunk == ledger-S009.tsv).
- Machine diff vs backup = exactly the 430 flip rows, field idx 4 only, all → 合格 (script-asserted, changed == flip set).
- Raw recount MEASURED: total 81,851 / PASS **8,613** / バグ修正済み 8 — i.e. 8,183 → 8,613, +430 exactly. change_log_mg45.tsv written with per-row proof + PC commit IDs.

### Step 7 — Post census (from the same recount)
- Target file src/f3staging/f3blk_00540000_o2.cpp: 602 rows {合格 473, 関数がない未実装 78, 現代化層 50, 関数あるが中身が違う 1} — 合格 43 → 473 as expected. File NOT complete; completed-file count stays 118.
- Preliminary observations for the BL lane: (a) the lib.rs `common` binding resolution in step 2 — if a future lane adds another root `common` consumer, the single root common is reatk-b1's superset form; (b) the wv-b07 scratch tree carries post-freeze edits (16 files, 21:54 JST, e.g. m01's new part_present gate) that are NOT in the landed clone/payload forms and NOT in any commit — they presumably belong to the pending re-audit of the RA-82 MISMATCH 18 rows and need their own sync/verification lane so they are not lost; (c) non-flip landing rows unchanged from the pre-state note: RA-82 MISMATCH 18 (wv-b07 modules) + VV-74-fixed adep2/reatk rows landed without flips, re-audit pending.

## Bottom line (MG-45F)

The 430-row flip is landed and flipped: PC integrate 2539381 / PC main 1805600 (77 files, +16,244 each; scoped tests green on both trees, both crates, logs in mg-45/), ledger reflect-92 applied with measured recount PASS 8,183 → **8,613** (+430), target-file census 合格 43 → 473 of 602 (file not complete, completed files stay 118). Push pending: main 1 commit (coordinator batch push); no push and no exe update by this lane.
