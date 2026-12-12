# S2-BATCH-GEN-S001-GE — PC snapshot batch status

Lane: S2-BATCH-GEN-S001-GE
Subject commit: d25330d168d89c11be3b83bd5e3619c1ba84ec54 (branch port/s2-w27, stacked on 1479609)
Crate: fo3_gamebryo_core
Started: 2026-12-05 16:13 JST

## Flip list (exactly 10 rows, ledger-S001.tsv, field 5 -> 合格 only)
Lines: 384, 396, 398, 401, 433, 443, 449, 451, 453, 455

## Ledger-S001 counts (this lane records ONLY its own flip list + ledger-S001)
- Coordinator baseline: 147 合格 (2026-12-05 16:08 JST)
- Pre-edit (own read): 147 合格 (matches coordinator baseline)
- Expected post-flip: 157
- Post-flip (own read): 157 合格 (exactly as expected)

## Progress
- [x] Step 1: UNPROVEN-MARKER GATE — grep hits analysed: RA "unmodelled coherence seam" (lock, same as GA/GB) and "disclosed model of the undefined remainder" (type-55 dword 1) are explicitly judged PASS / non-blocking in RA Audits 1.7, 2, 4, 5 with reasons; impl "modelled by" refers to RA-proven seams. No other hit bearing on these 10 rows. GATE PASS.
- [x] Step 2: Snapshot build setup — script A:\Project\openfo3-re\staging\batch-gen-s001-ge.ps1 SHA-256 696a3f7b9ea5f1f14308c4c7eca2dfe8f496303b9cd7ec0ac4cb075b187c9416 (PC hash verified identical). Launched via WMI Win32_Process.Create, PID 4056, RET=0. Snapshot A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, CARGO_BUILD_JOBS=3, mtimes reset to now after extraction, lane lock A:\tmp\s2snap-w27.lock-batch-gen-s001-ge (written and removed on completion, per main log). Telemetry before: RAM free 19.9/31.92 GB, A: 101.17 GB free, C: 30.87 GB free (>=30.5 OK), GPU 1591/8188 MiB, 2%. Mid-run: RAM free 20.03 GB, A: 101.17 GB, C: 30.87 GB, GPU unchanged.
- [x] Step 3: cargo check exit 0; cargo test exit 0. TRIPWIRE PASS: 38 passed / 0 failed, all 6 new G-E tests present by name and ok (set_or_create_table_covers_every_row, every_setter_creates_entry_with_value_when_absent, every_setter_appends_created_entry_at_tail, every_setter_overwrites_existing_entry_in_place, every_setter_with_zero_removes_entry, type_55_created_entry_has_zeroed_second_dword). Check/test logs carry only pre-existing warnings (manifest unused dependencies slotmap/thiserror; reserved_noops fn-pointer comparison in test code) — none in the changed file extra_data.rs.
- [x] Step 4: Flipped the 10 rows (field 5 -> 合格 only). Post-flip ledger-S001 = 157 合格 exactly. Byte-diff vs own pre-flip copy (scratch/ledger-S001-pre.tsv): exactly lines 384, 396, 398, 401, 433, 443, 449, 451, 453, 455 changed, field 5 only (verified programmatically, diffs==[field5]), NF=8 on all 10 rows, total line count unchanged (844).

## RESULT: PASS — batch complete, 10 rows flipped, ledger-S001 147 -> 157.
