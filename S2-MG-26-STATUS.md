# S2-MG-26 STATUS — merge lane: bsstrippsysdata.cpp final row 00ac5c50 (ledger-G072)

Date: 2026-12-07 18:44– JST
File: src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp (ledger-G072;
brief names it src/gamebryo_core/bsstrippsysdata.cpp — same canon file,
ledger path is the niparticle one)
Row: 00ac5c50 = GetViewerStrings (the viewer-strings row, reverted earlier
by CORR-02 because its format strings were unverified)
Game role: 粒子ストリップデータのデバッグ表示文字列（最大点数・開始/終了
キャップ径・Zプリパス有無）を組み立てる部品
State after this job: **(a) 部品として検証済み (main accumulation only)** —
not (b); (b) requires a later build-lane swap-in + build check against
the run tree.

Owner pre-authorization applied: running builds, tests and git on this
project's worktrees is pre-authorized by the owner (2026-12-07 14:57 JST).
No execution-risk stop has occurred in this job (to be updated if one does).
PC access is session 0 / windowless via ssh-pc.sh only.

## Pre-state (verified by MG-26 before acting)
- Flip-readiness records read in full: S2-VV-41-STATUS.md — row 00ac5c50
  rewritten to the INV-06-proven form @ afc7fdb (clone vv-41/repo, module
  b057_strip_data.rs + b057_tests.rs; own scoped leg b057: 30/30 green).
  S2-RA-52-STATUS.md — independent element-level PASS on all 7 elements
  @ afc7fdb (its own test leg was stopped by an execution-risk flag on
  the clone output; recorded there, finisher requested).
  S2-TEST-05-STATUS.md — finisher leg on the afc7fdb lineage
  (ra-52/repo clone, HEAD afc7fdbe…): `cargo test -p fo3_gamebryo_core
  --lib b057` → **30 passed; 0 failed**, tree clean before/after, target
  deleted. Previous merge pattern: S2-MG-25-STATUS.md (transfer case)
  and S2-MG-24-STATUS.md (already-integrated case + trace correction).
- Verified implementation state: ra-52/repo HEAD = afc7fdb
  ("VV-41 fix: bsstrippsysdata.cpp row 00ac5c50 GetViewerStrings proven
  labels and formats"), parent e21edfe.
- Ledger pre-state (G072, verified by direct read): row 00ac5c50 at
  line 229, field 5 = 関数がない未実装. File census in G072 (22 rows):
  合格 17 / 関数あるが中身が違う 3 (00ac52d0, 00ac59c0, 00ac5a20 — not
  part of this job's flip set) / 現代化層 1 / 未実装 1 (00ac5c50).
  The "14/15 → 15/15" figure is the MG-10 flip-set basis (15 rows
  flipped by MG-10, 00ac5c50 reverted by CORR-02); MG-26 recounts the
  global PASS in the flip step itself and reports the raw census too.
- Trace correction to apply (RA-52/INV-06): the m8c helper FUN_00a7d370
  is a BOOL helper (byte cmp 0 → "%s = true" / "%s = false"), NOT an
  unsigned-int helper as RA-19's analysis / the old trace description
  said. G072 field 6 for this row is the terse trace (no helper-kind
  words); the correction annotates the FUN_00a7d370 step in field 6,
  following the MG-24 precedent (in-place field-6 rewrite + a
  `field6 correction:` line in the change log).

## Payload
VV-41 changed exactly two files vs the MG-10-integrated state:
| file | git blob id (@ afc7fdb) |
|---|---|
| crates/fo3_gamebryo_core/src/b057_strip_data.rs | 391a55f4d76d5b0174725ee92fd1866543234e26 |
| crates/fo3_gamebryo_core/src/b057_tests.rs | f5c0437f7be0599897e66502da0fa10e7b24899a |
PC presence/blob identity (verified 18:5x): PC tree
A:\Project\openfo3-integrate @ integrate 7d0921a, main 9827865, branch
integrate, working tree clean, push pending 1 (9827865 over origin/main
b727ba7) — exactly the brief's stated state.
- b057_strip_data.rs IS present on both PC branches, blob 7d5b2824…,
  byte-identical to the clone's pre-fix base e21edfe (diff = 0 lines) —
  so VV-41's afc7fdb form replaces it wholesale, exactly.
- Test-file layout DIFFERS from the clone lineage: the PC tree split
  the clone's combined b057_tests.rs into per-module files; the strip
  tests live in crates/fo3_gamebryo_core/src/b057_strip_tests.rs
  (registered `pub mod b057_strip_tests;`; header states it is the
  strip-only extraction of b057_tests.rs, body identical to e21edfe).
  Its old viewer-string test is byte-identical to the clone base's.
  MG-26 therefore transplants VV-41's two viewer-string tests VERBATIM
  into the PC-layout file (old test replaced, new test added; header
  note updated to record the afc7fdb form for those two tests) instead
  of copying the clone's combined tests file. lib.rs needs NO change
  on the PC (both modules already registered).
- Staged payload (step2-verify-coord/ledger-reflect-70/payload/):
  b057_strip_data.rs = git blob 391a55f4… (== afc7fdb, re-verified by
  hash-object after staging), SHA-256 c7927b6b…;
  b057_strip_tests.rs = PC-layout transplant, blob 18967b22…,
  SHA-256 da32930b…. No decompiler identifiers in either (grep
  FUN_/DAT_ = 0 hits); 346 / 135 lines, under the 400-line limit.

## Transfer + PC scoped tests + commits
- scp to the PC integrate tree (explicit paths, options inline/quoted);
  PC-side certutil SHA-256 matched both staged hashes exactly
  (c7927b6b… / da32930b…).
- Scoped test on integrate (direct cargo exe, session 0, windowless):
  `cargo test --offline -p fo3_gamebryo_core b057_strip` → lib suite
  **test result: ok. 11 passed; 0 failed** (1133 filtered out); the
  other suites in the filter ran 0 tests, all ok. The 11 are exactly
  the PC-layout strip tests (10 pre-existing + VV-41's 1 added; the
  rewritten viewer-string test among them, both viewer tests ok).
  Log: A:\Project\mg26_test_int.log.
- Commit on integrate: **a49603d** "integrate bsstrippsysdata.cpp
  final row 00ac5c50 (ledger-G072, viewer strings verified)" on top of
  7d0921a; 2 files, +76/−11; working tree clean after.
- Main replay: same two files scp'd onto the main checkout (hashes
  re-verified on the PC: c7927b6b… / da32930b…), scoped test on main:
  **test result: ok. 11 passed; 0 failed** (963 filtered out); other
  suites 0 tests, all ok. Log: A:\Project\mg26_test_main.log.
- Commit on main: **aa87b30** "merge to main: bsstrippsysdata.cpp
  final row 00ac5c50 (ledger-G072, viewer strings verified)" on top of
  9827865; 2 files, +76/−11. (PC local only; NOT pushed — the push is
  the coordinator's batch.)
- Blob identity: b057_strip_data.rs 391a55f4… identical in VV-41
  afc7fdb, PC integrate (a49603d) and PC main (aa87b30);
  b057_strip_tests.rs 18967b22… identical in PC integrate and PC main
  (PC-layout transplant of VV-41's test bodies — the clone lineage has
  no such file, its tests live in the combined b057_tests.rs).
- Push pending after: **2 commits** (`git rev-list --count
  origin/main..main` = 2: main aa87b30 over 9827865 over origin/main
  b727ba7). For the coordinator's push batch: push PC local main
  aa87b30 (2 commits total incl. MG-25's). No exe rebuild in this
  job — that is the coordinator's build cycle.
- PC tree left on branch `integrate` @ a49603d, working tree clean.
  Temp probe files MG-26 created under A:\Project root were deleted;
  the two scoped-test logs remain there as evidence.

## Ledger flip + trace correction + recount proof
- Script: step2-verify-coord/ledger-reflect-70/reflect_mg26_g072.py
  (log: reflect_mg26_g072.log; change log: change_log_mg26_g072.tsv;
  backup: backup-before/ledger-G072.tsv.mg26-pre; payload copies under
  ledger-reflect-70/payload/).
- ledger-G072.tsv line 229, row 00ac5c50: field 5 関数がない未実装 →
  合格 (script aborts on any other starting state). Machine diff vs
  backup: exactly this one line changed, nothing else in the file.
- Trace correction in the same edit (MG-24 precedent): field 6 step
  `ASN pArray = FUN_00a7d370(str_010be5c4, m8c)` now carries the
  annotation `(FUN_00a7d370 is a BOOL helper: m8c byte != 0 ->
  "%s = true" / == 0 -> "%s = false"; NOT an unsigned-int helper -
  corrected per INV-06 binary proof, RA-52 confirmed)`; recorded as a
  `field6 correction:` line in the change log. (The G072 terse trace
  itself carried no helper-kind words; the wrong "unsigned-int
  helper" description stood in RA-19's analysis / the old trace
  description — the annotation now fixes the ledger record itself.)
- Full-chunk recount in the same step: **global PASS 7,571 → 7,572**
  (+1 exactly), matching the expected outcome.
- File census after (raw, all 22 G072 rows of the file): 合格 18 /
  関数あるが中身が違う 3 / 現代化層 1. On the MG-10 flip-set basis the
  file is **15/15** (the 15 rows MG-10 flipped, of which CORR-02 had
  reverted only 00ac5c50). The 3 differing rows (00ac52d0, 00ac59c0,
  00ac5a20) were never in this job's scope and remain for their own
  lanes; the coordinator's completed-file count (integration-record
  basis) goes **58 → 59** / 1,267 with this flip.

## Bottom line
bsstrippsysdata.cpp's final row is merged: the verified implementation
(VV-41 @ afc7fdb, RA-52 element PASS, TEST-05 leg green 30/30) is
blob-identical in PC integrate (a49603d) and PC local main (aa87b30)
for b057_strip_data.rs (391a55f4… == afc7fdb), with VV-41's two
viewer-string tests transplanted verbatim into the PC-layout
b057_strip_tests.rs (18967b22…, identical on both PC branches); the PC
scoped test is green on both trees (b057_strip filter 11/11); ledger
row 00ac5c50 is flipped to 合格 with the BOOL-helper trace correction
recorded, and the global PASS total is 7,572 by raw recount.
Remaining for the coordinator: push PC local main aa87b30 (2 commits
in the batch incl. MG-25's 9827865, over origin/main b727ba7) and the
exe rebuild in the build cycle. State (a) only.

## Progress log
- 18:44 lane start; records read; pre-state verified (above).
- 18:5x PC state verified; payload staged (above).
- 19:0x integrate transfer + scoped test green (11/11); commit a49603d.
- 19:1x main replay: transfer, scoped test green (11/11), commit
  aa87b30; blob identity verified; tree restored to integrate, clean.
- 19:2x ledger flip + trace correction applied and recount-proven
  (7,572). Job complete.
