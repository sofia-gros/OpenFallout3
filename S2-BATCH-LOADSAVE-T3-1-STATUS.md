# S2-BATCH-LOADSAVE-T3-1 Status

- Lane: S2-BATCH-LOADSAVE-T3-1 (PC batch build/test + ledger flip, OpenFallout3 STEP 2)
- Audited commit: ceb64eebb6a691be301328f73b7f390131d5ef97 (w13 lineage, crate fo3_nif)
- Scope: 10 rows Load/SaveBinary Tier-3 slice 1
- Started: 2026-12-05 11:43 JST — Finished: 2026-12-05 ~11:52 JST
- Result: **PASS — build/test green at snapshot, gate clean, 10 rows flipped**

## Unproven-marker gate (binding)
- Grep of S2-RA-LOADSAVE-T3-1-STATUS.md for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named
- Result: **ZERO hits** (matches coordinator's grep). RA verdict on record: PASS 10/10; CK PASS.

## Build protocol (archive snapshot, never live worktree)
- Pre-check: PC cargo/rustc running was a fo3_viewer release build in A:\Project\openfo3-int6 — NOT in the s2snap-w13 snapshot dir, so no serialization wait required.
- Script: A:\Project\openfo3-re\staging\s2batch-loadsave-t3-1-build.ps1 (ASCII-only, staged via scp with inline quoted options; local copy ~/workspace/openfallout3/s2batch-loadsave-t3-1-build.ps1)
- `git archive` of ceb64ee from A:\Project\openfo3-s2-w13 extracted to A:\tmp\s2snap-w13 (378 files); `git rev-parse` in-script confirmed full hash ceb64eebb6a691be301328f73b7f390131d5ef97.
- ALL extracted files' mtimes RESET TO NOW before building (stale-binary trap guard).
- Target dir A:\tmp\s2t-snap-w13, CARGO_BUILD_JOBS=3, cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless.
- Note: first launch via Start-Process from the SSH session did not persist; relaunched via an attached background SSH session, which ran to completion. No flagged-output interruptions.

## Telemetry (PC)
- Before (11:46:15 JST): RAM 32.3% used, GPU temp ~37 C (nvidia-smi csv), A: free 109.6 GB, C: free 31.6 GB (earlier pre-check: RAM 30.8%, A 109.7 GB, C 31.6 GB)
- Mid (after check): RAM 30.3%, GPU ~37 C, A 109.6 GB, C 31.6 GB
- After: RAM 31.2%, GPU ~37 C, A 109.6 GB, C 31.6 GB — all within safe lines, both drives above the 30 GB floor.

## Build/test result (logs on PC: A:\tmp\s2batch-loadsave-t3-1-main.log / -check.log / -test.log)
- `cargo check -p fo3_nif`: **PASS (CHECK_EXIT=0)** — 1 pre-existing manifest warning (unused dependency fo3_gamebryo_core), no errors.
- `cargo test -p fo3_nif`: **PASS (TEST_EXIT=0)** — **60 passed / 0 failed**; doc-tests 0.
- TRIPWIRE: expected 60/0 — **MET exactly**. Not the 50/0 stale-binary signature. fo3_nif recompiled from the snapshot (Compiling fo3_nif in log); speed explained by warm shared snapshot target for dependencies.
- All 10 new T3-1 tests present and ok in the log:
  - blend_point3_load_sets_value_valid_only_off_sentinel (008cfa70)
  - blend_color_load_sets_value_valid_only_off_sentinel (008d0080)
  - blend_color_save_writes_base_then_four_floats (008cfc60)
  - interp_controller_load_gates_flag_byte_by_version (008a8500)
  - float_interpolator_load_reads_value_then_resolves_data (008b69e0)
  - psys_modifier_ctlr_load_chains_and_selects_string_reader (008d0e00)
  - version_check_wrapper_runs_epilogue_only_below_gate (00b46b80)
  - quat_transform_load_applies_validity_bytes_only_below_gate (008afe80)
  - single_interp_controller_load_gates_resolution_by_version (008b2710)
  - timed_text_entry_load_reads_time_then_selects_string_reader (008d1480)

## Flip (field 5 only, 8 fields/row preserved, verified post-edit)
Flip list (exactly the 10 scoped rows):
- ledger-G060.tsv: 008cfa70, 008d0080
- ledger-G041.tsv: 008cfc60
- ledger-G061.tsv: 008a8500, 008b69e0, 008d0e00, 00b46b80
- ledger-G062.tsv: 008afe80, 008b2710, 008d1480

Per-ledger pre/post pass counts (field 5 = pass mark), coordinator baselines matched pre-edit exactly:
- G060: 26 -> 28 (+2)
- G041: 0 -> 1 (+1)
- G061: 83 -> 87 (+4)
- G062: 0 -> 3 (+3)
Deltas total exactly the 10 flipped rows; no other rows touched. All rows in all four ledgers still have exactly 8 fields.
