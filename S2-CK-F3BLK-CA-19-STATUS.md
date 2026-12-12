# S2-CK-F3BLK-CA-19 lane status (VM cargo-check)

- Lane: S2-CK-F3BLK-CA-19, VM cargo-check of F3BLK-CA-19 slice, crate fo3_ui (w05 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: 8a9579fbfb420770875d0680db18ff68e6ecbcc6
- Resolved on PC via `git rev-parse 8a9579fbfb420770875d0680db18ff68e6ecbcc6`: 8a9579fbfb420770875d0680db18ff68e6ecbcc6 ("fo3_ui: port nineteenth 25-row Setting initializer block (ledger-S026, 0x00caaaa0-0x00cab3a0)"). Archived the NAMED commit explicitly regardless of HEAD, tree A:\Project\openfo3-s2-w05.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ca19-8a9579f.tar 8a9579fbfb420770875d0680db18ff68e6ecbcc6` — size 10,342,400, PC SHA-256 22383B2F6F1364624A6B5504D975773EF8F3862468339B58C29B3F5F6DC0B9FC.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ca-19/ck-ca19.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: 22383b2f6f1364624a6b5504d975773ef8f3862468339b58c29b3f5f6dc0b9fc — MATCHES PC. Size 10,342,400 matches.
- Extracted to step2-scratch-ck-ca-19/src.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ca-19/target; log step2-scratch-ck-ca-19/run.log; rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_ui`: **PASS** (CHECK_EXIT=0). 0 errors. Only warnings are 2 pre-existing in dependency fo3_esm (unused import `Read`, unused variable mut) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **PASS** (TEST_EXIT=0) — lib **76 passed / 0 failed**; golden_formulas 1 passed; golden_real_data 2 passed; doc-tests 0. Total **79 passed / 0 failed**.
- New CA-19 tests both passed: setting_collection::tests::nineteenth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_nineteenth_block_setting_once_and_lookup_finds_it.
- Expected: 79 passed / 0 failed — **EXACT MATCH observed.**

## Result
- **CHECK-PASS** for named commit 8a9579fbfb420770875d0680db18ff68e6ecbcc6, crate fo3_ui, F3BLK-CA-19 slice (nineteenth 25-row Setting initializer block).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
