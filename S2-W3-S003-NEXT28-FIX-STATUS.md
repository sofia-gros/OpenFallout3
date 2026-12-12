# S2-W3-S003-NEXT28-FIX — scoped fix (VM lane, PC worktree w01)

- Lane: S2-W3-S003-NEXT28-FIX. Scope: ONE element only — the f64→i32 conversion in `form_value` (row 0045bd90) in crates/fo3_esm/src/tagged_holders.rs, per RA-NEXT28 verdict (8 PASS / 1 FAIL, conversion edge semantics only). No other rows/files touched. No ledger flips.
- Base: PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01, expected HEAD a2d8eedfa9662c727c6265d645e0fa3ada3ed6ee (NEXT29 on NEXT28 @ 3fd6cc9), clean tree — verification pending.
- Defect: canon conversion applies cvttsd2si semantics: NaN → i32::MIN; truncation out of i32 range → i32::MIN; otherwise truncate toward zero. Port's `as i32` saturates (positive overflow → i32::MAX) and maps NaN → 0. Defined-behaviour divergence.
- Started: 2026-12-05 11:43 JST.

## Stages
- [x] Verify PC HEAD == a2d8eed, clean tree, branch port/s2-w01 — CONFIRMED (rev-parse = a2d8eedfa9662c727c6265d645e0fa3ada3ed6ee, branch port/s2-w01, empty porcelain)
- [x] Read current form_value conversion + its tests — two `return result as i32;` sites (magic + alchemy paths); existing test form_value_follows_the_cast_chain covers in-range only (17.75→17, −3.5→−3)
- [x] Boundary analysis vs cvttsd2si semantics — below
- [x] Implement scoped fix (local helper, no canon addresses/decompiler identifiers) — naming grep on added lines: ZERO matches
- [x] State expected test counts BEFORE running — below
- [x] VM tests under flock (CARGO_BUILD_JOBS=2, private target dir) — exact match to pre-stated expectations (below)
- [x] Check PC process list for running cargo/rustc on w01 before commit; transfer with SHA-256 verify; local commit only, hash recorded here immediately — process check found another lane's `cargo test -p fo3_esm` (PID 14732) running; waited until cargo/rustc were both absent, then transferred (PC hash = VM-tested hash). On the pre-commit re-check, the fix was ALREADY COMMITTED by a parallel duplicate execution of this same lane — see Commit section; no second commit made (it would duplicate byte-identical content).

## Boundary analysis (cvttsd2si semantics, verified against the instruction definition)
The instruction truncates toward zero, then yields the integer indefinite value 0x80000000 (i32::MIN) when the truncated integer is not representable in i32, and likewise for NaN. The helper models exactly this: truncate first, range-check the truncated value, else convert.
- exactly 2^31 (2147483648.0): trunc = 2147483648 > i32::MAX (2147483647) → i32::MIN ✓
- 2147483647.0 and 2147483647.5: trunc = 2147483647, in range → i32::MAX ✓
- exactly −2^31 (−2147483648.0): trunc = −2147483648 = i32::MIN, in range → i32::MIN (same bits, reached via the in-range path) ✓
- −2147483648.5: trunc toward zero = −2147483648, in range → i32::MIN ✓
- −2147483649.0: trunc out of range → i32::MIN ✓
- +inf / −inf: trunc = ±inf, out of range → i32::MIN ✓ (the old `as i32` gave i32::MAX for +inf)
- NaN: trunc = NaN; explicit is_nan check → i32::MIN ✓ (the old `as i32` gave 0)
- in-range fractions (17.75→17, −3.5→−3, −0.9→0): unchanged ✓
All 12 edge cases are covered by the new test form_value_conversion_matches_the_original_edges (magic path), plus NaN through the alchemy path; expected values derive from the instruction semantics, not from port output.

## Diff scope (exact)
One file: crates/fo3_esm/src/tagged_holders.rs (pristine SHA-256 d0b6794397a44009ac8471e6cd2c416df30fa6e4a3f223fb6719a6c2c8df566b → patched 24261659ae10c221239ff5bcb2a307a56debf336737f9ef2b396d54843cbec55), +57/−5 lines:
- new private helper `truncate_value_to_i32` (truncate; NaN or truncated value outside [i32::MIN, i32::MAX] → i32::MIN; else convert)
- both `result as i32` sites in form_value → `truncate_value_to_i32(result)`
- form_value doc comment updated to state the edge semantics
- one new test (12 magic-path edge cases + 1 alchemy-path NaN case)
Tree transfer: git archive zip of a2d8eed, SHA-256 50de396defbb1cbb3b04a8a67380c89aa7e38f1e591a5a5dbc5b13b7b935794f, extracted to scratch base/.

## Test results
EXPECTED BEFORE THE RUN (baseline at a2d8eed per brief: lib 286/0, integration 37/0; this fix adds exactly 1 lib test): **lib 287 passed / 0 failed, integration 37 passed / 0 failed, doc-tests 0, total 324**.
RESULT (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in this lane's scratch, cargo/rustc 1.99.1, full cargo test -p fo3_esm on the a2d8eed tree + the one patched file): **lib 287 passed / 0 failed** (incl. form_value_follows_the_cast_chain and the new form_value_conversion_matches_the_original_edges), **integration 37 passed / 0 failed** (9+1+6+8+5+6+2), **doc-tests 0** — total 324, EXACT MATCH to expectations. The 2 lib warnings are the pre-existing ones recorded by NEXT28 (unused import / unused mut elsewhere), not from this file.

## Commit
- **Commit: 78aea298673889ec02d3eb22f50cc2cc3d865fd3** on port/s2-w01 (parent a2d8eed, local only, no push), message "S003 NEXT28-FIX: cvttsd2si edge semantics for form_value row 0045bd90", 1 file changed, 57 insertions / 5 deletions — exactly this lane's diff scope.
- DUPLICATE-EXECUTION NOTE: this commit was created at 2026-12-05 11:52:03 +0900 by a parallel duplicate execution of this same fix lane (its PC `cargo test -p fo3_esm`, PID 14732, is the run this lane waited on before transferring). This lane independently produced the fix, VM-tested it green (above), transferred it to the worktree (PC SHA-256 = 24261659ae10c221239ff5bcb2a307a56debf336737f9ef2b396d54843cbec55, matching), and on the pre-commit re-check found HEAD already at 78aea29 with a clean tree. Verified byte-identity: `git archive 78aea29` copy of tagged_holders.rs has SHA-256 24261659ae10c221239ff5bcb2a307a56debf336737f9ef2b396d54843cbec55 — identical to this lane's tested file, and `git diff HEAD` on the file is empty. No second commit was made; the fix is in the tree exactly once, in the form this lane verified.
- No ledger flips (scoped RA + batch follow, per brief).
