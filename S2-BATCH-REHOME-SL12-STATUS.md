# S2-BATCH-REHOME-SL12 — STATUS (PC snapshot verification + RECORD-ONLY re-point, 39 rows)

Lane: S2-BATCH-REHOME-SL12
Scope: Verify re-home commit eea9c8ece49f2f9cf33a3bfbca880c88b6435d36 (port/s2-w38) build/test from a PC `git archive` snapshot; RECORD-ONLY re-point of evidence basis for 39 already-合格 rows (SL-1 20 + SL-2 19) from w27 bases (SL-1 @ f2f96d5, SL-2 @ 911ef31) to int6-lineage commit eea9c8e. NO ledger edits, NO flips, no code changes.
Evidence chain: IMPL @ eea9c8e (+1261/-0, extra_data.rs only); RA PASS 39/39; CK PASS (exit 0, 0 warnings in extra_data.rs, blob 361efa51…).
Tripwire: test total must be 104 passed / 0 failed AND all 20 new sl12_rehome test names present in log. 84 total = stale-binary signature → STOP, no re-point.

## Stage log
- Early status written (scope + tripwire). Evidence records read (IMPL/RA/CK); 20 test names extracted from RA scratch sl12_tests.txt.
- Script prepared: A:\Project\openfo3-re\staging\run-s2batch-sl12.ps1, SHA-256 b6c902f48ca48ec8a7dada2926bf2d6a9bf09bdbbdc64c4879a0cf97bf2db6d2 (ASCII-only, verified identical on PC). Pre-check: no snapshot lock present, no cargo processes running.
- RUNNING 2026-12-05 17:37:44–17:38:18 JST: snapshot extraction + mtime reset + cargo check + cargo test on PC (background, windowless via SSH session). Pre-telemetry: RAM free 18.97 GB; A: free 94.37 GB; C: free 33.26 GB (floor held, nothing build-related on C:); GPU 39.54 C; no cargo processes before start; repo HEAD = eea9c8e confirmed; git archive exit 0. Lock file removed on completion.

## Snapshot verification result — PASS
- Protocol: `git archive -o` (PC file form) of eea9c8ece49f2f9cf33a3bfbca880c88b6435d36 from A:\Project\openfo3-s2-w38 → extracted to A:\tmp\s2snap-w38; ALL extracted files' mtimes reset to now; target dir A:\tmp\s2t-snap-w38; CARGO_BUILD_JOBS=2; lock s2snap-w38.batch-rehome-sl12.lock held during run, removed after. Live worktree never built.
- Script: A:\Project\openfo3-re\staging\run-s2batch-sl12.ps1, SHA-256 b6c902f48ca48ec8a7dada2926bf2d6a9bf09bdbbdc64c4879a0cf97bf2db6d2 (verified identical on PC). Logs: A:\tmp\s2batch-sl12-main.log / -check.log / -test.log (copies in ~/workspace/openfallout3/step2-scratch-batch-rehome-sl12/).
- Telemetry: pre RAM free 18.97 GB, A: 94.37 GB, C: 33.26 GB, GPU 39.54 C; mid RAM 18.93 GB, A: 94.23 GB, C: 33.26 GB, GPU 37.98 C; post RAM 18.7 GB, A: 93.94 GB, C: 33.26 GB, GPU 36.95 C. Floors held throughout.
- `cargo check -p fo3_gamebryo_core` — PASS (CHECK_EXIT=0).
- `cargo test -p fo3_gamebryo_core` — PASS (TEST_EXIT=0): **104 passed / 0 failed** (plus 0-test doc/other target line).
- TRIPWIRE VERIFIED: total is exactly 104 passed / 0 failed (NOT the 84 stale-binary signature), and all 20 new sl12_rehome test names appear in the log with `... ok`: float_getter_table_covers_every_row, every_float_getter_returns_planted_field_value, every_float_getter_returns_its_default_kind_when_absent, byte_getters_read_the_addressed_byte, byte_getters_with_full_default_read_and_default, minus_one_getters_return_signed_value_or_minus_one, dword_getter_for_type_117_reads_dword_zero, shared_ref_getters_return_payload_reference_or_none, flag_bit_getters_extract_the_addressed_bit, setter_tables_cover_every_row, dword_setters_store_only_when_present, excluded_sl12_types_are_not_claimed, remove_by_type_if_present_removes_only_when_found, set_or_create_byte_stores_or_creates_at_tail, set_or_create_dword_stores_or_creates_with_type_link_position, float_set_or_create_removes_on_zero_and_creates_otherwise, replace_pointer_removes_old_and_creates_new_at_tail, get_or_create_returns_existing_or_creates, new_variant_types_round_trip_through_list, pointer_payloads_have_no_shared_ref_projection. (Note: PC test log is UTF-16LE from PowerShell 5.1 redirection; verified after UTF-8 conversion — an initial raw grep false-negative was encoding only.)

## RE-POINT STATEMENT (RECORD-ONLY — no ledger edits, no flips made by this lane)
On the strength of: RA PASS 39/39 (incl. S5 pin line 503 PASS, line 509 S4 re-confirmed), CK PASS (exit 0, blob 361efa51… exact), and this lane's PC snapshot verification PASS (check exit 0; test 104/0; tripwire verified) — the evidence basis of the following 39 rows, previously standing on the w27 slice bases (SL-1 @ f2f96d5, SL-2 @ 911ef31), now stands on int6-lineage commit **eea9c8ece49f2f9cf33a3bfbca880c88b6435d36**:

SL-1 (20 rows):
- line 286 (0x0040ac00), line 287 (0x0040ac20), line 288 (0x0040ac40), line 292 (0x0040aca0), line 296 (0x0040ad20), line 306 (0x0040af10), line 307 (0x0040af30), line 347 (0x0040bb30), line 348 (0x0040bb50), line 354 (0x0040bc20), line 378 (0x0040c2a0), line 387 (0x0040c550), line 388 (0x0040c570), line 391 (0x0040c5d0), line 412 (0x0040cc20), line 446 (0x0040d5b0), line 459 (0x0040dc00), line 461 (0x0040dca0), line 503 (0x0040e6d0), line 506 (0x0040e710)

SL-2 (19 rows):
- line 310 (0x0040b050), line 313 (0x0040b200), line 315 (0x0040b3d0), line 317 (0x0040b480), line 318 (0x0040b510), line 361 (0x0040bd90), line 362 (0x0040bdb0), line 377 (0x0040c280), line 389 (0x0040c590), line 394 (0x0040c6d0), line 436 (0x0040d220), line 458 (0x0040db80), line 460 (0x0040dc20), line 466 (0x0040dd90), line 509 (0x0040e760), line 573 (0x00411ca0), line 574 (0x00411d10), line 576 (0x00411e00), line 586 (0x004121e0)

STAY rows: lines 366, 367, 368, 369, 495, 502, 577 are NOT re-pointed — they remain on their w27 bases, exactly as disposed by the RA (not claimed by the re-home commit).

## Verdict
**BATCH-REHOME-SL12: PASS.** Snapshot check/test green, tripwire (104/0 + 20/20 named tests) verified, re-point of the 39 rows to eea9c8e recorded above. No ledger edits, no flips, no code changes by this lane.
