# S2-MG-55 STATUS — merge lane: land + flip 153 rows of f3blk_00640000_o2.cpp
Started: 2026-12-08 04:51 JST (brief). Predecessors MG-53 (PASS 10,698 total incl. special 9; PC integrate=1f57f0f, main=71aef8a, pushed) / MG-54 DONE. Owner standing pre-authorization 2026-11-26 applies. No push by this lane. No exe. FULLTEST not run (owner stop order). Ledger reflect = reflect-102 (verified: existing dirs go up to ledger-reflect-101).

## Flip set (verified from verdicts.tsv files, MEASURED, mg-55/flip-list.json)
- RA-120 PASS 105 + 条件付きPASS 9 (VV-112 impl, vv112_640000 crate)
- RA-121 PASS 21 + 条件付きPASS 7 (VV-113 fixes + 4 new impls, same crate)
- RA-122 PASS 2 + 条件付きPASS 3 (VV-111 primary fixes: BASE fo3_ui hacking/lockpick + p12hud)
- RA-123 PASS 1 (VV-114 fix of 0065e9f0, vv112 crate m5.rs)
- RA-124 PASS 4 + 条件付きPASS 1 (VV-115 fixes: BASE + p12hud)
- Union = 153 exactly, no overlaps; conditional PASS = 20 rows (listed in flip-list.json).
- Excluded: holds (VV-112/VV-113 hold rows), MISMATCH rows — NOT flipped.

## Landing-hold rows (no slot on PC tree, cparent precedent — NOT flipped)
- 00648500 (条件付きPASS, RA-122): judged form lives only in p12hud-src crates/fo3_viewer/src/hud/state.rs (MessageQueue::push_message). PC fo3_viewer has NO hud/state.rs (hud = crosshair/mod/overlay/pipeline/types/video only) and git grep for MessageQueue/push_message/compass over PC fo3_viewer = no matches. No landing slot.
- 0064bfd0 (条件付きPASS, RA-124): judged form lives only in p12hud-src hud/state.rs + hud/markers.rs. PC has neither file. No landing slot.
- => Effective flip set = 151 rows. Expected raw recount: PASS 10,698 -> 10,849 (+151), バグ修正済み 9 unchanged, total 81,416.

## Judged forms / landing sources (VM, measured)
- vv112 crate (~/workspace/openfallout3/vv-112/crate, git-external, no deps): src/{lib,common,m1..m6,tests1..7}.rs = VV-112 impl + VV-113 fixes + VV-114 fix (final audited form). Comment audit: grep FUN_/DAT_/Cls_ over src = 0 hits (VV-113/VV-114 already removed, incl. m4.rs:605 for conditional row 00656640).
  Landing: crates/fo3_ui/src/vv112_640000/ as module dir (VV-101 precedent), mod.rs = crate lib.rs, mechanical placement rewrite crate:: -> crate::vv112_640000:: in all files.
- BASE clone @c4c11eb (VV-115 HEAD; VV-111 = 4fc54a7; base 7e54659): crates/fo3_ui/src/hacking.rs, lockpick.rs, tests/golden_formulas.tsv, tests/golden_gen.py, crates/fo3_viewer/src/ui/lockpick.rs (0065c280 caller defaults).
  PC pre-forms MEASURED equal to BASE 7e54659 forms on BOTH trees (hacking 9567dd0, lockpick aff476a, golden tsv 57853a3, gen.py 84501e7, golden_formulas.rs 57d50e4, ui/lockpick 90c9876). fo3_ui lib.rs differs per tree -> re-export block edits + vv112 registration applied to fetched PC copies.
- Pre-landing cleanup: golden_gen.py docstrings carry 14 FUN_ references (pre-existing + VV-added) -> replaced with descriptive address references in the landing copy only (docstring-only; verified by regenerating the TSV byte-identically).

## PC pre-state (MEASURED, mg-55/pc_pre*.txt, pc_hash*.txt)
- integrate = 1f57f0f, main = 71aef8a = origin/main, pending 0, tree clean, branch integrate. No other lane using the tree at start.

## VM merged-tree test (DONE)
- mg-55/merged = BASE @c4c11eb + vv112 module + registration (flock/JOBS=2/1.99.1, mg-55/vm_merged_test.log): cargo test --offline -p fo3_ui exit 0 — 514 + 1 + 2 passed / 0 failed. Merged tree and target deleted after.

## Transfer + PC scoped tests + commits (DONE)
- Payload: 21 files/tree (15 vv112_640000 module files incl. mod.rs, hacking.rs, lockpick.rs, fo3_ui lib.rs per-tree patched copy, golden_formulas.tsv, golden_gen.py cleaned copy, fo3_viewer ui/lockpick.rs). VERIFY int files=21 BAD=0, main files=21 BAD=0; git status after extraction on each tree = exactly those 21 paths.
- Incident (self-inflicted, recovered same run): the main-payload extraction first ran while the tree was still on the dirty integrate checkout (checkout aborted), so main's lib.rs briefly overwrote integrate's. Detected immediately from the script output; integrate's lib.rs was restored from payload-int.tar and hash-verified against manifest-int before the integrate commit. No other file differs between the two payloads.
- PC scoped tests (cargo = C:\Users\metal\.cargo\bin\cargo.exe direct; FULLTEST not run):
  - integrate: fo3_ui lib 537 + suites 17+14+9+2+1 all passed; fo3_viewer 56+1 passed, EXITVIEWER=0. fo3_ui EXIT=101 solely from the golden_real_data residual below.
  - main: fo3_ui lib 307 + same suites; fo3_viewer 56+1 passed, EXITVIEWER=0. Same single residual.
- PC commits (no push): integrate = 5bf0534, main = e1b1970 (21 files each, staged by explicit manifest paths only). Final state: branch integrate, clean, push pending = 1 commit on main.

## RESIDUAL (1 test, both trees): golden_real_data::dictionary_census_matches_golden fails on PC only (real GOTY data present; on VM it skips)
- Measured with an independent probe (mg-55/dictprobe.py on PC): the real menus\falloutdict.txt inside Fallout - Misc.bsa is a single 36,377-byte line with ZERO LF/CR/NUL bytes — a whitespace token stream of 4,710 tokens ("STORY SYNOPSIS THE PLAYER CHARACTER ..."). The VV-111 canon form of parse_dictionary (line-based, RA-122 conditional PASS for 00640d70) therefore returns exactly 1 entry (left=1, right=4710), while the Phase-11c golden (golden_dict.tsv, generated by golden_gen.py's independent reader using text.split()) expects 4,710.
- Disposition (MG-54 precedent): the judged form was landed as audited; this lane did NOT regenerate the golden from the implementation (self-referential) and did NOT alter the audited parse_dictionary. Follow-up needed (VV/RA lane): independently determine, from canon FUN_00640d70's own file-loading path, whether the dictionary tokenization is whitespace-based; if so, the parse_dictionary model form (not the golden) is what must change, and 00640d70's conditional PASS basis should be re-examined. All other suites green on both trees.

## Ledger reflect-102 (step2-verify-coord/ledger-reflect-102/, script mg-55/reflect.py, backup backup-before/ledger-G015.tsv.mg55-pre)
- Scope: all 151 flipped rows are in the single chunk ledger-G015.tsv, canon src/f3staging/f3blk_00640000_o2.cpp. Pre-flip asserts passed (each VA once in whole ledger, canon match, none already 合格).
- Machine diff vs backup (independently re-verified after the flip): exactly the 151 flip rows, field idx 4 only, all -> 合格; line count invariant (271 lines).
- Raw recount MEASURED: total 81,416 data rows / PASS 10,698 -> 10,849 (+151 exactly) / バグ修正済み 9 unchanged.
- Post census of canon file: 215 合格 / 36 関数がない未実装 (the VV-112/VV-113 hold rows, untouched) / 2 関数あるが中身が違う (= the 2 landing-held rows 00648500 / 0064bfd0, untouched) / 9 現代化層 = 262. Completed-file census unchanged: 593/1,747 loose, 143/1,747 strict.
- change_log_mg55.tsv records the VA set with RA sources; the 18 landed conditional-PASS rows carry the seam note （値の一致が未証明な seam 供給を含む）; the 2 landing-held rows are recorded with reasons.

## STATE: DONE
- 151 rows flipped (reflect-102), judged forms landed on both PC trees, PC integrate = 5bf0534, main = e1b1970, push pending = 1 commit (coordinator batches; this lane did not push). No exe work.
- 着地保留 (2 rows, NOT flipped): 00648500 (RA-122 条件付きPASS; judged form only in p12hud hud/state.rs, no PC slot) / 0064bfd0 (RA-124 条件付きPASS; judged form only in p12hud hud/state.rs + hud/markers.rs, no PC slot). Both need a future landing decision (port the p12hud hud forms into the PC viewer's hud structure, or a dedicated slot) before they can flip.
- Residual for follow-up lane: dictionary tokenization vs real falloutdict.txt format (see RESIDUAL above) — affects parse_dictionary / 00640d70 conditional-PASS basis and golden_dict.tsv.
