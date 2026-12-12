# S2-W1-BARTER-NAMINGFIX status — docstring-only naming fix on w05

- Lane: S2-W1-BARTER-NAMINGFIX. Worktree A:\Project\openfo3-s2-w05,
  branch port/s2-w05, base HEAD verified 42410c3 (clean tree before edit).
  NO builds/tests run (per brief; confirmation re-run follows separately).
  No execution-risk flag interrupted this lane.

## Finding addressed
S2-V-BARTER-RERUN-STATUS.md item 4: commit cfe69d8 added 2 docstrings in
crates/fo3_ui/tests/golden_gen.py containing decompiler identifiers
(FUN_00585530 / FUN_005855b0), violating the naming rule.

## Edit (exactly 2 lines, docstrings only; no code, no TSV, no other lines)
File: crates/fo3_ui/tests/golden_gen.py
- Line 166 (merchant_buy_factor):
  OLD: """FUN_00585530 (canon, ledger-S011 row 102): GMST inputs are f32 values ...
  NEW: """merchant buy factor (canon, ledger-S011 row 102): GMST inputs are f32 values ...
- Line 178 (merchant_sell_factor):
  OLD: """FUN_005855b0 (canon, ledger-S011 row 103): steps in f64 with GMST ...
  NEW: """merchant sell factor (canon, ledger-S011 row 103): steps in f64 with GMST ...
Remainder of both docstrings unchanged. Applied via staged ASCII
PowerShell script A:\Project\openfo3-re\staging\fix-barter-naming.ps1
(each old string matched exactly once before replacement).
Pre-commit diff verified: 1 file, 2 insertions / 2 deletions, only
those two lines.

## Grep confirmation (added lines of the commit)
git show 37e53e8 added lines:
+    """merchant buy factor (canon, ledger-S011 row 102): GMST inputs are f32 values
+    """merchant sell factor (canon, ledger-S011 row 103): steps in f64 with GMST
Select-String for FUN_|DAT_|Cls_ over those added lines:
ZERO_DECOMPILER_IDENTIFIERS_IN_ADDED_LINES
(Pre-existing unchanged lines elsewhere in the file were not touched,
per brief scope.)

## Commit
- 37e53e82d6153916510f06eedaad8f69ec6c433b
  "test data - descriptive names in merchant factor docstrings (S011 rows 102-103)"
  Stacked on 42410c3. Local commit only, NO push. Tree clean after commit.

## Independent re-verification (duplicate-dispatch check, 2026-12-05 01:04 JST)

A second dispatch of this same lane found the fix already landed and
re-verified it on PC at HEAD 37e53e8 (parent 42410c3, author
sofia-gros <sofiagros4@gmail.com>, tree CLEAN); NO duplicate edit/commit
was made.
- Named identifiers in the touched file: Select-String
  crates\fo3_ui\tests\golden_gen.py for '00585530|005855b0|FUN_005855'
  → ZERO lines. Replacements present at golden_gen.py:166 / :178.
- Full-pattern counts (FUN_|DAT_|Cls_|GlobalObjectO2): golden_gen.py =
  16 lines, vs 18 at base 2413b32 — the stack's 2 added lines are gone;
  the 16 remaining are pre-existing base lines for other functions,
  out of this lane's named scope (cf. S2-V-BARTER-RERUN item 4).
- Crate-wide git grep over crates/fo3_ui = 93 match lines across 9 files
  (barter.rs 21, conv.rs 6, gamepad.rs 2, hacking.rs 14, lib.rs 15,
  lockpick.rs 14, rng.rs 3, settings.rs 2, golden_gen.py 16) — all
  pre-existing, none introduced by this fix; reported, not claimed zero.
- Flip of the S011 barter rows still rests on the coordinator's
  confirmation `cargo test -p fo3_ui` re-run (not run in this lane).
