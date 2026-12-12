# S2-CK-F3BLK-CA-21 lane status (VM cargo-check)

- Lane: S2-CK-F3BLK-CA-21, VM cargo-check of F3BLK-CA-21 slice, crate fo3_ui (w05 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: dff295c5f55bf242f6ee63b67f6d76ebeecb3d8d
- Resolved on PC via `git rev-parse dff295c5f55bf242f6ee63b67f6d76ebeecb3d8d`: dff295c5f55bf242f6ee63b67f6d76ebeecb3d8d ("fo3_ui: port twenty-first 25-row Setting initializer block (ledger-S026, 0x00cabd60-0x00cac660)"). Archived the NAMED commit explicitly regardless of HEAD, tree A:\Project\openfo3-s2-w05.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ca21-dff295c.tar dff295c5f55bf242f6ee63b67f6d76ebeecb3d8d` — size 10,373,120, PC SHA-256 f8a255664950a42838c38161de19d0100386fca3b87575eb63cd59ca4e25683d.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ca-21/ck-ca21.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: f8a255664950a42838c38161de19d0100386fca3b87575eb63cd59ca4e25683d — MATCHES PC. Size 10,373,120 matches.
- Extracted via Python tarfile.next()+extractfile() with per-member length checks to step2-scratch-ck-ca-21/src (440 tar members, 377 files).

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ca-21/target; log step2-scratch-ck-ca-21/run.log; rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_ui`: **PASS** (CHECK_EXIT=0). 0 errors. Only warnings are 2 pre-existing in dependency fo3_esm (unused import `Read`, unused variable mut) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **PASS** (TEST_EXIT=0) — lib **80 passed / 0 failed**; golden_formulas 1 passed; golden_real_data 2 passed; doc-tests 0. Total **83 passed / 0 failed**.
- New CA-21 tests both passed: setting_collection::tests::twenty_first_block_settings_carry_measured_names_and_value_bits, register_inserts_each_twenty_first_block_setting_once_and_lookup_finds_it.
- Expected: 83 passed / 0 failed — **EXACT MATCH observed.**

## Result
- **CHECK-PASS** for named commit dff295c5f55bf242f6ee63b67f6d76ebeecb3d8d, crate fo3_ui, F3BLK-CA-21 slice (twenty-first 25-row Setting initializer block).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
