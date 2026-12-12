# S2-BATCH-11 STATUS — PC build/test-only batch re-run (slot: INI)

Lane: S2-BATCH-11-INI (PC build/test only; NO code fixes, no test/golden
edits, no commits, no pushes). CARGO_BUILD_JOBS=5, cargo =
C:\Users\metal\.cargo\bin\cargo.exe, private CARGO_TARGET_DIR=
A:\tmp\s2t-w08. Script staged ASCII-only at
A:\Project\openfo3-re\staging\s2-batch11-run.ps1 (SHA-256
60fc0549346b8a1b3b017f64a66affad80b08a961fc5d0a04f773e61da425522,
verified identical on PC); main log
A:\Project\openfo3-re\staging\s2-batch11-log.txt; per-crate logs
s2-batch11-test-{fo3_ui,fo3_bsa}.log in the same staging folder.

## Telemetry (overnight safety mode)

- BEFORE first build: memory used 27.3%, commit charge
  12,843,708,416 / 35,352,170,496 bytes, GPU temp 37.23 C / power
  [N/A] / util 0% / 1061 MiB, disk A: 102.57 GB / C: 32.63 GB
  (floor 30 GB each — OK).
- MID-batch (after fo3_ui test, before fo3_bsa test): memory used
  27.4%, commit 12,845,871,104 bytes, GPU temp 37.20 C / util 0% /
  1061 MiB, disk A: 102.57 GB / C: 32.63 GB.
- END: memory used 27.3%, commit 12,846,968,832 bytes, GPU temp
  37.23 C / util 0% / 1061 MiB, disk A: 102.57 GB / C: 32.63 GB.
- No ANOMALY (no WHEA / driver reset / odd job death observed).

## Item — INI (w08 @ 3d05053, crates fo3_ui + fo3_bsa)

- HEAD verified: 3d05053a38542e47386b02a9362c0ef4f70cc0dd, tree
  clean (git status --porcelain = 0 entries).
- Records on file before this run: independent element re-audit
  PASS S2-V-INI (defaults table section 1, token_reader section 2,
  CRC32 section 3); census golden CONFIRMED canon-derived
  S2-RA-INI-CENSUS-R (572 = 535 + 37 canon-attested keys); VM
  cargo-check PASS S2-CK-INI-R at this HEAD.
- `cargo test -p fo3_ui` exit **0**:
  - lib unittests: **39 passed / 0 failed / 0 ignored** — including
    token_reader::tests::hex_letter_a_terminates_the_parse ... ok.
  - tests/golden_formulas.rs: 1 passed / 0 failed.
  - tests/golden_real_data.rs: **2 passed / 0 failed** —
    dictionary_census_matches_golden ... ok;
    **default_ini_census_matches_golden ... ok** (against the
    regenerated golden `referenced` 572).
  - doc-tests: 0.
  - fo3_ui total: **42 passed / 0 failed / 0 ignored**.
- `cargo test -p fo3_bsa` exit **0** — 2 passed / 0 failed /
  0 ignored (+ 0 doc-tests). Confirms the BATCH-8 fo3_bsa PASS
  (CRC32 row 00a291a0, already flipped there).
- **Result: BOTH suites full PASS.**

## Flips (both flip conditions on record for every row below)

**FLIPPED 13 rows to verified-PASS:**

1. **INI defaults scope — 1 row**: ledger-S038 file-scope data row
   (canon file src/f3twins/f004_0.cpp, VA "-"): the 422
   (name-string, default-float) pairs as installed in
   fo3_ui/src/ini_registry.rs (INI_DEFAULTS / INI_REGISTRY).
   Re-audit: S2-V-INI section 1 (mechanical diff: 0 missing /
   0 differing f32-exact / 0 duplicates; registry names incl.
   S025 registrations + G036 names verified). Per the data row's
   own ledger note, the 422 S038 initializer *function* rows keep
   their missing verdicts (no port setting-object layer exists) —
   they are NOT flipped; this flip covers the file-scope DATA
   values only, exactly the scope S2-BATCH-8 held back.
2. **token_reader — 12 ledger-G350 rows** (fo3_ui
   src/token_reader.rs; re-audit S2-V-INI section 2 PASS):
   - 00a49ce0 (core parser)
   - 00a49c50 (SkipWhitespace)
   - 00a49e50 (float parser)
   - 00a49f40 (bool reader)
   - 00a4a0a0 (ReadUntilValue)
   - 00dcc8e0 (ReadToken)
   - 00a4a170 (signed wrapper)
   - 00a4a1c0 (signed wrapper)
   - 00a4a210 (signed wrapper)
   - 00a4a250 (signed wrapper)
   - 00a4a080 (ReadDouble)
   - 00a49c20 (byte-value forwarding)

**NOT flipped (must stay pending, per prior records):**
- 00a4a040 (seek forwarding — unproven-disclosed, S2-V-INI note 4)
- 00a4a290 (ReadInt64) / 00a4a2d0 (ParseSignedInt) —
  unproven-disclosed, S2-V-INI note 5 (canon inner parser is itself
  a stand-in; no canon body exists to match)
- 00a4a060 (GetFloatValue wrapper), 00dcc1b0 (SkipWhitespace
  duplicate marker row), 00dcc9c0 (ReadToken-caller wrapper) —
  not individually audited in the records.

## Totals

- Batch flips: **13 PASS rows** (1 INI defaults data row + 12
  token_reader G350 rows).
- Step-2 PASS flips: the lane brief stated a 790 baseline, but
  STEP2-STATUS.md had already advanced to **806** via S2-BATCH-10
  (NICONTROLSEQ, 16 rows) before this batch's bookkeeping;
  806 + 13 = **819**. Remaining = 29,907 − 819 = **29,088**.
- STEP2-STATUS.md totals line + per-file state (INI) updated.
  PC slot released.
