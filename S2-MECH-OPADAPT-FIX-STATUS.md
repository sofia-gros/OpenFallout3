# S2-MECH-OPADAPT-FIX — rename OPADAPT descriptor constants to upper-case — DONE

- New commit: **35600015cf1ad584947b0f362467ce58880598ce** (recorded immediately after committing)
- Branch: port/s2-w117, PC worktree A:\Project\openfo3-s2-w117, parent d4c9e935d5b62fcec53026aaf4a3fbc7cefdd1c3 (verified before starting; tracked tree clean). Never pushed.
- Commit: "Rename OPADAPT descriptor constants to upper-case hex suffixes" — 1 file changed, 118 insertions / 118 deletions, only crates/fo3_script/src/opcode_adapters.rs.
- Note on commit process: a first commit attempt (a835696, superseded) used `-c core.autocrlf=false`, which bypassed the PC's autocrlf=true CRLF→LF normalization and made the blob show 1098/1098 lines. It was reset (--soft + mixed) before any push and re-committed with the worktree's normal config; the final commit above shows exactly 118/118. a835696 is not in the branch history (git log: 3560001 on top of d4c9e93).

## Change
- Renamed ALL 78 descriptor constants `SCRIPT_OPCODE_ADAPTER_<hex VA>` in opcode_adapters.rs by upper-casing the hex suffix uniformly (regex over the full token). 156 total occurrences (definition + per-row entry-function reference per constant); 59 distinct names textually changed (the other 19 suffixes are digits-only and were already upper-case), i.e. 118 changed lines. Tests in the same file do not reference the constants directly (they call the lower-case adapter functions, unchanged), so no test lines changed.
- Nothing else changed: no logic, no values, no assertions, no other files; lib.rs untouched.
- Edited on VM, transferred by scp with inline quoted options; PC SHA-256 of transferred file 724a6aa63dbbdcd9c28263fcc567b21f164998f7e235347773435b66f4788131 matched the VM file exactly. CRLF line endings preserved in the worktree file (1098 CRLF).

## Rename-only proof
- File-level: upper-casing every `SCRIPT_OPCODE_ADAPTER_[0-9A-Fa-f]+` token in the original file yields the new file byte-for-byte; equivalently, original and new files are identical after normalizing those tokens to upper case.
- Diff-level (git diff of the change, saved to scratch mech-opadapt.diff): 118 minus lines / 118 plus lines; after upper-casing the descriptor tokens in the minus lines, minus == plus exactly, in order. Every differing pair differs only in a–f → A–F case in the hex suffix.
- Final committed diff verified from `git show --stat`: 118 insertions / 118 deletions, single file.

## Verification (PC, windowless via ssh-pc.sh)
- Env: CARGO_TARGET_DIR=A:\Project\openfo3-s2-w117\target-mech-opadapt-fix (private, under worktree, untracked), CARGO_BUILD_JOBS=2, cargo = C:\Users\metal\.cargo\bin\cargo.exe.
- `cargo check -p fo3_script` → OK. fo3_script generated ZERO warnings; the only warnings in the log are the 2 pre-existing fo3_esm warnings (unused import / unused mut). Zero warnings attributable to opcode_adapters.rs (previously 59 non_upper_case_globals).
- `cargo test -p fo3_script` → OK, exactly **120 passed / 0 failed** (plus doc-tests 0/0).
- One initial check invocation failed on a cmd `set` trailing-space quirk (`CARGO_BUILD_JOBS=2 ` unparsable); re-run with quoted `set "…"` succeeded — noted here, not a code issue. No execution-risk flag occurred on project output.

## Scratch
- ~/workspace/openfallout3/step2-scratch-mech-opadapt-fix/ : opcode_adapters.rs (original copy), opcode_adapters_new.rs (renamed), mech-opadapt.diff
- PC side effects: A:\tmp\mech-opadapt-check.log, A:\tmp\mech-opadapt-test.log, A:\tmp\mech-opadapt.diff, untracked target-mech-opadapt-fix/ under the worktree. No ledger rows flipped; STEP2-STATUS.md not edited.
