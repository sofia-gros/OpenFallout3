# S2-V-INI verification status (commit 47217ce, A:\Project\openfo3-s2-w08, branch port/s2-w08)

Verdict: **NOT flipped — re-audit PASS on all code/data elements, scoped test FAIL on one defective lane test (code is canon-correct; the test expectation contradicts canon).** Rows stay as-is pending a test-only fix lane + re-run.

Note on sources: the task brief named ledger-S012.tsv, but S012 is an unrelated
TESPackage chunk; the INI sources of truth actually used were ledger-S038 /
ledger-S025 / ledger-G350, audit/rdata-f004_0-values.txt (the 422 canon pairs),
audit/rdata-values.md item 11, and the f3_decomp bodies in
src/staging/blk_00dc0000_o2.cpp + blk_00dc0000_o2_tokens.cpp +
blk_00dc0000_o2_gs_nogs_variant.cpp. All 6 committed files were SHA-256-verified
identical to the lane's scratch copies before auditing (ini_registry.rs
58ef19e2…, token_reader.rs a801b3c1…, ini.rs d45b044f…, fo3_ui lib.rs cd176810…,
crc32.rs f3f200ad…, fo3_bsa lib.rs 54be8333…).

## 1. Defaults table — PASS (mechanical diff, verifier's own script)
- Canon: 422 (section, key) pairs from audit/rdata-f004_0-values.txt.
- Port INI_DEFAULTS: 1028 entries, 1028 unique — **0 missing, 0 differing
  (f32-exact via binary32 round-trip comparison), 0 duplicates**.
- INI_REGISTRY: 1115 entries, 1115 unique, 0 duplicates (the 3 duplicate
  INI_DEFAULTS keys the lane claimed to remove are gone).
- Typo: "BbDisableCombatDialogue" absent; "bDisableCombatDialogue" present.
- S025 spot audit (verifier's own extraction from ledger-S025 canon traces):
  61 registration pairs extracted; 60 match exactly; 8 LANGUAGE
  "No Default string." values differ from the ledger *trace* only in spacing
  (trace renders one space, port has two) — the port matches the f3_decomp
  body text exactly ("No Default string.  Must be loaded from INIFile"), so
  the port is faithful to the primary source and the trace is lossy there.

## 2. token_reader.rs — PASS element-for-element vs decomp bodies
- Core parser FUN_00dcc240 (blk_00dc0000_o2_tokens.cpp): SkipWhitespace first,
  sign into *negative, radix selection with the exact bounds
  (cursor+3<count for 0x/0X + following hex digit → 16; cursor+2<count for
  leading 0 + digit → 8; else 10), digit loop with `> 'A'` / `> 'a'` strict
  inequalities, 'B'..'F' − '7', 'b'..'f' − 'W', break on digit >= radix,
  Restore + Advance(i), empty read returns 0 untouched. Port matches every
  element, including the hex quirk.
- skip_whitespace: 64-byte Mark/Read chunks, Restore+Advance(i) on first
  non-space (space/tab/CR/LF only). Matches.
- Float parser FUN_00dcc3b0 (real body, blk_00dc0000_o2.cpp ~3096): first-char
  class (digit/+/-/'.'/','), scan of remaining chars (digits, +, -, E, e, '.',
  ',') rewriting '.'/',' → '.' (first char not rewritten — port matches),
  reset + skip(n), strtod, -1.0 when n == 0. Matches.
- Bool reader FUN_00dcc4a0 (gs_nogs variant): "true" 4-byte compare +
  terminator at [4], advance 4; "false" compared on 4 bytes ("fals") +
  terminator at [5], advance 5; EndPeek on all paths. Port matches, quirk
  included.
- ReadUntilValue + its Reset helper: helper consumes while c != -1 &&
  count < 4 — port's reset_helper matches the decomp helper body exactly;
  main loop (NUL-terminate + return index on terminator/EOF, -1 after
  length bytes) matches.
- ReadToken: prepare(1)/ReadChar loop, whitespace break, final reset to the
  last 1-char prepare, NUL append. Functionally equivalent to canon
  v07/v08 sequence (see note 6).
- Signed short/int wrappers: flag ? -value : value with the canon truncation
  widths. Matches the decomp wrappers.
- ReadDouble: strtod at cursor advancing the cursor. Matches DCC5E0ReadNumber.
- Byte-value forwarding: None → *value = 0 matches canon's null-stream branch;
  Some branch forwards to the stream (canon forwards to a virtual — modelled).

## 3. CRC32 — PASS (independent recomputation)
- Port crc32.rs: 8 unrolled steps of (v>>1)^0xEDB88320 if low bit set else
  v>>1 — exactly the canon Crc32ShiftRight8 body (ledger-G350 / 00a291a0).
- Verifier's independent scratch implementation reproduced all port vectors
  (0→0, 1→0x77073096, 0xff→0x2d02ef8d, 0x12345678→0x5ecccd58,
  0xffffffff→0x2dfd1072) and, composed as the standard table step, reproduced
  zlib crc32("123456789") = 0xcbf43926 — polynomial/init/reflection consistent
  with standard CRC-32 as canon specifies.

## 4. The lane's 7 modelling notes — judged individually
1. sLerpCloseColor pointee string — FAITHFUL modelling: canon registers an
   (int) cast of a string pointer (no portable value exists); the pointee
   "255,255,255,255" is consistent with the sibling colour registrations.
2. uExterior Cell Buffer = 36 — FAITHFUL at the canon default: port's own
   uGridsToLoad default is "5" (verified in the table), (5+2)*5+1 = 36.
3. Duplicates kept-first (bDisplayLODBuildings "0", sTestFile1
   "Fallout3.esm") — ACCEPTABLE, disclosed: no exe default exists for these
   in the ledgers; duplicates are removed and the choice is recorded.
4. Seek forwards (offset, 1), modelled as offset-from-start — UNPROVEN,
   disclosed: the slot's origin semantics are genuinely absent from the
   traced TUs (canon body is only `m_08->v4(arg, 1)`). Not contradicted by
   canon; remains an open modelling risk, does not block the data/reader
   verdict but is NOT itself verified.
5. ReadInt64/ParseSignedInt over the real core parser — UNPROVEN, disclosed:
   canon's inner parser in the decomp TU is itself a stand-in (sets neg=0,
   returns reader->read(count) when charAt(0) >= 3), so no canon body exists
   to match; the wrapper sign application matches the decomp wrappers.
6. ReadToken final reset — FAITHFUL in effect: canon's v08 resets to the
   last v07(1) prepare (taken before the terminating ReadChar); the port's
   prepare-before-each-read + final reset lands on the same position.
7. strtod as longest-valid-prefix trimming — FAITHFUL approximation,
   disclosed: over the float parser's restricted charset the trimming
   reproduces C strtod's longest-valid-prefix result (incl. the
   (float) double→f32 cast); "inf"/hex-float forms cannot occur in the
   charset.

## 5. Naming — PASS
git show 47217ce added lines contain zero FUN_/DAT_/Cls_ identifiers
(checked on the PC worktree over the full diff, comments included). The new
files token_reader.rs / crc32.rs are clean. (Pre-existing FUN_ comments in
fo3_ui/src/lib.rs are not part of this diff.)

## 6. Scoped build+test (PC, windowless; disk first: A: 120.94 GB / C: 32.66 GB free — floor OK)
CARGO_TARGET_DIR=A:\tmp\s2t-w08, CARGO_BUILD_JOBS=6, cargo via
C:\Users\metal\.cargo\bin\cargo.exe.
- cargo check -p fo3_ui -p fo3_bsa: **PASS** (CHECK_EXIT=0; only pre-existing
  fo3_esm warnings).
- cargo test -p fo3_ui -p fo3_bsa: **FAIL** (TEST_EXIT=101).
  fo3_bsa: 2 passed / 0 failed. fo3_ui lib: **38 passed / 1 failed**;
  remaining fo3_ui integration binaries did not run (cargo stopped at the
  failing lib binary).
  - The 1 failure: token_reader::tests::hex_letter_a_terminates_the_parse,
    panicked at token_reader.rs:516 — parse("0xA") returned (0, false, 1),
    test expected (0, false, 2).
  - Diagnosis (defective test, NOT code): for "0xA" count = 3 and canon's
    radix test is cursor + 3 < count (0 + 3 < 3 is false), so canon never
    recognises the hex prefix for a 3-byte token; radix stays 10, the digit
    loop breaks at 'x' (i = 1), and canon returns 0 having advanced 1 —
    exactly the port code's result. The test's expectations for the 3-byte
    inputs "0xA"/"0xa" (and by the same reasoning "0xB"/"0xb", unreached
    after the first assert) contradict the canon bound. The quirk the test
    names is real but only engages on 4+-byte tokens (e.g. "0xAB" → advance
    2, value 0; "0xB1" → 177, advance 4 — both follow from the canon body).
    Same stale-test pattern as S2-V-SAVE failure F1.

## Required follow-up
Test-only fix lane on w08: correct hex_letter_a_terminates_the_parse to the
canon bounds (3-byte forms → (0, false, 1); add the 4-byte forms "0xAB" →
(0, false, 2) and "0xB1" → (177, false, 4) to actually cover the >'A' quirk),
then S2-V-INI re-run of cargo test only. No code change is warranted.
S2-V-INI done; slot released.
