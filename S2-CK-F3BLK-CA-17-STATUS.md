# S2-CK-F3BLK-CA-17 lane status (VM cargo-check)

- Lane: S2-CK-F3BLK-CA-17, VM cargo-check pre-check of F3BLK-CA-17 slice, crate fo3_ui (w05 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: a0f49dca787e2cd85b5af95f691ce54897c98104
- Resolved on PC via `git rev-parse a0f49dca787e2cd85b5af95f691ce54897c98104`: a0f49dca787e2cd85b5af95f691ce54897c98104 ("fo3_ui: port seventeenth 25-row Setting initializer block (ledger-S026, 0x00ca97e0-0x00caa0e0)"). Archived the NAMED commit explicitly regardless of HEAD, tree A:\Project\openfo3-s2-w05.

## Transfer
- PC: `git archive --format=tar --output=A:\tmp\ck-ca17-a0f49dc.tar a0f49dca787e2cd85b5af95f691ce54897c98104` — size 10,311,680, PC SHA-256 22A7D6925DC50F67B1E385B3D15C6007374D3755A3ED6AE6709115DF82F5412F.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-ca-17/ck-ca17.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: 22a7d6925dc50f67b1e385b3d15c6007374d3755a3ed6ae6709115df82f5412f — MATCHES PC. Size 10,311,680 matches.
- Extracted to step2-scratch-ck-ca-17/src.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-ca-17/target; log step2-scratch-ck-ca-17/run.log; rustc/cargo 1.99.1 from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_ui`: **PASS** (CHECK_EXIT=0, Finished in 28.72s). 0 errors. Only warnings are 2 pre-existing in dependency fo3_esm (unused import `Read`, unused variable mut) — none in fo3_ui.
- `cargo test -p fo3_ui` (full suite): **PASS** (TEST_EXIT=0) — lib **72 passed / 0 failed**; golden_formulas 1 passed; golden_real_data 2 passed; doc-tests 0. Total **75 passed / 0 failed**.
- New CA-17 tests both passed: setting_collection::tests::seventeenth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_seventeenth_block_setting_once_and_lookup_finds_it.
- Expected: 75 passed / 0 failed — **EXACT MATCH observed.**

## Result
- **CHECK-PASS** for named commit a0f49dca787e2cd85b5af95f691ce54897c98104, crate fo3_ui, F3BLK-CA-17 slice (seventeenth 25-row Setting initializer block).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
