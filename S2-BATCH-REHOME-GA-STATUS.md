# S2-BATCH-REHOME-GA — PC snapshot batch for REHOME-GA re-point

Lane: S2-BATCH-REHOME-GA
Started: 2026-12-05 15:45 JST
Scope: Build/test commit 36d8dce4bbf2477850ef6c9d2fa513740e1f10db on branch port/s2-w33 (worktree A:\Project\openfo3-s2-w33), crate fo3_gamebryo_core, from a git-archive snapshot in A:\tmp\s2snap-w33 (target A:\tmp\s2t-snap-w33). NO ledger edits.
Purpose: PASS validates re-pointing the evidence basis of 50 already-flipped ledger-S001 rows (listed in S2-REHOME-GA-IMPL-STATUS.md) from w27 commit 333da37 to re-homed commit 36d8dce. Excluded (NOT re-pointed): ledger-S001 lines 276, 279, 468, 579 (pointer-flattened; flips stay on w27 basis).
Evidence chain on record: S2-REHOME-GA-IMPL-STATUS.md (impl), S2-RA-REHOME-GA-STATUS.md (independent re-audit PASS 50/50 + exclusions 4/4 JUSTIFIED), S2-CK-REHOME-GA-STATUS.md (VM cargo check PASS).

## Gate result
UNPROVEN-MARKER GATE: PASS. RA file: zero hits. IMPL file: one hit — line 133 "pointer fields modelled as u32 handles (Package package_data, Script script, RagDollData data, ...)" — this is exactly RA seam S1 (handle convention for pointer-payload rows), explicitly judged NON-BLOCKING in S2-RA-REHOME-GA-STATUS.md with reasons (int6-wide convention the re-home was ordered to build on; the projected field is in every case the field canon's +0xC holds). Per brief, S1–S3 do not block. No other hits bearing on the 50 rows.

## Telemetry (2026-12-05 ~15:47 JST, before build)
- RAM free: 62.1%
- GPU: 39 C, 1591 MiB / 8188 MiB used
- A: free 104.2 GB; C: free 30.9 GB (both >= 30 GB floor; C: noted close to floor, build target dir is on A:)
- Worktree A:\Project\openfo3-s2-w33 HEAD = 36d8dce4bbf2477850ef6c9d2fa513740e1f10db, clean (0 dirty lines)
- Foreign lock present: A:\tmp\s2snap-w31.batch-gen-acc-1r.lock (different snapshot dir w31, another lane — does not cover s2snap-w33; my lock written for w33)

## The 7 ga_accessor_tests (from committed extra_data.rs, verified by name pre-build)
accessor_table_covers_every_row; every_accessor_returns_planted_field_value; every_accessor_returns_zero_when_type_absent; lookup_walks_past_nonmatching_entries; presence_flag_gates_the_lookup; type_beyond_lookup_flag_limit_is_absent; inlined_object_payloads_have_no_dword_projection

## Build
- Script: A:\Project\openfo3-re\staging\batch-rehome-ga.ps1 (ASCII-only; SHA-256 4f1b13ab52949c8d6d228f13b01341ce00fca08b5089977df537a07de34fd5de, verified identical VM/PC)
- Lock: A:\tmp\s2snap-w33.batch-rehome-ga.lock written before extraction
- Launched detached via WMI Win32_Process.Create, PID 23356, ~15:50 JST. Log: A:\tmp\s2batch-rehome-ga.log; done marker: A:\tmp\s2batch-rehome-ga.done
- Snapshot: git archive of 36d8dce -> A:\tmp\s2snap-w33, all mtimes reset to now; CARGO_TARGET_DIR=A:\tmp\s2t-snap-w33; CARGO_BUILD_JOBS=3

## Stages
- [x] Unproven-marker gate on RA + IMPL status files — PASS (see above)
- [x] Telemetry (RAM %, GPU temp, A:/C: free >= 30 GB)
- [x] Snapshot build/test via prepared .ps1 (WMI detached), lock A:\tmp\s2snap-w33.batch-rehome-ga.lock — DONE ~15:52 JST; lock removed after completion
- [x] Tripwire: cargo check exit 0; cargo test -p fo3_gamebryo_core 0 failures; 7 ga_accessor_tests present by name; total 29 passed (22 pre-existing + 7 new)
- [x] Re-point statement recorded (on PASS) / failure recorded (on FAIL)

## Result: PASS
From A:\tmp\s2batch-rehome-ga.log (snapshot of commit 36d8dce in A:\tmp\s2snap-w33, target A:\tmp\s2t-snap-w33, CARGO_BUILD_JOBS=3):
- ARCHIVE_EXIT=0, TAR_EXIT=0 (git archive extraction clean)
- CHECK_EXIT=0 — cargo check -p fo3_gamebryo_core exit 0. Only warning: the pre-existing `value assigned to world is never read` in geometry.rs (unchanged file), exactly as recorded by S2-CK-REHOME-GA; no warnings in the changed extra_data.rs. (Two "NativeCommandError / FullyQualifiedErrorId" lines in the log are PowerShell stderr-redirection noise around cargo's own stderr, not failures — both cargo exit codes are 0.)
- TEST_EXIT=0 — cargo test -p fo3_gamebryo_core: **29 passed; 0 failed** (plus a 0-test harness line, also ok). Total 29 = 22 pre-existing + 7 new, as expected at 36d8dce — snapshot binary is NOT stale.
- All 7 ga_accessor_tests present BY NAME in the log, each `... ok`:
  accessor_table_covers_every_row; every_accessor_returns_planted_field_value; every_accessor_returns_zero_when_type_absent; lookup_walks_past_nonmatching_entries; presence_flag_gates_the_lookup; type_beyond_lookup_flag_limit_is_absent; inlined_object_payloads_have_no_dword_projection.

## RE-POINT STATEMENT (PASS)
The 50 rows listed in S2-REHOME-GA-IMPL-STATUS.md (ledger-S001 lines 273, 274, 275, 280, 281, 283, 284, 285, 293, 294, 295, 316, 343, 360, 363, 364, 365, 371, 373, 379, 380, 383, 395, 397, 399, 400, 403, 420, 421, 422, 424, 427, 429, 432, 439, 440, 442, 444, 448, 450, 452, 454, 456, 471, 475, 489, 498, 582, 584, 588) now stand on commit **36d8dce4bbf2477850ef6c9d2fa513740e1f10db**, with evidence chain S2-REHOME-GA-IMPL-STATUS.md + S2-RA-REHOME-GA-STATUS.md (independent re-audit PASS 50/50) + S2-CK-REHOME-GA-STATUS.md (VM cargo check PASS) + this batch S2-BATCH-REHOME-GA-STATUS.md (PC snapshot build/test PASS), **superseding commit 333da37 (w27) as the evidence basis for those 50 rows**.
Ledger-S001 lines **276, 279, 468, 579 are NOT re-pointed** — their flips remain on the w27 basis (pointer-flattened exclusions, RA-justified).
No ledger edits were made by this lane.

## Log
- 15:45 JST: lane started; status file created; reading evidence files + running unproven-marker gate.
- ~15:47 JST: gate PASS (sole hit = RA seam S1, non-blocking); telemetry OK; w33 HEAD verified 36d8dce, clean; lock written.
- ~15:50 JST: snapshot build/test launched via WMI (PID 23356), script SHA-256 verified.
- ~15:52 JST: build/test finished; tripwire verified from full log (CHECK_EXIT=0, TEST_EXIT=0, 29 passed / 0 failed, 7/7 ga_accessor_tests by name); lock removed; re-point statement recorded.
