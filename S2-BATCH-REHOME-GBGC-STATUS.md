# S2-BATCH-REHOME-GBGC — STATUS (PC snapshot batch, re-point only)

Lane: S2-BATCH-REHOME-GBGC (OpenFallout3 STEP 2). Subject commit
788657548576c70451d1758ffe02f5c80d503638 (branch port/s2-w34), crate
fo3_gamebryo_core. NO new flips, NO ledger edits — deliverable is the
snapshot PASS + the re-point statement.

## Gate (protocol step 1) — PASS
grep of S2-RA-REHOME-GBGC-STATUS.md for unproven / modelled / modeled /
disclosed / not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named:
ZERO hits. RA verdict PASS 77/77, exclusion (line 685) JUSTIFIED; seams
S1–S7 all explicitly NON-BLOCKING in the RA record (S4 re-confirmed).

## Pre-build ledger verification (protocol step 2) — PASS
ledger-S001.tsv verdict-column recount (VM, 2026-12-05): **157 合格**.
All 77 re-point rows (G-B 36 + G-C 41, list in
S2-REHOME-GBGC-IMPL-STATUS.md) already read 合格; line 685 also 合格
(stays on w27 basis). This batch changes NO verdicts.

## Snapshot build/test — IN PROGRESS
- Telemetry before build (2026-12-05 ~16:22 JST): RAM free 63.3%;
  GPU 38 C, 1591 MiB / 8188 MiB; A: free 100.63 GB; C: free 30.87 GB
  (both >= 30 GB floor; C: above the 30.5 stop line).
- Worktree A:\Project\openfo3-s2-w34 HEAD =
  788657548576c70451d1758ffe02f5c80d503638, clean (0 dirty lines).
- Foreign lock present: A:\tmp\s2snap-w31.batch-gen-acc-4.lock
  (different snapshot dir w31, another lane — does not cover s2snap-w34;
  noted, not waited on). My lock A:\tmp\s2snap-w34.batch-rehome-gbgc.lock
  written before extraction; removed on completion.
- Script: A:\Project\openfo3-re\staging\batch-rehome-gbgc.ps1
  (ASCII-only; SHA-256
  b20ff2c003d2e9579a183c5a15bb678b71f5c4d7a860d5519c6e5ef636b14464,
  verified identical VM/PC). Launched via WMI Win32_Process.Create,
  PID 4056, ~16:24 JST. Log: A:\tmp\s2batch-rehome-gbgc.log;
  done marker: A:\tmp\s2batch-rehome-gbgc.done.
- Snapshot: git archive of 7886575 -> A:\tmp\s2snap-w34, all extracted
  mtimes reset to now; CARGO_TARGET_DIR=A:\tmp\s2t-snap-w34;
  CARGO_BUILD_JOBS=3. Stages: cargo check -p fo3_gamebryo_core, then
  cargo test -p fo3_gamebryo_core. Tripwire: 46 passed / 0 failed with
  the 14 gb_gc_rehome_tests present by name.

## Result: PASS (2026-12-05 ~16:26 JST)
From A:\tmp\s2batch-rehome-gbgc.log (snapshot of commit 7886575 in
A:\tmp\s2snap-w34, target A:\tmp\s2t-snap-w34, CARGO_BUILD_JOBS=3;
full log copy in step2-scratch-batch-rehome-gbgc/):
- ARCHIVE_EXIT=0, TAR_EXIT=0 (git archive extraction clean).
- CHECK_EXIT=0 — cargo check -p fo3_gamebryo_core exit 0. Warnings are
  the pre-existing ones only (geometry.rs `world` never read, fo3_esm,
  manifest slotmap); NO warning in the changed file extra_data.rs —
  consistent with S2-CK-REHOME-GBGC-STATUS.md.
- TEST_EXIT=0 — cargo test -p fo3_gamebryo_core: **46 passed;
  0 failed** (plus a 0-test harness line, also ok). TRIPWIRE MET:
  46 = 32 baseline at int6 2a18c2c + 14 new; snapshot binary NOT stale.
- All 14 gb_gc_rehome_tests present BY NAME in the log, each `... ok`:
  entry_table_covers_every_row; remove_table_covers_every_row;
  every_entry_accessor_returns_planted_entry;
  every_entry_accessor_returns_none_when_type_absent;
  every_remove_accessor_removes_only_its_type;
  remove_clears_presence_flag_even_when_entry_absent;
  remove_walks_chain_without_presence_flag_gate;
  remove_first_duplicate_still_clears_presence_flag;
  ctor_tables_cover_every_row; every_noarg_ctor_builds_zeroed_entry;
  every_arg_ctor_stores_its_argument;
  constructed_entries_are_found_by_lookup;
  new_variant_types_round_trip_through_list;
  teleport_ctor_row_is_not_claimed.
- Telemetry after run: RAM free 64.8%; GPU 37 C, 1591 MiB / 8188 MiB;
  A: free 100.2 GB; C: free 30.87 GB. Lock
  A:\tmp\s2snap-w34.batch-rehome-gbgc.lock removed on completion.
- Post-run ledger recount (VM): ledger-S001 STILL reads exactly
  **157 合格** — no ledger edits were made by this lane; the 合格 count
  did NOT change.

## RE-POINT STATEMENT (recorded on PASS, per analysis Q3)
"The 77 rows listed in S2-REHOME-GBGC-ANALYSIS-STATUS.md (ledger-S001 G-B lines 272, 289,
323, 324, 325, 326, 327, 328, 329, 330, 331, 332, 333, 334, 336, 338, 350, 437, 464, 465,
467, 469, 473, 477, 483, 485, 486, 487, 490, 491, 494, 496, 497, 500, 504, 505 and G-C
lines 215, 216, 218, 220, 222, 224, 226, 228, 229, 232, 672, 675, 676, 687, 691, 692, 694,
696, 698, 721, 728, 731, 734, 735, 737, 739, 740, 745, 747, 749, 750, 756, 761, 763, 765,
767, 769, 770, 771, 773, 785) now stand on commit 788657548576c70451d1758ffe02f5c80d503638 (branch
port/s2-w34, based on int6 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51), with evidence chain
S2-REHOME-GBGC-ANALYSIS-STATUS.md + S2-REHOME-GBGC-IMPL-STATUS.md + S2-RA-REHOME-GBGC-STATUS.md (independent re-audit) +
S2-CK-REHOME-GBGC-STATUS.md + S2-BATCH-REHOME-GBGC-STATUS.md (PC snapshot build/test PASS), superseding commits 291d55f
(G-B) and 7319068 (G-C) on port/s2-w27 as the evidence basis for those 77 rows.
Ledger-S001 line 685 (0x0041cf30, type 43 ExtraTeleport ctor) is NOT re-pointed — its
flip remains on the w27 basis (7319068), pointer-flattened exclusion, RA-justified in
this analysis (Q2). No ledger edits were made by the analysis lane."
(No ledger edits were made by this batch lane either.)

## Log
- ~16:18 JST: lane started; gate PASS (zero marker hits in RA record);
  pre-build ledger recount 157 合格, all 77 rows already 合格.
- ~16:22 JST: telemetry OK; w34 HEAD verified 7886575, clean; my lock
  written (foreign w31 lock noted, different snapshot dir).
- ~16:24 JST: snapshot build/test launched via WMI (PID 4056), script
  SHA-256 verified identical VM/PC.
- ~16:26 JST: build/test finished; tripwire verified from full log
  (CHECK_EXIT=0, TEST_EXIT=0, 46 passed / 0 failed, 14/14
  gb_gc_rehome_tests by name); lock removed; post-run ledger recount
  still 157 合格; re-point statement recorded.
