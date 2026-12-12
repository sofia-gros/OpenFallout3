# S2-BATCH-LOADSAVE-T3-2 — PC batch build/test + ledger flip status
Lane: S2-BATCH-LOADSAVE-T3-2
Scope: ONLY 6 RA-PASSED rows @ fae132c4eea37f88129a2f9c54bb71ec65d2eb80 (A:\Project\openfo3-s2-w13, port/s2-w13)
Flip list: G007 00b46530; G060 008b1ee0, 008b2e90, 008b6310, 008cd8b0; G061 008c3180
Excluded (RA FAIL, do NOT flip): 008b19a0, 008b3c60
Stage: DONE 2026-12-05 ~12:00 JST
Build (snapshot A:\tmp\s2snap-w13, target A:\tmp\s2t-snap-w13, jobs=3): cargo check -p fo3_nif exit 0; cargo test -p fo3_nif exit 0 — 71 passed / 0 failed, doc-tests 0/0. Logs: A:\tmp\s2-batch-t3-2-check.log, A:\tmp\s2-batch-t3-2-test.log.
Tripwire: CLEAN — 71/0 is the expected count (not the 60/0 stale signature). Slice tests present+ok in log: bs_ordered_node_load_reads_static_bound_only_above_version_23, blend_interpolator_load_{modern,mid,legacy}*, blend_interpolator_save_*, blend_accum_transform_{load,save}*, color_data_load_*, bool_data_load_*, pos_data_load_*, spec_table_covers_sixty_seven_rows.
Ledger flips (this batch only): G007 00b46530; G060 008b1ee0, 008b2e90, 008b6310, 008cd8b0; G061 008c3180 — each verdict field (field 5 of 8) set to 合格, all 8 fields preserved.
Pre/post counts (this batch's files only): G007 0 -> 1, G060 28 -> 32, G061 87 -> 88 — all match coordinator baselines/targets.
Excluded RA-FAIL rows verified untouched: 008b19a0, 008b3c60.
Pre-flip ledger baselines (verdict = field 5): G007=0, G060=28, G061=87 — match coordinator baselines exactly.
PC pre-check: no cargo.exe/rustc.exe running (snapshot dir free); worktree HEAD = fae132c4eea37f88129a2f9c54bb71ec65d2eb80, clean.
Telemetry pre-build: RAM 30.2% used, GPU temp 37 C (nvidia-smi), A: free 109.5 GB, C: free 31.6 GB.
Snapshot: git archive fae132c -> A:\tmp\s2snap-w13 (378 files), all mtimes reset to 2026-12-05 11:55:20. Target A:\tmp\s2t-snap-w13, CARGO_BUILD_JOBS=3.
Gate grep: 1 hit for "disclosed" (RA line 42: lane's two disclosed fixture corrections, TEST-side only, confirmed; concerns Blend Load legacy/mid fixtures = EXCLUDED rows 008b19a0/008b3c60, production code matches binary). No hit bears on any of the 6 flip rows. GATE CLEAR for all 6.
