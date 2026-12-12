# S2-CK-F3BLK-CA-18 lane status (VM cargo-check)

- Lane: S2-CK-F3BLK-CA-18, VM cargo-check of F3BLK-CA-18 slice, crate fo3_ui (w05 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: 9314e4db75b5eb19f7d604a0e63a6b074cf48170
- Resolved on PC via `git rev-parse 9314e4db75b5eb19f7d604a0e63a6b074cf48170`: 9314e4db75b5eb19f7d604a0e63a6b074cf48170 ("fo3_ui: port eighteenth 25-row Setting initializer block (ledger-S026, 0x00caa140-0x00caaa40)"). Archived the NAMED commit explicitly regardless of HEAD, tree A:\Project\openfo3-s2-w05.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ca18-9314e4d.tar 9314e4db75b5eb19f7d604a0e63a6b074cf48170` — size 10,321,920, PC SHA-256 2DC82FAA77F719C69CE01201F64E4975387E74238141F684F21D0883E122117D.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ca-18/ck-ca18.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: 2dc82faa77f719c69ce01201f64e4975387e74238141f684f21d0883e122117d — MATCHES PC. Size 10,321,920 matches.
- Extracted to step2-scratch-ck-ca-18/src.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ca-18/target; log step2-scratch-ck-ca-18/run.log; rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_ui`: **PASS** (CHECK_EXIT=0). 0 errors. Only warnings are 2 pre-existing in dependency fo3_esm (unused import `Read`, unused variable mut) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **PASS** (TEST_EXIT=0) — lib **74 passed / 0 failed**; golden_formulas 1 passed; golden_real_data 2 passed; doc-tests 0. Total **77 passed / 0 failed**.
- New CA-18 tests both passed: setting_collection::tests::eighteenth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_eighteenth_block_setting_once_and_lookup_finds_it.
- Expected: 77 passed / 0 failed — **EXACT MATCH observed.**

## Result
- **CHECK-PASS** for named commit 9314e4db75b5eb19f7d604a0e63a6b074cf48170, crate fo3_ui, F3BLK-CA-18 slice (eighteenth 25-row Setting initializer block).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
