# S2-W3-S003-NEXT13-FIX2 — fix 0044a250 round_up_float zero sign

- Started 2026-12-05 06:59 JST. Worktree A:\Project\openfo3-s2-w01, branch port/s2-w01, expected HEAD 0fa2bfa3b8e823965d6e9b92b094c14b1bf80794.
- Scope: exactly one element — normalise zero result of truncation to +0.0 in round_up_float (fo3_esm plugin_file.rs), plus bit-pattern unit tests. Correct CRT citation 0xdb38d8 -> 0xdb3068 only if cited in comment.
- Edit+local commit only. No ledger flip, no push.
- Status: worktree verified HEAD 0fa2bfa, branch port/s2-w01, clean. plugin_file.rs fetched (586 lines); round_up_float at line 574; no db38d8 citation in its comment (no citation churn needed); no existing tests for this function in the crate.
- NOTE (test expectation correction): brief said pin 0.5 -> +0.0, but canon arithmetic gives 0.5 -> 1.0 (converted 0 - input 0.5 < 0, so +1.0 fires; cf. RA record's 1.5 -> 2). Pinning +0.0 would be a false test, so the test pins 0.5 -> 1.0 and this is flagged in the final report.
- DONE: commit 86915888fb0fa559f27ba8341582382bfeeaf7e9 on port/s2-w01, stacked on 0fa2bfa, worktree clean after commit. Single file crates/fo3_esm/src/plugin_file.rs, 37 insertions / 1 deletion.
- Fix: after value.trunc(), if truncated == 0.0 assign the +0.0 literal (comparison true for -0.0 too; assignment replaces sign bit; non-zero results untouched). Doc comment extended with the positive-zero rationale. No db38d8 citation existed in the code comment, so no citation change.
- Tests added (cfg(test) mod at end of plugin_file.rs): bits 0x00000000 for -0.5, -0.0, 0.0; neighbours -1.0->-1.0, -1.5->-1.0, 0.5->1.0, 1.5->2.0. NOTE the 0.5 correction above (brief's +0.0 was canon-inconsistent; a false test was not written).
- Naming grep over the changed file: zero FUN_/DAT_/Cls_/GlobalObjectO2.
- Not run: cargo test/build (per brief, verification belongs to a separate CK lane; VM has no rustc for a standalone check). No ledger rows flipped, no push.
