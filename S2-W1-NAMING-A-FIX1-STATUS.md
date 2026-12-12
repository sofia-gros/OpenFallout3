# S2-W1-NAMING-A-FIX1 — DONE (2026-12-05)

Fix lane for the 2 residual `FUN_GetIsID` comment citations found by
S2-V-NAMING-A (see S2-V-NAMING-A-STATUS.md). Worktree
A:\Project\openfo3-s2-w11 (branch port/s2-w11), stacked on dcc7809.
Local commit only, no push. No builds/tests run (comment-only change;
build/test already PASS per S2-V-NAMING-A).

## Change (exactly 2 comment lines, nothing else)

- crates/fo3_esm/src/query.rs:696 —
  `(FUN_GetIsID = 72 = 0x0048)` → `(GetIsID = 72 = 0x0048)`
- crates/fo3_esm/src/records/dial.rs:577 —
  `(FUN_GetIsID = 72 = 0x0048)` → `(GetIsID = 72 = 0x0048)`

The OpenMW source citation in each comment is otherwise intact; only
the decompiler-style `FUN_` prefix was stripped. Edit was applied via
a staged ASCII-only PowerShell script
(A:\Project\openfo3-re\staging\fix_naming_a.ps1, SHA-256 verified
51f8a0d0…980 before run) using .NET UTF-8 read/write; the script
asserted exactly 1 occurrence per file before replacing.

## Verification

- Pre-commit `git diff`: exactly the 2 comment lines above
  (2 files, 1 line each).
- Confirmation grep on the PC:
  `git grep -E 'FUN_|DAT_|Cls_|GlobalObjectO2'` over the four
  NAMING-A crates (fo3_combat, fo3_esm, fo3_ui, fo3_viewer) =
  **ZERO matches** (git grep exit non-zero / no output; re-run with
  `-c` also produced no counts → ZERO_MATCHES_CONFIRMED).
- Committed diff re-checked (`git diff HEAD~1 HEAD`): exactly the
  same 2 lines.

## Commit

- **b336667** — "fo3_esm: strip FUN_ prefix from 2 GetIsID comment
  citations, comments only (S2-W1-NAMING-A-FIX1)"
  (full: b3366677b896ab7192772cceefd046172524a097)
  2 files changed, 2 insertions(+), 2 deletions(-). Worktree clean
  after commit.

The zero-decompiler-identifier criterion for the NAMING-A crates is
now satisfied; the NAMING-A rows are ready for the coordinator to
flip (verification of this fix itself is the coordinator's call).
S2-W1-NAMING-A-FIX1 done.
