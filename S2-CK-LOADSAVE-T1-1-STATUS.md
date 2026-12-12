# S2-CK-LOADSAVE-T1-1 — VM cargo-check pre-check: Load/SaveBinary Tier-1 slice 1

- Lane: S2-CK-LOADSAVE-T1-1
- Commit checked: 71793f8818f753c8d5067ec49b6e50a97cc1d6ca
  - PC HEAD confirmed same; subject: `fo3_nif: NiObject Load/SaveBinary Tier-1 slice 1 (12 rows, G060)`
  - Parent in log: da8c8fe (nistream.cpp impl, 3 tests baseline lineage)
- Source repo (PC): A:\Project\openfo3-s2-w13 (w13 lineage)
- Verdict: **CHECK-PASS**

## Transfer / hash verification

- Method: PC `git archive --format=tar` of the commit to `A:\tmp\ck-loadsave-t1-1.tar`, single-file scp to VM (options inline/quoted, never in a variable), waited for scp completion before extracting.
- Tar size: 10,158,080 bytes (PC Get-Item Length = VM ls size, identical)
- PC SHA-256: `15AE5007B130294B3BC2088FE756D051CDD38775DCBAEC02AEFA630A6001F152`
- VM SHA-256: `15ae5007b130294b3bc2088fe756d051cdd38775dcbaec02aefa630a6001f152`
- Hash verification: **MATCH**
- Scratch: `~/workspace/openfallout3/step2-scratch-ck-loadsave-t1-1/` (src/, target/, check.log, test.log, ck-loadsave-t1-1.tar)

## Toolchain / execution conditions (VM)

- rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 (5f94df478 2026-08-27), invoked from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH (~/.cargo/bin shims absent on this VM, as briefed)
- Serialized under `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` in the scratch dir

## cargo check -p fo3_nif

- Exit: 0 — `Finished dev profile`
- Warnings: none (no `warning` lines in check.log)

## cargo test -p fo3_nif (full crate suite)

- Exit: 0
- **Exact counts: 13 passed / 0 failed / 0 ignored / 0 measured-filtered** (lib unittests), plus Doc-tests 0 passed / 0 failed
- This **exactly matches the expected baseline**: 13 passed / 0 failed (3 at da8c8fe + 10 new)
- Pre-existing 3: `blocks::bhk::tests::test_half_to_f32`, `blocks::shader::tests::test_alpha_property_flags`, `header::tests::test_nif_header_roundtrip` — all ok
- New 10 in `stream_load_save::tests` — all ok:
  - blend_quaternion_load_reads_base_then_four_floats
  - blend_point3_save_writes_base_then_three_floats
  - bspline_float_load_reads_value_then_handle
  - bspline_transform_round_trip_preserves_order
  - bspline_point3_round_trip
  - comp_color_save_writes_eight_bytes_after_base
  - comp_point3_and_comp_float_load_read_two_float_pairs
  - spec_table_covers_twelve_rows_with_unique_vas
  - comp_transform_load_reads_six_floats_after_base_chain
  - blend_quaternion_save_writes_base_then_four_floats

## Warnings in new module (stream_load_save.rs)

- None. No warnings in check or test output at all; `stream_load_save.rs` is 581 lines, contains exactly 10 `#[test]` functions, registered as `pub mod stream_load_save;` in lib.rs.

## Notes

- No code edited, ledger not flipped (per brief — pre-check only).
- No tool results were flagged in this lane.
