# S2-CK-F3BLK-CA-12 — VM cargo-check pre-check of F3BLK-CA-12 @ 81238ee

- Lane: S2-CK-F3BLK-CA-12 (fo3_ui, w05 lineage)
- Commit checked: 81238ee50cb93005709349b121558bf6726da867
  - PC HEAD verified in A:\Project\openfo3-s2-w05 before archiving: `81238ee fo3_ui: add twelfth block of 25 Setting initializers (f3blk_00ca0000, 0x00ca6750-0x00ca7050)`, parent 5094afb, working tree clean.
- Verdict: **CHECK-PASS**

## Transfer / hash verification

- Route: PC `git archive --format=tar` of 81238ee → single tar `A:\tmp\ck-ca12-81238ee.tar`, scp (inline quoted options) to VM scratch `~/workspace/openfallout3/step2-scratch-ck-ca-12/`, waited for transfer completion before extracting.
- Tar size: 10,229,760 bytes (PC and VM agree).
- SHA-256 PC: `0F98E94E00B9409A3BCB601899E8DF0752ADFEA76970E8F2767691A2B7564EAC`
- SHA-256 VM: `0f98e94e00b9409a3bcb601899e8df0752adfea76970e8f2767691a2b7564eac`
- Hash verification: **MATCH**.

## Build environment

- VM, rustc/cargo 1.99.1 invoked from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH.
- Runs serialized under `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` in the scratch dir.
- Logs: `step2-scratch-ck-ca-12/check.log`, `step2-scratch-ck-ca-12/test.log`.

## Results

- `cargo check -p fo3_ui`: **PASS** (exit 0).
- `cargo test -p fo3_ui` (full crate suite): **65 passed / 0 failed** total
  - unit tests (src/lib.rs): 62 passed / 0 failed
  - tests/golden_formulas.rs: 1 passed / 0 failed
  - tests/golden_real_data.rs: 2 passed / 0 failed
  - doc-tests: 0 passed / 0 failed
- This exactly matches the expected baseline at this commit: 65 passed / 0 failed (63 at 5094afb + CA-12's 2 new tests).
- CA-12's 2 new tests both present and passing:
  - `setting_collection::tests::register_inserts_each_twelfth_block_setting_once_and_lookup_finds_it`
  - `setting_collection::tests::twelfth_block_settings_carry_measured_names_and_value_bits`

## Warnings

- No warnings in fo3_ui or in the new CA-12 module.
- 2 pre-existing warnings in dependency crate fo3_esm (not in scope of this slice):
  - unused import `Read` — `crates/fo3_esm/src/records/image_space.rs:32`
  - variable does not need to be mutable — `crates/fo3_esm/src/records/dial.rs:471`

## Notes

- No code edited, ledger not flipped (per brief).
