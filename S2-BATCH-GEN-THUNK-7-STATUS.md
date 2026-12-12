# S2-BATCH-GEN-THUNK-7 STATUS — PC batch, G-B slice 7 flip

Lane: S2-BATCH-GEN-THUNK-7 (PC batch lane, OpenFallout3 STEP 2)
Scope: snapshot check+test of commit fa190db26fe9f41c711e78d1cefc80842aab15a8
(PC worktree A:\Project\openfo3-s2-w30, branch port/s2-w30), then flip ONLY
the 100 G-B value-ctor rows (ledger lines 104-711, enumerated in
S2-GEN-THUNK-7-STATUS.md) to 合格 in ledger-S025.tsv
(actual path: audit/chunks/ledger-S025.tsv), field 5 only.
Count sequence: pre-edit exactly 522 -> post-edit exactly 622.
Stage: STARTED 2026-12-05 14:28 JST — gate + count checks running.

## Pre-edit count
- awk field-5 == 合格 recount: 522 — exactly as required, PROCEED.

## Unproven-marker gate
- Grep of S2-RA-GEN-THUNK-7-STATUS.md for: unproven / modelled / modeled /
  disclosed / not element-proven / spot-check only / recorded-not-claimed /
  residual risk / could not be isolated / not isolated / risk named
- Hits: 2, both inside seam judgements explicitly judged NON-BLOCKING:
  line 109: "internals not modelled field-by-field): NON-BLOCKING for these 100"
  (SEAM-GB1 header)
  line 131: "recorded family, in global LIFO (atexit) order. Unmodelled dtor side"
  (SEAM-GB2 body, judged NON-BLOCKING)
- Per standing adjudication (coordinator 2026-12-05 13:23 and 13:59 JST),
  seams explicitly judged NON-BLOCKING with reasons do NOT block.
  No other marker hits. GATE: PASS.

## Tripwire expectation
- cargo test -p fo3_ui must show 70 passed / 0 failed exactly.
- 5 new slice-7 tests (from RA committed.rs vs parent.rs diff):
  slice7_register_and_lookup_round_trip,
  slice7_duplicate_registration_records_diagnostic,
  slice7_numeric_value_readings,
  slice7_string_default_is_byte_exact,
  slice7_family_census_and_registration_counts
- 65 passed = stale GEN-THUNK-6 binary signature — STOP if seen.

## Telemetry / snapshot / flip
- Telemetry before build (2026-12-05 ~14:32 JST): RAM 49.5% in use,
  GPU temp 44 C (nvidia-smi), A: free 107.9 GB, C: free 30.9 GB —
  both >= 30 GB floor OK.
- Lock scan: no s2snap-w30.*.lock present before; this lane wrote
  A:\tmp\s2snap-w30.batch-gen7.lock.
- Snapshot build running since 2026-12-05 ~14:33 JST: WMI detached
  PID 27396, script A:\Project\openfo3-re\staging\batch-gen7.ps1
  SHA-256 8bb37c6c395260321eab471f81ac9915c8b00b8823405b52c1acb8ccd977d6fe
  (verified identical PC side), snapshot A:\tmp\s2snap-w30,
  target A:\tmp\s2t-snap-w30, git archive fa190db, mtimes reset to now,
  CARGO_BUILD_JOBS=3, logs A:\tmp\batch-gen7-{main,check,test}.log.
  Waiting for build/test to finish.
- Result: ARCHIVE_EXIT=0, TAR_EXIT=0, MTIME_RESET_DONE, CHECK_EXIT=0,
  TEST_EXIT=0. cargo check -p fo3_ui exit 0 (snapshot path compiled).
- TRIPWIRE: cargo test -p fo3_ui = 67 + 1 + 2 + 0 = 70 passed / 0 failed
  — EXACT match, PASS. All 5 slice-7 tests present by name and ok:
  slice7_register_and_lookup_round_trip,
  slice7_duplicate_registration_records_diagnostic,
  slice7_numeric_value_readings, slice7_string_default_is_byte_exact,
  slice7_family_census_and_registration_counts.
- Lock removed: verified LOCK_EXISTS=False after removal.

## Flip — DONE (ledger-S025.tsv, field 5 only, exactly the 100 slice-7 rows)
Pre-edit count: 522. Post-edit count: 622 (+100).
Independent recount: awk field-5 count = 622; byte-diff vs pre-flip copy
(step2-scratch-batch-gen-thunk-7/ledger-S025.pre-flip.tsv) shows exactly
100 lines differ, each only in field 5, all lines still exactly 8 fields.
Pre-flip verdicts of the flipped rows: 97 differing + 3 unimplemented.
Flip list (ledger line: VA):
104: 0x00c85c60, 106: 0x00c85cf0, 107: 0x00c85d10, 108: 0x00c85d30, 109: 0x00c85eb0, 114: 0x00c861f0, 115: 0x00c86210, 116: 0x00c86230, 117: 0x00c86250, 118: 0x00c86270, 119: 0x00c86290, 120: 0x00c862b0, 121: 0x00c862d0, 122: 0x00c862f0, 123: 0x00c86310, 124: 0x00c86330, 125: 0x00c86350, 127: 0x00c865d0, 128: 0x00c865f0, 129: 0x00c86630, 130: 0x00c86650, 248: 0x00c8a930, 249: 0x00c8a950, 250: 0x00c8a970, 251: 0x00c8a990, 252: 0x00c8a9b0, 262: 0x00c8af00, 263: 0x00c8af20, 264: 0x00c8af40, 265: 0x00c8af60, 266: 0x00c8af80, 267: 0x00c8afa0, 268: 0x00c8afc0, 269: 0x00c8afe0, 270: 0x00c8b000, 271: 0x00c8b020, 272: 0x00c8b040, 273: 0x00c8b060, 274: 0x00c8b080, 275: 0x00c8b0a0, 276: 0x00c8b0c0, 277: 0x00c8b0e0, 278: 0x00c8b100, 279: 0x00c8b120, 280: 0x00c8b140, 281: 0x00c8b160, 282: 0x00c8b180, 283: 0x00c8b1a0, 284: 0x00c8b1c0, 285: 0x00c8b1e0, 286: 0x00c8b200, 287: 0x00c8b220, 288: 0x00c8b240, 289: 0x00c8b260, 290: 0x00c8b280, 291: 0x00c8b2c0, 292: 0x00c8b2e0, 293: 0x00c8b5a0, 294: 0x00c8b5c0, 295: 0x00c8b5e0, 296: 0x00c8b600, 306: 0x00c8c550, 307: 0x00c8c570, 308: 0x00c8c6d0, 309: 0x00c8c850, 310: 0x00c8c870, 311: 0x00c8c930, 312: 0x00c8c9a0, 313: 0x00c8cca0, 314: 0x00c8ccc0, 315: 0x00c8d640, 316: 0x00c8d6c0, 317: 0x00c8d800, 318: 0x00c8d900, 361: 0x00c8edd0, 363: 0x00c8eee0, 364: 0x00c8ef00, 378: 0x00c8f0d0, 577: 0x00c954a0, 602: 0x00c96f70, 603: 0x00c96f90, 604: 0x00c96fe0, 605: 0x00c97000, 606: 0x00c970a0, 607: 0x00c970c0, 620: 0x00c97b80, 622: 0x00c97db0, 671: 0x00c9b650, 672: 0x00c9b670, 673: 0x00c9b690, 674: 0x00c9b6b0, 703: 0x00c9d220, 704: 0x00c9d240, 705: 0x00c9d430, 706: 0x00c9d450, 707: 0x00c9d470, 708: 0x00c9d490, 709: 0x00c9d4b0, 710: 0x00c9d4d0, 711: 0x00c9d4f0

## Stage
COMPLETE.
