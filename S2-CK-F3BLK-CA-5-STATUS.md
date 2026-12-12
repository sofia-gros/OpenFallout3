# S2-CK-F3BLK-CA-5 — VM cargo-check lane (fo3_ui)

- Target: PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05
- Named commit: ac61b45b4f1a7074ab9c2c549b6c0b5236a12224 (archived this, not HEAD)
- Crate: fo3_ui
- Started: 2026-12-05 07:30 JST — Finished: 2026-12-05 JST
- Status: DONE — CHECK-PASS

## Commit verification
- `git cat-file -t ac61b45b…` on PC → `commit` (exists).
- `git log -1`: `ac61b45b4f1a7074ab9c2c549b6c0b5236a12224 fo3_ui: add fifth block of 25 Setting initializers (0x00ca25b0-0x00ca2eb0)`
- PC worktree branch = `port/s2-w05`; HEAD at check time = the named commit itself.

## Transfer
- PC: `git archive --format=tar -o A:\tmp\ck-f3blk-ca-5.tar ac61b45b…`
- PC SHA-256 (certutil): d331f31dc2ab9ca914a99547ee8a0cf02847d81cfe35fcc8154ab2a2d7bf20f9
- Single-file scp (options inline+quoted) → ~/workspace/openfallout3/step2-scratch-ck-f3blk-ca-5/ck-f3blk-ca-5.tar (10,127,360 bytes); scp completed before extraction.
- VM SHA-256: d331f31dc2ab9ca914a99547ee8a0cf02847d81cfe35fcc8154ab2a2d7bf20f9 — MATCH.

## cargo check (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=<scratch>/target, rustc/cargo 1.99.1)
- `cargo check -p fo3_ui` → **PASS** (exit 0, Finished in 17.85s).
- fo3_ui itself: zero warnings. Only warnings were 2 pre-existing fo3_esm warnings (unused import `Read` in records/image_space.rs:32; unused `mut` in records/dial.rs:471).

## Scoped tests (same flock/target)
- `cargo test -p fo3_ui setting_collection` → exit 0.
- lib unittests: **15 passed; 0 failed; 0 ignored; 33 filtered out** (includes the two new fifth-block tests: `fifth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_fifth_block_setting_once_and_lookup_finds_it`).
- Integration binaries golden_formulas / golden_real_data: 0 matched by the filter (1 and 2 filtered out respectively).
- Independent totals agree with the implementation record in S2-W3-F3BLK-CA-5-STATUS.md (15 passed; slice 4 had 13, +2 new).

## Notes
- No ledger row flipped. No pushes / no GitHub writes. No flagged-output stops occurred.
