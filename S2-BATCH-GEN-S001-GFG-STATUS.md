# S2-BATCH-GEN-S001-GFG — PC snapshot batch status

Lane: S2-BATCH-GEN-S001-GFG
Subject commit: 231cf08a8049c3616e7cd7b7c3b5f24fb049df6a (branch port/s2-w27, stacked on d25330d)
Crate: fo3_gamebryo_core
Started: 2026-12-05 16:19 JST

## Flip list (exactly 16 rows, ledger-S001.tsv, field 5 -> 合格 only)
G-F: 346 (0x0040bb20), 351 (0x0040bbe0), 352 (0x0040bbf0), 355 (0x0040bc40), 356 (0x0040bc60), 357 (0x0040bc70), 358 (0x0040bc80), 562 (0x004117d0)
G-G: 524 (0x0040fce0), 563 (0x004117e0), 564 (0x00411800), 566 (0x00411870), 587 (0x00412250), 598 (0x00413160), 599 (0x00413180), 601 (0x00413250)

## Ledger-S001 counts (this lane records ONLY its own flip list + ledger-S001)
- Coordinator baseline: 157 合格 (2026-12-05 16:15 JST)
- Pre-edit (own read): 157 合格 (matches coordinator baseline)
- Expected post-flip: 173
- Post-flip (own read): 173 合格 (exactly as expected)

## Progress
- [x] Step 1: UNPROVEN-MARKER GATE — PASS. RA hits ("unmodelled coherence seam", delete-flag-0 branch) are in RA's explicit "Non-blocking seams (named, do not change any verdict)" section (a)(b)(c) with reasons, plus Audit 3 PASS ("unmodelled exactly as claimed, unreachable from these rows"). Impl hits are the same seams. No other hit bearing on these 16 rows.
- [x] Ledger VA verification: all 16 lines' field 1 == flip-list VA, field 5 was 関数がない未実装, NF=8 on all rows, total 844 lines.
- [x] Step 2: Snapshot build — script A:\Project\openfo3-re\staging\batch-gen-s001-gfg.ps1 SHA-256 41cfdc6b6588ae3fb6e3021abbe5b1e9c59a6ae21137b993d4aadef1e736dec0 (PC hash verified identical). Launched via WMI Win32_Process.Create, PID 24528, RET=0. Snapshot A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, CARGO_BUILD_JOBS=3, mtimes reset to now after extraction, lane lock A:\tmp\s2snap-w27.lock-batch-gen-s001-gfg (written and removed on completion, per main log; no foreign lock present). Telemetry before: RAM free 20.7/31.92 GB, A: 100.22 GB free, C: 30.87 GB free (>=30.5 OK), GPU 1591/8188 MiB, 2%. Mid-run: RAM free 20.68 GB, A: 100.21 GB, C: 30.87 GB, GPU unchanged.
- [x] Step 3: cargo check exit 0; cargo test exit 0. TRIPWIRE PASS: 46 passed / 0 failed (not stale 38). All 8 new G-F/G-G tests present by name and ok: branched_accessor_table_covers_every_row, every_branched_accessor_returns_planted_field_value, every_branched_accessor_returns_zero_when_type_absent, every_remove_if_present_removes_only_its_type, remove_if_present_does_nothing_when_type_absent, remove_if_present_respects_presence_flag_gate, remove_if_present_removes_first_duplicate_and_clears_flag, remove_if_present_table_covers_every_row. Check warnings are pre-existing manifest warnings only (slotmap/thiserror unused dependencies), none in extra_data.rs.
- [x] Step 4: Flipped the 16 rows (field 5 -> 合格 only). Post-flip ledger-S001 = 173 合格 exactly. Byte-diff vs own pre-flip copy (scratch/ledger-S001-pre.tsv): exactly lines 346, 351, 352, 355, 356, 357, 358, 524, 562, 563, 564, 566, 587, 598, 599, 601 changed, field 5 only (verified programmatically, diffs==[field index 4]), NF=8 on all rows, total line count unchanged (844).

## RESULT: PASS — batch complete, 16 rows flipped, ledger-S001 157 -> 173.
