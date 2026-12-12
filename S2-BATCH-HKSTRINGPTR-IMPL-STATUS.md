# S2-BATCH-HKSTRINGPTR-IMPL STATUS

State: DONE - PASS, row flipped.

Commit: fb163ae61267fba0fa4811835be499ac050092e3 on port/s2-w08
CK: S2-CK-HKSTRINGPTR-IMPL PASS (cargo check -p fo3_ui exit 0) - confirmed by read.
RA: S2-RA-HKSTRINGPTR-IMPL PASS - confirmed by read.
UNPROVEN-MARKER GATE: PASSED - only hit "could not be isolated" (RA line 98) describes prep S3 gap for Havok-side callers; RA explicitly judges that gap does NOT attach to this row, with reasons. Composition proof judged genuine in RA, with reasons. No blocking marker beyond adjudicated items.

## PC snapshot (Improvement #20 protocol)
- Snapshot dir A:\tmp\s2snap-w08, target A:\tmp\s2t-snap-w08, lock A:\tmp\s2batch-hkstringptr-impl.lock (lane-named, serialized).
- Built from git -c core.autocrlf=false archive -o A:\tmp\s2-hkstring-fb163ae.tar of fb163ae (9994240 bytes, 379 files extracted); extracted file mtimes reset to now. Never the live worktree.
- Script ASCII-only, staged at A:\Project\openfo3-re\staging\run-snap-hkstring.ps1; CARGO_BUILD_JOBS=2; cargo C:\Users\metal\.cargo\bin\cargo.exe.
- Telemetry BEFORE: RAM used 38.9% (19.51 GB free / 31.92 GB), GPU 39.88 C / 0% / 1111 MiB, disk A: 63.61 GB free, C: 32.48 GB free.
- Telemetry MID (after extraction, before cargo): RAM used 39% (19.49 GB free), GPU 39.93 C / 0% / 1111 MiB, disk A: 63.61 GB, C: 32.48 GB.
- Telemetry AFTER: disk A: 63.4 GB, C: 32.48 GB. All floors >=30 GB OK. No anomaly.
- Note: first run aborted before cargo due to PowerShell NativeCommandError on cargo stderr (2>&1 under ErrorActionPreference Stop); fixed by routing cargo through cmd redirection to log file, re-ran cleanly. Project output only, no impact on result.
- Log: ~/workspace/openfallout3/step2-scratch-batch-hkstring/snap-run2.log

## TRIPWIRE - PASS exactly
cargo test -p fo3_ui, CARGO_EXIT=0:
- unittests: 47 passed / 0 failed
- tests/golden_formulas.rs: 1 passed / 0 failed
- tests/golden_real_data.rs: 2 passed / 0 failed
- doc-tests: 0 passed / 0 failed
- TOTAL: 50 passed / 0 failed - EXACT match.
All 8 named tests present and ok:
default_holder_is_empty, assign_stores_the_exact_pointer, assign_returns_the_holder_itself, flag_bit_is_masked_on_read, copy_assign_stores_the_masked_pointer, reassign_replaces_the_stored_pointer, read_token_output_is_the_token_plus_nul, read_token_into_dispatches_and_returns_the_reader.

## Flip list (exactly 1 row)
- ledger-G350.tsv line 290, VA 00dcc9c0: field 5 changed to PASS verdict; STEP2-FLIP record appended to field 8 per ledger convention; all other fields preserved (NF=8 verified post-flip).

## Counts (this ledger only)
- Pre-flip: 17
- Post-flip: 18 (re-read and verified; line 290 reads PASS verdict)
