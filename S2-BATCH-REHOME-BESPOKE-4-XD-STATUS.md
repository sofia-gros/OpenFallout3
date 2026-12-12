# S2-BATCH-REHOME-BESPOKE-4-XD STATUS

Lane: S2-BATCH-REHOME-BESPOKE-4-XD
Slice commit: 9be18615a7103f02d79567ff987f26c068c95611 on branch port/s2-w56 (worktree A:\Project\openfo3-s2-w56; parent = int6 @ 0865b66c5718b03d8a08e8b45982f57b573be767)
Rows (ledger-S001): L434, L543, L544, L545, L546 — all already 合格 (flipped on w27 basis); re-point basis to int6 lineage.
No ledger edits, no code changes in this batch.

## Stage log
- [started 2026-12-05 20:26 JST] Status file created. Reading CK precondition, RA record, ledger verification next.
- CK precondition at first read: NOT yet PASS — records "running cargo check under flock" (HEAD verified, archive SHA-256 matched). Per protocol: wait and re-read.
- RA record: 5 PASS / 0 FAIL. Proceeding with unproven-marker gate and ledger verification while CK runs.
- UNPROVEN-MARKER GATE: PASS (non-blocking only). Grep hits are only in RA "Disclosed / modelled elements" section: callees 0x40ecb0 / 0x40a4c0 modelled — explicitly NON-BLOCKING per RA-B4 gate item 2 / analysis §7.1-§7.2, re-judged in record; L434 inherited ≥5 fall-through = UB class per owner 2026-12-05 ruling (§7.5). Record states "No other unproven or modelled elements in these 5 rows." No blocking marker on any of the 5 rows.
- LEDGER GATE: PASS. VM read-only awk on ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv: L434 (0x0040d110), L543 (0x00410b60), L544 (0x00410bb0), L545 (0x00410c10), L546 (0x00410c70) — all field 5 = 合格.
- Watchdog: waiting for CK-REHOME-BESPOKE-4-XD to record PASS before snapshot build.
- CK PRECONDITION: PASS. S2-CK-REHOME-BESPOKE-4-XD-STATUS.md records Result: PASS, cargo check exit 0, archive SHA-256 matched both sides (F2C5D57D...ED23A), blob identity MATCH (extra_data.rs 6e665e530f832aa71e8259a5c417df95a411ca8b).
- Snapshot stage started: script staged at step2-scratch-batch-rhb4xd/staging/snap_rhb4xd.ps1 -> A:\Project\openfo3-re\staging; snapshot A:\tmp\s2snap-w56, target A:\tmp\s2t-snap-w56, lock A:\tmp\s2snap-w56.lock-rhb4xd, CARGO_BUILD_JOBS=2.

## SNAPSHOT BUILD/TEST (PC, Improvement #20) — PASS
- W56_HEAD before == after == 9be18615a7103f02d79567ff987f26c068c95611, worktree clean (0 status lines).
- Archive: git -c core.autocrlf=false archive -o A:\tmp\s2snap-w56.tar (FILE form) of 9be18615, ARCHIVE_EXIT=0; extracted to A:\tmp\s2snap-w56, TAR_EXIT=0; ALL extracted file mtimes reset to now (MTIMES_RESET_DONE). Lane lock A:\tmp\s2snap-w56.lock-rhb4xd created before extraction, removed on completion (LOCK_REMOVED).
- Snapshot blob: extracted extra_data.rs git hash-object = 6e665e530f832aa71e8259a5c417df95a411ca8b == canonical/CK blob. MATCH.
- Telemetry BEFORE: RAM free 22.18 GB, A: 72.49 GB free, C: 32.49 GB free (both >= 30 GB floors), GPU 44.41 C (nvidia-smi temp/power line "44.41, [N/A], 1111 MiB" = temp 44C, mem 1111 MiB).
- Telemetry MID: RAM free 22.15 GB, A: 72.46 GB, C: 32.49 GB, GPU 44.44 C / 1111 MiB.
- Telemetry AFTER: RAM free 22.21 GB, A: 72.08 GB, C: 32.48 GB, GPU 44.36 C / 1111 MiB.
- Note: proc-check before run showed another lane's cargo test -p fo3_esm (pid 4620) running against its own tree; it did not touch this lane's snapshot/target dirs (isolated A:\tmp\s2snap-w56 / A:\tmp\s2t-snap-w56).
- cargo test -p fo3_gamebryo_core (CARGO_BUILD_JOBS=2, target A:\tmp\s2t-snap-w56): CARGO_EXIT=0, log A:\tmp\s2snap-w56-test.log on PC; local run log step2-scratch-batch-rhb4xd/snap-run.log.

## TRIPWIRE — PASS
- Exactly **293 passed / 0 failed** (not the 288 baseline/stale signature).
- All 5 named tests present in the log, each "... ok":
  - extra_data::rehome_bespoke4_xd_tests::state_outputs_for_type_30_default_then_follow_entry_state ... ok
  - extra_data::rehome_bespoke4_xd_tests::set_byte_for_type_14_stores_creates_and_removes ... ok
  - extra_data::rehome_bespoke4_xd_tests::add_bits_to_byte_for_type_14_ors_with_default_one ... ok
  - extra_data::rehome_bespoke4_xd_tests::clear_bits_from_byte_for_type_14_ands_with_default_one ... ok
  - extra_data::rehome_bespoke4_xd_tests::set_dword_at_1_for_type_14_stores_creates_and_removes ... ok

## RE-POINT RECORD (basis move)
The 5 rows' evidence basis moves from the w27 lineage to the int6 lineage @ **9be18615a7103f02d79567ff987f26c068c95611** (branch port/s2-w56, parent int6 @ 0865b66c5718b03d8a08e8b45982f57b573be767):
- L434 (0x0040d110) state_outputs_for_type_30
- L543 (0x00410b60) set_byte_for_type_14
- L544 (0x00410bb0) add_bits_to_byte_for_type_14
- L545 (0x00410c10) clear_bits_from_byte_for_type_14
- L546 (0x00410c70) set_dword_at_1_for_type_14
Evidence chain: RA-REHOME-BESPOKE-4-XD PASS 5/0 + CK-REHOME-BESPOKE-4-XD PASS (cargo check exit 0, blob identity MATCH) + this batch's PC snapshot test 293/0 with all 5 named tests ok. NO ledger edits made by this lane. Coordinator updates the re-pointed total (434 -> 439) from this report.

## Stage log (final)
- [x] Status file first; CK PASS confirmed; RA 5/0; unproven-marker gate PASS (non-blocking only); ledger gate PASS (all 5 field5 = 合格).
- [x] Snapshot build/test PASS; tripwire PASS; basis move recorded above. DONE.
- Flags: none in this lane. No tool result was flagged.
