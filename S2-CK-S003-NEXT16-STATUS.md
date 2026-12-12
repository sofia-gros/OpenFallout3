# S2-CK-S003-NEXT16 lane status (VM cargo-check)

- Lane started 2026-12-05 07:55 JST. VM-side only (NO PC builds/tests, NO ledger flips).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash resolved on PC via `git rev-parse 269506f`: 269506fed69ffda5a35becb29af75c5953ef3dd3 ("S003 NEXT16: component forms, slot arrays, cast cache, swap helpers", parent 05dd3389c625712a69ec7f243ba8a98a551a06e0 — matches brief stacked-on 05dd338).
- At verification time PC HEAD == 269506fed69ffda5a35becb29af75c5953ef3dd3, branch port/s2-w01. Archived the NAMED commit explicitly regardless of HEAD.

## Transfer
- PC: `git archive --format=tar -o A:\tmp\ck-next16.tar 269506fed69ffda5a35becb29af75c5953ef3dd3` — size 10,536,960, PC SHA-256 1e6e6a9303ff41927ec554f462a17451c11326526b5beaa0129a51098748c0b6.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-next16/ck-next16.tar; waited for transfer completion (background exit 0) before extracting.
- VM SHA-256: 1e6e6a9303ff41927ec554f462a17451c11326526b5beaa0129a51098748c0b6 — MATCHES PC and implementation lane's reported verification-tar hash. Size 10,536,960 matches.
- Extracted to step2-scratch-ck-next16/src; crates/fo3_esm/src/component_forms.rs present, 1038 lines.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-next16/target; log step2-scratch-ck-next16/run.log)
- `cargo check -p fo3_esm`: **PASS** (exit 0, Finished in 26.45s). 0 errors. Exactly 2 warnings, both known pre-existing in untouched files: unused import `Read` in records/image_space.rs:32, unused mut in records/dial.rs:471. No warnings in component_forms.rs.
- `cargo test -p fo3_esm component_forms`: **PASS — 22 passed, 0 failed** (117 filtered out in lib suite; all other test binaries 0 matched). Exit 0.
- `cargo test -p fo3_esm` (full crate): **PASS** — lib 139 passed / 0 failed; integration binaries all green: environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2 (37 total); doc-tests 0. Exit 0. Matches implementation claim (lib 139 passed / 0 failed, all integration binaries green).
- Note: test-profile builds additionally show one pre-existing warning `unused variable: marker_id` in test "real_esm_test" — not in component_forms.rs and not present in `cargo check`.

## Result
- **CHECK-PASS** for named commit 269506fed69ffda5a35becb29af75c5953ef3dd3, crate fo3_esm, NEXT16 slice (component_forms.rs, 27 rows).
- No ledger rows flipped by this lane. No PC build/test run by this lane (PC used only for git rev-parse/archive).
