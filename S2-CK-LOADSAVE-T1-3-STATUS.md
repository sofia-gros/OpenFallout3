# S2-CK-LOADSAVE-T1-3 — VM cargo-check pre-check: Load/SaveBinary Tier-1 slice 3

- Lane: S2-CK-LOADSAVE-T1-3
- Commit checked: ecc88e82b7911aa9c08fef95c1bc798731f59a83
  - PC HEAD confirmed exactly ecc88e8 (no FIX-LOADSAVE-DUP commit stacked on top at check time); subject: `fo3_nif: Load/SaveBinary Tier-1 slice 3 (7 rows: NiTransform, NiPSysVolumeEmitter, NiPSysCylinderEmitter, NiPSysBoxEmitter, NiPSysPlanarCollider, NiPSysDragModifier, NiPSysEmitterCtlr)`
  - Archived the NAMED commit ecc88e8 via `git archive`, not HEAD (they coincided).
- Source repo (PC): A:\Project\openfo3-s2-w13 (w13 lineage)
- Verdict: **CHECK-PASS**

## Transfer / hash verification

- Method: PC `git archive --format=tar` of ecc88e8 to `A:\tmp\ck-ls-t13.tar`, single-file scp to VM (options inline/quoted, never in a variable), waited for scp completion before extracting.
- Tar size: 10,178,560 bytes (PC Get-Item Length = VM ls size, identical)
- PC SHA-256: `8E5B3F2A7FEA4A038BEDD0837DF2135C0DD722DC8C3E89AAF058076B006906FA`
- VM SHA-256: `8e5b3f2a7fea4a038bedd0837df2135c0dd722dc8c3e89aaf058076b006906fa`
- Hash verification: **MATCH**
- Scratch: `~/workspace/openfallout3/step2-scratch-ck-ls-t13/` (src/, target/, check.log, test.log, ck-ls-t13.tar)

## Toolchain / execution conditions (VM)

- rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 (5f94df478 2026-08-27), invoked from `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH
- Serialized under `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` in the scratch dir
- No PC builds/tests run by this lane; no code edits; no ledger flips.

## cargo check -p fo3_nif

- Exit: 0 — `Finished dev profile` in 29.82s
- Warnings: none (0 `warning` lines in check.log)

## cargo test -p fo3_nif (full crate suite)

- Exit: 0
- **Exact counts: 32 passed / 0 failed / 0 ignored / 0 measured / 0 filtered out** (lib unittests), plus Doc-tests 0 passed / 0 failed
- This **exactly matches the expected count**: 32 passed / 0 failed
- All 32 tests ok, including the slice-3 tests:
  - transform_load_reads_matrix_then_translation_then_scale_without_base
  - volume_emitter_load_is_base_then_epilogue
  - cylinder_emitter_load_reads_radius_then_height_after_volume_chain
  - box_emitter_load_reads_width_height_depth_after_volume_chain
  - planar_collider_load_reads_fields_after_base_and_epilogue
  - drag_modifier_load_reads_direction_then_three_floats_after_epilogue
  - psys_emitter_ctlr_load_is_base_then_epilogue
  - spec_table_covers_thirty_one_rows_with_unique_vas
- Warnings: none (0 `warning` lines in test.log)

## Notes

- No tool results were flagged in this lane.
- Pre-check only — verdict is CHECK-PASS for commit ecc88e8.
