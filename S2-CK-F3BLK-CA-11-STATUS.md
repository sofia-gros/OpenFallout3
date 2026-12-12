# S2-CK-F3BLK-CA-11 — VM cargo-check pre-check — CHECK-PASS

- Lane: S2-CK-F3BLK-CA-11
- Slice: F3BLK-CA-11 @ 5094afb1c6c0c29f9934c82e29153ab326f57509 (fo3_ui, w05 lineage)
- PC HEAD verified via ssh-pc.sh: `5094afb fo3_ui: implement F3BLK-CA slice 11 Setting initializers (25 rows, 0x00ca5df0-0x00ca66f0)`; parent 7959db2 (CA-10)
- Method: PC `git archive` → single tar → scp (inline quoted options) → VM extract under ~/workspace/openfallout3/step2-scratch-ck-ca-11/src; cargo from rustup toolchain 1.99.1 bin on PATH, under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch dir. No code edited, ledger not flipped.

## Tar hash verification — MATCH
- PC SHA-256: C4790E94ED2380E9FC8A610DAA0CD2B0E21CB5F85B1DECFA99F40A474BED1DDF (10,219,520 bytes)
- VM SHA-256: c4790e94ed2380e9fc8a610daa0cd2b0e21cb5f85b1decfa99f40a474bed1ddf (10,219,520 bytes)
- Identical.

## cargo check -p fo3_ui — PASS
- Exit 0, Finished dev profile in 25.71s (log: step2-scratch-ck-ca-11/check.log)

## cargo test -p fo3_ui — PASS, exact baseline match
- Exit 0 (log: step2-scratch-ck-ca-11/test.log)
- Unit tests (src/lib.rs): 60 passed / 0 failed
- tests/golden_formulas.rs: 1 passed / 0 failed
- tests/golden_real_data.rs: 2 passed / 0 failed
- Doc-tests: 0
- **Total: 63 passed / 0 failed** — exactly the expected baseline (61 at 7959db2 + CA-11's 2 new tests: `eleventh_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_eleventh_block_setting_once_and_lookup_finds_it`, both ok)

## Warnings
- No warnings in fo3_ui or in the CA-11 module (crates/fo3_ui/src/setting_collection.rs).
- Only 2 pre-existing warnings in dependency fo3_esm (unrelated to CA-11):
  - unused import `Read` — crates/fo3_esm/src/records/image_space.rs:32
  - variable does not need to be mutable — crates/fo3_esm/src/records/dial.rs:471

## Verdict: CHECK-PASS (63 passed / 0 failed)
