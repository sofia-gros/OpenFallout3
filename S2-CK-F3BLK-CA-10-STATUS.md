# S2-CK-F3BLK-CA-10 — VM cargo-check pre-check (F3BLK-CA-10, fo3_ui)

- Lane: S2-CK-F3BLK-CA-10
- Commit checked: 7959db21f153b07481996deece8d01f2f1eb4dac ("port S026 setting initializers CA-10: tenth block of 25 (0x00ca5490-0x00ca5d90)")
- Source: `git archive` from PC `A:\Project\openfo3-s2-w05` (HEAD verified = 7959db2 before archiving)
- Verdict: **CHECK-PASS**

## Tar transfer / hash verification
- PC tar: `A:\tmp\ck-ca10-7959db2.tar`, size 10,199,040 bytes
- PC SHA-256: `B001F6F8DE08339937A8192309D4B23C281E3A2CC81E84A83BC2166335A2BC59`
- VM SHA-256: `b001f6f8de08339937a8192309d4b23c281e3a2cc81e84a83bc2166335a2bc59`
- **Hash MATCH** (case-insensitive), size match. Transfer completed before extraction.
- Scratch: `~/workspace/openfallout3/step2-scratch-ck-ca-10/` (src/, target/ private CARGO_TARGET_DIR, check.log, test.log)

## cargo check -p fo3_ui
- Toolchain: rustc/cargo 1.99.1 from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH
- Run under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2
- Result: **PASS** (exit 0, Finished dev profile in 27.99s)

## cargo test -p fo3_ui (full crate suite)
- Result: **PASS** (exit 0)
- Unit tests (src/lib.rs): 58 passed / 0 failed
- tests/golden_formulas.rs: 1 passed / 0 failed
- tests/golden_real_data.rs: 2 passed / 0 failed
- Doc-tests: 0
- **Total: 61 passed / 0 failed / 0 ignored** — exactly matches expected baseline (59 at eac3d59 + CA-10's 2 new tests)
- CA-10 new tests, both ok:
  - `setting_collection::tests::tenth_block_settings_carry_measured_names_and_value_bits`
  - `setting_collection::tests::register_inserts_each_tenth_block_setting_once_and_lookup_finds_it`

## Warnings
- **No warnings in fo3_ui or in the new module** (`setting_collection` / CA-10 code): clean.
- Only warnings observed are 2 pre-existing warnings in the dependency crate `fo3_esm` (not this slice):
  - unused import `Read` — `crates/fo3_esm/src/records/image_space.rs:32`
  - variable does not need to be mutable — `crates/fo3_esm/src/records/dial.rs:471`

## Notes
- No code edited, ledger not flipped — check only, as briefed.
- No tool results were flagged during this lane.
