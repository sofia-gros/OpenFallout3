# S2-CK-F3BLK-CA-22 lane status (VM cargo-check)

- Lane: S2-CK-F3BLK-CA-22, VM cargo-check of F3BLK-CA-22 slice, crate fo3_ui (w05 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: 404112e4f3068f2cbbaadcf1ded5c13a552252a7
- Resolved on PC via `git rev-parse 404112e4f3068f2cbbaadcf1ded5c13a552252a7`: 404112e4f3068f2cbbaadcf1ded5c13a552252a7 ("fo3_ui: port twenty-second 25-row Setting initializer block (ledger-S026, 0x00cac6c0-0x00cacfc0)"). Archived the NAMED commit explicitly regardless of HEAD, tree A:\Project\openfo3-s2-w05.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ca22-404112e.tar 404112e4f3068f2cbbaadcf1ded5c13a552252a7` — size 10,383,360, PC SHA-256 2f9b9962a8693c974c8589c0069f0c9d207bc1a37a1dda23200e3688c55c5256.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ca-22/ck-ca22.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: 2f9b9962a8693c974c8589c0069f0c9d207bc1a37a1dda23200e3688c55c5256 — MATCHES PC. Size 10,383,360 matches.
- Extracted via Python tarfile.next()+extractfile() with per-member length checks to step2-scratch-ck-ca-22/src (440 tar members, 377 files).

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ca-22/target; log step2-scratch-ck-ca-22/run.log; rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_ui`: **PASS** (CHECK_EXIT=0). 0 errors. Only warnings are 2 pre-existing in dependency fo3_esm (unused import `Read`, unused variable mut) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **PASS** (TEST_EXIT=0) — lib **82 passed / 0 failed**; golden_formulas 1 passed; golden_real_data 2 passed; doc-tests 0. Total **85 passed / 0 failed**.
- New CA-22 tests both passed: setting_collection::tests::twenty_second_block_settings_carry_measured_names_and_value_bits, register_inserts_each_twenty_second_block_setting_once_and_lookup_finds_it.
- Expected: 85 passed / 0 failed (baseline at parent dff295c was 83/0, +2 for CA-22) — **EXACT MATCH observed.** Not the stale 83 count.

## Result
- **CHECK-PASS** for named commit 404112e4f3068f2cbbaadcf1ded5c13a552252a7, crate fo3_ui, F3BLK-CA-22 slice (twenty-second 25-row Setting initializer block).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
