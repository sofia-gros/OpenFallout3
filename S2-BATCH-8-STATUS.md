# S2-BATCH-8 STATUS — PC build/test-only batch (slot: INI)

Lane: S2-BATCH-8 (PC build/test only; NO code fixes, no commits, no
pushes). CARGO_BUILD_JOBS=5, cargo =
C:\Users\metal\.cargo\bin\cargo.exe, private CARGO_TARGET_DIR=
A:\tmp\s2t-w08. Script staged ASCII-only at
A:\Project\openfo3-re\staging\s2-batch8-run.ps1 (SHA-256
1351b3b24827db9bd47100ed434fd433bf7862f2dab0ea480dbbb5c70f983560,
verified identical on PC); main log
A:\Project\openfo3-re\staging\s2-batch8-log.txt; per-crate logs
s2-batch8-{check,test}-{fo3_ui,fo3_bsa}.log in the same staging folder.

## Telemetry (overnight safety mode)

- BEFORE first build: memory used 27.6%, commit charge
  12,863,766,528 / 35,352,170,496 bytes, GPU temp 38.23 C / power
  [N/A] / util 8% / 1061 MiB, disk A: 102.92 GB / C: 32.63 GB
  (floor 30 GB each — OK).
- MID-batch (after fo3_ui test, before fo3_bsa check): memory used
  27.9%, commit 12,906,258,432 bytes, GPU temp 38.21 C / util 0% /
  1061 MiB, disk A: 102.92 GB / C: 32.63 GB.
- END: memory used 28.0%, commit 12,905,377,792 bytes, GPU temp
  38.21 C / util 0% / 1061 MiB, disk A: 102.93 GB / C: 32.63 GB.
- No ANOMALY (no WHEA / driver reset / odd job death observed).

## Item — INI (w08 @ 0312e13, crates fo3_ui + fo3_bsa)

- HEAD verified: 0312e137dc54d52a41c5e5fb5970918ffa9182a3, tree
  clean (git status --porcelain = 0 entries).
- Records: independent re-audit PASS S2-V-INI (all code/data
  elements; notes 4 seek-origin + 5 int64-inner-parser
  UNPROVEN-disclosed); test-only correction S2-W1-INI-TESTFIX at
  0312e13; VM cargo-check PASS S2-CK-INI.
- `cargo check -p fo3_ui` exit 0 (only the 2 pre-existing fo3_esm
  warnings).
- `cargo test -p fo3_ui` exit **101**:
  - lib unittests: **39 passed / 0 failed / 0 ignored** — including
    token_reader::tests::hex_letter_a_terminates_the_parse ... ok.
    The TESTFIX correction is PROVEN: the one defective test that
    was S2-V-INI's only failure now passes, and no token_reader /
    ini lib test fails.
  - tests/golden_formulas.rs: 1 passed / 0 failed.
  - tests/golden_real_data.rs: **1 passed / 1 failed** — verbatim:

    ```
    test dictionary_census_matches_golden ... ok
    test default_ini_census_matches_golden ... FAILED

    ---- default_ini_census_matches_golden stdout ----

    thread 'default_ini_census_matches_golden' (23072) panicked at crates\fo3_ui\tests\golden_real_data.rs:116:5:
    assertion `left == right` failed
      left: 572
     right: 535
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

    failures:
        default_ini_census_matches_golden

    test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
    error: test failed, to rerun pass `-p fo3_ui --test golden_real_data`
    ```

    (Cargo stopped at this binary, as in S2-V-INI; any later fo3_ui
    test binaries did not run.)
- `cargo check -p fo3_bsa` exit 0.
- `cargo test -p fo3_bsa` exit **0** — 2 passed / 0 failed /
  0 ignored (+ 0 doc-tests).
- **Result: fo3_bsa full PASS; fo3_ui test FAIL on an OTHER test
  (not the corrected one).**

## Flip decision (per the brief + BATCH PROTOCOL CLARIFICATION)

The failing test is the INI defaults census itself
(default_ini_census_matches_golden, left 572 vs right 535), so the
INI defaults scope is the affected scope: **flip nothing there**.
The fo3_ui test run as a whole is FAIL (exit 101), so no fo3_ui
scope flips in this batch. The CRC32 scope lives in fo3_bsa, whose
check+test fully PASS and whose re-audit (S2-V-INI section 3,
verifier's independent recomputation) is untouched by the fo3_ui
failure — it flips.

- **FLIPPED 1 row**: ledger-G350 row **00a291a0**
  (Crc32ShiftRight8, crates/fo3_bsa/src/crc32.rs).
- **NOT flipped — INI defaults scope (affected by the census
  failure)**: the S038 data scope (all 422 canon pairs f32-exact per
  S2-V-INI section 1, S025 registrations, G036 registry names) —
  stays pending until the golden census discrepancy (572 vs 535)
  is resolved and a re-run passes. This lane does not diagnose
  which side is stale; no code fixes in this lane.
- **NOT flipped — token_reader rows in fo3_ui** (their lib tests
  all pass, but the crate test run is FAIL, so no full-PASS record
  exists for fo3_ui): G350 rows 00a49ce0 (core parser), 00a49c50
  (SkipWhitespace), 00a49e50 (float parser), 00a49f40 (bool
  reader), 00a4a0a0 (ReadUntilValue), 00dcc8e0 (ReadToken),
  00a4a170 / 00a4a1c0 / 00a4a210 / 00a4a250 (signed wrappers),
  00a4a080 (ReadDouble), 00a49c20 (byte-value forwarding). They
  flip on a future fo3_ui full-PASS re-run.
- **NOT flipped — unproven-disclosed (S2-V-INI notes 4/5), as
  before**: 00a4a040 (seek forwarding, note 4), 00a4a290
  (ReadInt64) + 00a4a2d0 (ParseSignedInt) (note 5).
- **NOT flipped — not individually audited in the records**:
  00a4a060 (GetFloatValue wrapper), 00dcc1b0 (SkipWhitespace
  duplicate marker row), 00dcc9c0 (ReadToken-caller wrapper).

## Totals

- Batch flips: 1 PASS row (CRC32 00a291a0).
- Step-2 PASS flips: 748 -> **749**. PC slot released.
