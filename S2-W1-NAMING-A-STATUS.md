# S2-W1-NAMING-A status — COMPLETE (awaiting verification queue)

- Lane: naming sweep for crates fo3_combat, fo3_esm, fo3_ui, fo3_viewer (worktree A:\Project\openfo3-s2-w11, branch port/s2-w11, base 2413b32).
- Method (per coordinator process update): scripted rename + verification. Script: ~/workspace/openfallout3/step2-scratch-naming-a/rename_map.py (48-entry rename map + 8 special cases). Names = the port function each comment annotates where one exists, else a descriptive name from the adjacent comment text + FUNCTION-INVENTORY.tsv canon traces.
- Reality vs sweep TSV: the TSV's 2,344 rows for my crates are duplicated across 18 trees; in the w11 worktree there were 158 token occurrences (48 distinct ids: 41 FUN_, 7 DAT_ forms incl. `_DAT_` variants) + 2 bare hex suffixes + 6 param_N comment references. fo3_esm had ZERO in this worktree.
- Results per crate (token occurrences / distinct ids / changed lines):
  - fo3_combat: 32 / 10 / 33 lines, 9 files — commit d1651cf
  - fo3_ui: 122 / 38 / 99 lines, 9 files — commit 9e2f66f
  - fo3_viewer: 4 / 2 / 3 lines, 2 files — commit dcc7809
  - fo3_esm: 0 / 0 / 0 — no commit needed
- Zero behaviour change, verified by: full diff review of all 135 changed lines (every .rs change is a //, /// or //! comment line; .py changes are docstrings + the 2 f.write golden-header strings, renamed consistently with the generated golden .tsv headers; .tsv changes are #-header lines only); automated assertion that no non-comment line changed; CRLF line endings preserved byte-exactly (a first LF-converting run was caught and redone); SHA-256 of transferred files matched local copies; post-commit git grep on the PC for _?(FUN|DAT)_[hex] | Cls_ across the 4 crates = ZERO.
- Cross-crate references: git grep for all 48 ids over all other crates in the worktree = zero (the identifiers existed only in comments inside my crates; no code references anywhere).
- No builds/tests run (per lane rules; enters coordinator verification queue).
