# S2-CK-F3BLK-CA-16 lane status (VM cargo-check)

- Lane: S2-CK-F3BLK-CA-16, VM cargo-check pre-check of F3BLK-CA-16 slice, crate fo3_ui (w05 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: 70633b2d72a3dbca62cfcee366f3936c28c4be87
- Resolved on PC via `git rev-parse 70633b2d72a3dbca62cfcee366f3936c28c4be87`: 70633b2d72a3dbca62cfcee366f3936c28c4be87 ("fo3_ui: port sixteenth block of 25 Setting initializers (S026 CA-16)"). Archived the NAMED commit explicitly regardless of HEAD, tree A:\Project\openfo3-s2-w05.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ca16-70633b2.tar 70633b2d72a3dbca62cfcee366f3936c28c4be87` — size 10,291,200, PC SHA-256 37796E603889B80A1485034BF31D213EDDC6A7EE6CDAA66D582417570875A75A.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ca-16/ck-ca16.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: 37796e603889b80a1485034bf31d213eddc6a7ee6cdaa66d582417570875a75a — MATCHES PC. Size 10,291,200 matches.
- Extracted to step2-scratch-ck-ca-16/src.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ca-16/target; log step2-scratch-ck-ca-16/run.log; rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_ui`: **PASS** (CHECK_EXIT=0, Finished in 28.02s). 0 errors. Only warnings are 2 pre-existing in dependency fo3_esm (unused import `Read`, unused variable mut) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **PASS** (TEST_EXIT=0) — lib **70 passed / 0 failed**; golden_formulas 1 passed; golden_real_data 2 passed; doc-tests 0. Total **73 passed / 0 failed**.
- New CA-16 tests both passed: setting_collection::tests::sixteenth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_sixteenth_block_setting_once_and_lookup_finds_it.
- Expected: 73 passed / 0 failed — **EXACT MATCH observed.**

## Result
- **CHECK-PASS** for named commit 70633b2d72a3dbca62cfcee366f3936c28c4be87, crate fo3_ui, F3BLK-CA-16 slice (sixteenth block of 25 Setting initializers).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
