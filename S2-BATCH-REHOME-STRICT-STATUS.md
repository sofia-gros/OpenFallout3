# S2-BATCH-REHOME-STRICT — PC snapshot verification + RECORD-ONLY re-point (STRICT-CTOR, 26 rows)

Lane: S2-BATCH-REHOME-STRICT (record-only; NO ledger edits, NO flips, no code changes)
Started: 2026-12-05 17:31 JST
Scope: Verify re-home commit b8c1e9fb35703d0dd70b96fc0571c974a0b74240 (port/s2-w37, one file crates/fo3_gamebryo_core/src/extra_data.rs, +540/-0) via Improvement #20 snapshot protocol on the PC, then record the re-point of the 26 rows' evidence basis from w27 basis @ d4b9d74 to int6-lineage commit b8c1e9f. Line 248 (0x00409e60, type 90) stays on d4b9d74.
Stage: [17:31] scope written -> telemetry done -> script staged+hash-verified -> snapshot check/test RUNNING since 17:36 JST
Telemetry (before): RAM free 18.8 / 31.9 GB; A: free 95.6 GB; C: free 30.6 GB (floor 30 GB; nothing build-related written to C:); GPU 45 C. No pre-existing lock at A:\tmp\s2snap-w37.batch-rehome-strict.lock; snapshot dir absent. Process check: one unrelated lane cargo test (fo3_combat/fo3_ui/fo3_esm/fo3_gamebryo_core/fo3_physics, PID 8428, rustup toolchain) running in its own tree — NOT against the snapshot dir A:\tmp\s2snap-w37; no conflict.
Prepared script: A:\Project\openfo3-re\staging\batch-rehome-strict-snap.ps1 (ASCII-only, verified), SHA-256 92e6e542b2314a8522dc2235ce4772e5922db5cf71c76b6aaeea10a0d6b50d1d (PC Get-FileHash matches). Script: writes lane lock, git archive b8c1e9f from A:\Project\openfo3-s2-w37 into A:\tmp\s2snap-w37, resets all extracted mtimes to now, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w37, CARGO_BUILD_JOBS=2, cargo check then cargo test -p fo3_gamebryo_core, logs A:\tmp\s2-batch-rehome-strict-check.log / -test.log, removes lock at end.
Running: snapshot cargo check + full fo3_gamebryo_core test suite, started 17:36 JST.
Attempt 1 FAILED at extraction (no build ran on valid input): `git archive ... | tar -x` through a PowerShell pipeline corrupted the binary tar stream (tar.exe 'Damaged tar archive (bad header checksum)' retry loop). Run killed, stray processes cleaned, snapshot dir empty, lock released. Fix in script v2: `git archive -o <tar file>` then `tar -xf`, plus a pre-build guard verifying the extracted extra_data.rs git blob == b1184ebb43547c7f12733bd75b0c3800e37cf725 (CK-verified blob @ b8c1e9f); abort before cargo if extraction or blob check fails.
Script v2 SHA-256: c5ae692237f9a0449817f6bdf5dcd782d502548bde0406d46cfd02e25c5ee132 (PC Get-FileHash matches). Attempt 2 RUNNING since ~17:42 JST: snapshot extract (file-based tar) -> blob guard -> cargo check -> cargo test.

## SNAPSHOT VERIFICATION — PASS (attempt 2, 2026-12-05 ~17:42-17:44 JST)
- Snapshot: `git archive` of b8c1e9fb35703d0dd70b96fc0571c974a0b74240 from A:\Project\openfo3-s2-w37, extracted to A:\tmp\s2snap-w37 (file-based tar; archive exit 0, extract exit 0). Lane lock A:\tmp\s2snap-w37.batch-rehome-strict.lock written before extraction, removed on completion (verified absent after run).
- Extracted-file mtimes all reset to now after extraction (stale-binary guard).
- Blob guard: extracted crates/fo3_gamebryo_core/src/extra_data.rs git blob = b1184ebb43547c7f12733bd75b0c3800e37cf725 — exact match to the CK-verified blob @ b8c1e9f.
- Target dir A:\tmp\s2t-snap-w37; CARGO_BUILD_JOBS=2. Live worktree never built.
- cargo check -p fo3_gamebryo_core: PASS (exit 0; log A:\tmp\s2-batch-rehome-strict-check.log; no extra_data.rs warnings in log).
- cargo test -p fo3_gamebryo_core (full suite): PASS (exit 0; log A:\tmp\s2-batch-rehome-strict-test.log) — "test result: ok. 94 passed; 0 failed; 0 ignored" (plus the empty 0-test harness line).
- Telemetry mid-run: RAM free 18.6 GB; A: free 95.3 GB; C: free 30.5 GB (above 30 GB floor; nothing build-related written to C:); GPU 49 C.
- TRIPWIRE: VERIFIED — total is exactly 94 passed / 0 failed (NOT the 84 stale-binary signature), and all 10 new strict_ctor_rehome test names appear in the log with "ok":
  1. strict_float_arg_ctors_store_argument_bits
  2. strict_byte_arg_ctors_store_only_the_byte
  3. strict_word_and_mixed_arg_ctors_route_arguments
  4. strict_noarg_ctors_store_their_immediates
  5. strict_package_ctors_store_their_elements
  6. strict_package_start_location_selects_and_stores
  7. strict_value_or_zero_ctors_follow_their_source
  8. new_variant_type_43_round_trips_through_list
  9. nav_mesh_portal_ctor_row_is_not_claimed
  10. constructed_entries_are_found_by_lookup

## RE-POINT STATEMENT (RECORD-ONLY — no ledger edits, no flips made by this lane)
On the strength of: impl @ b8c1e9f (+540/-0, one file), RA PASS 26/26, CK PASS, and the snapshot verification above (check PASS, test 94/0, tripwire verified), the evidence basis of the following 26 ledger-S001 rows — previously standing on the w27 basis @ d4b9d74 (GEN-S001-STRICT-CTOR) — now stands on the int6-lineage commit b8c1e9fb35703d0dd70b96fc0571c974a0b74240:

| ledger-S001 line | VA |
|---|---|
| 231 | 0x00409530 |
| 684 | 0x0041cf10 |
| 689 | 0x0041d030 |
| 700 | 0x0041d280 |
| 703 | 0x0041d330 |
| 706 | 0x0041d410 |
| 708 | 0x0041d480 |
| 710 | 0x0041d500 |
| 712 | 0x0041d580 |
| 714 | 0x0041d5f0 |
| 720 | 0x0041d6f0 |
| 724 | 0x0041d800 |
| 726 | 0x0041d870 |
| 729 | 0x0041d9b0 |
| 730 | 0x0041d9e0 |
| 733 | 0x0041dad0 |
| 743 | 0x0041dcb0 |
| 752 | 0x0041dea0 |
| 775 | 0x0041e340 |
| 777 | 0x0041e400 |
| 794 | 0x0041ea90 |
| 795 | 0x0041eab0 |
| 797 | 0x0041eb10 |
| 814 | 0x0041f1a0 |
| 815 | 0x0041f1c0 |
| 818 | 0x0041f380 |

EXPLICIT NOTE: ledger-S001 line 248 (0x00409e60, type 90) is NOT re-pointed — it remains on the w27 basis @ d4b9d74 (no new_for_type_90 exists on the int6 model; the row was confirmed NOT claimed by RA).

## Verdict: PASS — snapshot check/test green, tripwire verified, 26 rows re-pointed (record-only). No ledger edits, no flips, no code changes by this lane.
Evidence chain: impl S2-REHOME-STRICT-STATUS.md (94/0 on PC live worktree), RA PASS 26/26, CK PASS (blob b1184ebb...).
Tripwire: test total must be 94 passed / 0 failed AND all 10 strict_ctor_rehome test names present in log; 84 = stale-binary STOP.
