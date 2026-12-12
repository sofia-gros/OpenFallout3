# S2-CK-F3BLK-CA-20 lane status (VM cargo-check)

- Lane: S2-CK-F3BLK-CA-20, VM cargo-check of F3BLK-CA-20 slice, crate fo3_ui (w05 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: 6751532523ab459f31ca02b0b9084f773c974bd8
- Resolved on PC via `git rev-parse 6751532523ab459f31ca02b0b9084f773c974bd8`: 6751532523ab459f31ca02b0b9084f773c974bd8 ("fo3_ui: port twentieth 25-row Setting initializer block (ledger-S026, 0x00cab400-0x00cabd00)"). Archived the NAMED commit explicitly regardless of HEAD, tree A:\Project\openfo3-s2-w05.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ca20-6751532.tar 6751532523ab459f31ca02b0b9084f773c974bd8` — size 10,362,880, PC SHA-256 0AEFAB791CC46F9FC62141E8A31FD31B78D7D41B86DB0A60F81E53F7F4C9CD5F.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ca-20/ck-ca20.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: 0aefab791cc46f9fc62141e8a31fd31b78d7d41b86db0a60f81e53f7f4c9cd5f — MATCHES PC. Size 10,362,880 matches.
- Extracted via Python tarfile to step2-scratch-ck-ca-20/src (440 tar members, 377 files).

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ca-20/target; log step2-scratch-ck-ca-20/run.log; rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_ui`: **PASS** (CHECK_EXIT=0). 0 errors. Only warnings are 2 pre-existing in dependency fo3_esm (unused import `Read`, unused variable mut) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **PASS** (TEST_EXIT=0) — lib **78 passed / 0 failed**; golden_formulas 1 passed; golden_real_data 2 passed; doc-tests 0. Total **81 passed / 0 failed**.
- New CA-20 tests both passed: setting_collection::tests::twentieth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_twentieth_block_setting_once_and_lookup_finds_it.
- Expected: 81 passed / 0 failed — **EXACT MATCH observed.**

## Result
- **CHECK-PASS** for named commit 6751532523ab459f31ca02b0b9084f773c974bd8, crate fo3_ui, F3BLK-CA-20 slice (twentieth 25-row Setting initializer block).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
