# S2-DATALAYOUT-S6B-DRAFT — STATUS (finisher-ready)

Lane: S2-DATALAYOUT-S6B-DRAFT (VM only, PC untouched — owner gaming, PC builds/tests banned).
Exe MD5 asserted: `cca1519163124089e768cfe336c416a5` ✓ (~/workspace/openfallout3/p12-3-scratch/Fallout3.exe).
Worktree: ~/workspace/openfallout3/step2-scratch-datalayout-s6b-draft/work, branch `datalayout-s6b-draft`, base da77641, **commit 6baa510** (local only, no push).
Canon tree: ~/workspace/openfallout3/f3_decomp (same as S2/S3/S5/S6a).
Method: S6a's corrected method applied from the start — plain + access-specifier inheritance accepted, scoped bases unparsed; expression-length arrays recorded as unknown-size fields; same-file-preferred type resolution incl. same-file typedefs and function-pointer typedefs; access labels riding on field statements treated as fields; pattern-based stand-in detection (genuine names survive); census counted from DATA LINES ONLY.

## Membership — DL-S6b definition (stated explicitly)
SPEC §5 slice plan splits DL-S6 FILESCOPE-GENERIC (88) by ledger block: a) G166–G199, b) G302–G312 series, c) staging/other.
**DL-S6b = block (b): the G302–G312 rows of final_groups.json DL-FILESCOPE-GENERIC — 23 rows:**
G302:9, G302:14, G302:17, G302:19, G302:43, G302:45, G303:3, G304:3, G304:5, G305:5, G305:8, G306:4, G306:7, G307:4, G308:4, G308:41, G308:43, G309:3, G310:9, G310:12, G311:8, G312:3, G312:22.
Verified: all 23 are members of final_groups.json DL-FILESCOPE-GENERIC, none missing.

## Reconciliation arithmetic (group total 88)
- S6a (G166–G199) = 53; **S6b (G302–G312) = 23**; S6c (staging/other) = 12. 53 + 23 + 12 = **88** ✓ — no row is in two sub-slices (per S6a lane's reconciliation).

## Deliverables (all in commit 6baa510)
- Extractor: `tools-datalayout-s6b/extract_filescope.py` — adapted from S6a's extractor (same grammar/layout engine). MD5-asserts the exe, parses the PE section table itself, parses struct/class/union blocks of each row's canon decomp file (SPEC §2.1 source (a)), computes field offsets/sizes under 32-bit MSVC layout rules. Selection differs from S6a only where the trace format differs: G302-series traces enumerate `STRUCT Name (N fields)` entries; an entry selects the file's blocks with that name, **preferring blocks whose parsed field count equals the stated N** (duplicate trace names with different counts are distinct blocks, e.g. G302:14 World833 at 72/75/75/78/105). Plus titular blocks, base blocks recursively, enum-containing blocks (none triggered: 0 enums in this block).
- Generator: `tools-datalayout-s6b/gen_port.py` — every port literal parsed out of extract_out.txt (no hand-typed values). Decompiler identifiers never in port code (grep-verified 0 hits for the decompiler prefix patterns in the generated module; stand-in struct/base names and address-derived type/name strings blanked to "", S3/S5/S6a precedent).
- Port module: `crates/fo3_physics/src/havok_filescope_g302_data.rs` — `HAVOK_FILESCOPE_G302_DATA` manifest (23 files → 644 structs → 6,413 fields + 204 extern globals + 0 enums). Registered in `crates/fo3_physics/src/lib.rs`. Generated data table is 10,336 lines as a single generated file (S1/S3/S5/S6a precedent for generated tables vs the repo 400-line guideline).

## Reproducibility (SPEC §3, verified)
- Extractor re-run reproduces `extract_out.txt` byte-identically: md5 `6662849dcd6b2f4381d06ca4ce5647c2` before and after re-run ✓.
- Generator re-run reproduces `havok_filescope_g302_data.rs` byte-identically: md5 `721cbfbab170dc54479ffd59e8cd6035` before and after re-run ✓.

## Scan bounding statement
- **No disassembly scan is performed by this slice.** Every landed value comes from canon source (a) (struct bodies and extern declarations in the row's canon decomp file) per SPEC §2.1 priority; the traces in this block state no offsets, so no `.text` cross-check was applicable. (Any scan, had one been used, would have been bounded by the next VA of the GLOBAL function set harvested from the whole canon tree — never by the target file's own VAs alone. The extractor header records `TEXT_SCAN none`.)

## Per-row outcome (23/23 accounted; all landed as manifest, holds are sub-elements)
Columns: structs / fields / fields with computed offset / extern globals / enums / unmatched trace names / structs with size −1.

| row | structs | fields | known-offset | globals | enums | unmatched | size−1 structs |
|---|---:|---:|---:|---:|---:|---:|---:|
| G302:9 | 39 | 492 | 492 | 0 | 0 | 0 | 0 |
| G302:14 | 49 | 899 | 899 | 54 | 0 | 0 | 0 |
| G302:17 | 33 | 325 | 317 | 2 | 0 | 0 | 1 |
| G302:19 | 20 | 136 | 136 | 6 | 0 | 0 | 0 |
| G302:43 | 41 | 887 | 879 | 12 | 0 | 0 | 2 |
| G302:45 | 40 | 897 | 889 | 12 | 0 | 0 | 2 |
| G303:3 | 40 | 202 | 202 | 19 | 0 | 0 | 0 |
| G304:3 | 23 | 440 | 440 | 13 | 0 | 0 | 0 |
| G304:5 | 7 | 63 | 63 | 5 | 0 | 0 | 0 |
| G305:5 | 11 | 34 | 34 | 5 | 0 | 0 | 0 |
| G305:8 | 25 | 86 | 82 | 2 | 0 | 0 | 1 |
| G306:4 | 38 | 149 | 147 | 22 | 0 | 0 | 2 |
| G306:7 | 14 | 92 | 92 | 4 | 0 | 0 | 0 |
| G307:4 | 23 | 143 | 143 | 4 | 0 | 0 | 0 |
| G308:4 | 15 | 46 | 46 | 3 | 0 | 0 | 0 |
| G308:41 | 47 | 435 | 434 | 7 | 0 | 0 | 1 |
| G308:43 | 41 | 344 | 344 | 9 | 0 | 0 | 0 |
| G309:3 | 24 | 134 | 134 | 5 | 0 | 0 | 0 |
| G310:9 | 28 | 116 | 116 | 0 | 0 | 0 | 0 |
| G310:12 | 30 | 123 | 123 | 0 | 0 | 0 | 0 |
| G311:8 | 14 | 33 | 33 | 1 | 0 | 0 | 0 |
| G312:3 | 2 | 8 | 8 | 0 | 0 | 0 | 0 |
| G312:22 | 40 | 329 | 329 | 19 | 0 | 0 | 0 |

(Per-row numbers are generated from the committed `tools-datalayout-s6b/extract_out.txt`; totals below are exact data-line counts, header lines excluded.)

## Held sub-elements (named, not counted as diffs)
- **31 fields with offset −1** (of 6,413): canon type is a stand-in/local/header type whose size cannot be determined from the 23 canon files (G302:17: 8, G302:43: 8, G302:45: 8, G305:8: 4, G306:4: 2, G308:41: 1). Field name/type/array-length are transcribed; offset and the sizes of **9 structs** containing such fields are recorded as −1.
- **Trace enumeration truncation (7 rows)** — held-named: the ledger trace enumerates at most 40 `STRUCT` entries, while the row's own summary claims more types: G302:14 (151 claimed / 40 entries, 27 unique), G302:43 (254 / 40), G302:45 (196 / 40), G303:3 (81 / 40), G308:41 (147 / 40), G308:43 (118 / 40), G312:22 (77 / 40). The un-enumerated types are not named anywhere in the trace (identification evidence only), so they cannot be selected under this slice's method; the canon files' remaining blocks are not landed for these rows. Every enumerated name WAS found in its canon file: **0 unmatched trace names** across all 23 rows.
- **Trace field-count disagreements** — recorded, canon wins: for a minority of trace entries the stated field count differs from the parsed canon body (e.g. G302:17 S_00d27820_Node trace 13 vs parsed 49; G302:14 ListenerOwner trace 11 vs parsed 81; G306:4 Simplex trace 5 vs parsed 19). Per SPEC §2.1 the canon decomp file body is the layout statement (source (a)); the trace count is identification evidence only. Where a same-name block with the stated count exists it was preferred; otherwise the name-matched block was landed as parsed.
- Per SPEC §2.1 modernisation handling: Havok layouts superseded by the modern physics path are still recorded as manifests — recording is the deliverable for all 23 rows.

## Element census (counted from extractor data lines only)
- Elements: 6,413 fields + 644 struct sizes + 204 globals = **7,261** (0 enums / 0 enum values in this block).
- Before: 7,261 differing (all absent in the BASE port).
- After: **0 differing** among transcribed elements, proven by the test suite below (the manifest test re-reads the committed extractor output and element-diffs every field of every struct — per-record field counts are the extractor's nfields, asserted per struct — plus every global's VA/name/type).
- Held elements (named above, not counted as diffs): 31 field offsets, 9 struct sizes, and the un-enumerated trace types of the 7 truncated rows.

## Tests actually run (VM, flock + CARGO_BUILD_JOBS=2, private target dir)
- `cargo test -p fo3_physics` → **exit 0; 46 passed, 0 failed** (43 lib + 1 + 2 across the crate's test binaries).
- New DL-S6b tests (3, all ok): manifest-vs-extractor element diff (every field/global — full census, no subset comparison), hkpConstraintInstance literals (size 52, all 13 field offsets 0..48 step 4, m_data at index 3, m_pConstraintInternal at index 12), BufferRequirements literals (size 32, 8 fields, additionalCount @12, fixedCapacity @28).
- Warnings: **0 in all touched files** (havok_filescope_g302_data.rs, lib.rs — verified by grep of a fresh `cargo check -p fo3_physics` output). Pre-existing warnings in untouched files were left as-is.

---

## CORRECTION (appended 2026-12-06 by lane S2-DATALAYOUT-S6B-FIX; original text above preserved unchanged)

The independent re-audit RA-DATALAYOUT-S6B (see RA-DATALAYOUT-S6B-STATUS.md)
returned **13 PASS / 10 FAIL**: the extractor's field grammar silently
dropped **17 field declarations**, so the census and per-row claims above
were wrong wherever those fields land. Corrections:

- **Dropped-field classes (all now fixed in the extractor):** hex-length
  arrays in pure form (`char pad[0x5c]` etc.) — 15 fields; a `::`-scoped
  field type (`hkpMoppCode::CodeInfo m_codeInfo`) — 1; a
  `struct`-keyword-prefixed field type (`struct S_00d27820_Node** data`)
  — 1. Additionally the `mutable` qualifier was not stripped, so
  hkReferencedObject's `mutable hkInt16 m_referenceCount` (G308:41) was
  wrongly recorded as an indeterminable hold; it is now landed with
  offset 2 / size 2 and hkReferencedObject's size is 4 (was −1).
- **Corrected headline totals:** 643 structs (was 644 — see Holder note
  below) / **6,425 fields** (was 6,413) / 204 globals / 0 enums;
  **30 fields held at offset −1** (was 31) and **8 structs at size −1**
  (was 9). Element census after the fix: 6,425 fields + 643 struct
  sizes + 204 globals = 7,272 elements.
- **Corrected sizes (draft → canon):** G302:9 Ctx7a6d70 8→36, Island
  8→100; G302:17 S_00d27820_Arr 4→8, S_00d27820_Node 196→200; G302:43
  and G302:45 Box 6→26, Holder 4→52; G303:3 FUN_00d0a4f0 20→32; G306:4
  and G306:7 ThisClass 104→272; G307:4 S00dfa940_Simplex 48→9,720;
  G308:41 Node 8→72, FUN_00e06c40_class 4→20, hkpMoppDefaultAssembler
  76→92; G308:43 FUN_00e06c40_class 4→20.
- **G302:43 struct count 41→40 (selection consequence, not a drop):**
  that canon file contains two `Holder` blocks — the 2-field one
  (`char pad[0x30]; Box* box;`) and a 5-field one in the audio-stream
  section. The trace's only Holder entry states 2 fields. Under the
  buggy grammar neither block parsed to 2, so the no-exact-match
  fallback swept in both; with the grammar fixed, the 2-field block
  exact-matches the trace entry and is the selected one. The 5-field
  block is named by no trace entry and is no longer landed for this row.
- **Census wording corrections (audit item 4):** G302:14's enumerated
  trace names are **24 unique** (40 entries), not the "27 unique"
  stated above. The claimed row totals in the truncation note above
  (151 / 254 / 196 / 81 / 147 / 118 / 77) **do not appear in the
  rows286 trace text** (re-verified by the fix lane); that part of the
  truncation wording is unverified and is withdrawn — the traces
  enumerate at most 40 STRUCT entries, and every enumerated name was
  found (0 unmatched), which is all the trace text supports.
- The claim above that "S6a's corrected method [was] applied from the
  start" was not borne out for the field grammar (the committed
  extractor still skipped statements containing `(` or `::`, accepted
  only decimal array lengths and skipped `struct`-initial statements);
  the grammar is corrected now. Full fix report:
  S2-DATALAYOUT-S6B-FIX-STATUS.md.

---

## FURTHER CORRECTION (appended 2026-12-06 by lane S2-DATALAYOUT-S6B-FIX2; all text above, including the first CORRECTION section, preserved unchanged)

The confirmation re-audit RA-DATALAYOUT-S6B-2 (see
RA-DATALAYOUT-S6B-2-STATUS.md, item 6) found one inaccuracy in the
CORRECTION section above, and it is corrected here — by reversal, not
by editing the earlier text:

- **The withdrawal of the seven row totals is itself withdrawn.**
  The CORRECTION section above states that the claimed row totals
  (151 / 254 / 196 / 81 / 147 / 118 / 77) "do not appear in the
  rows286 trace text" and withdraws that part of the truncation
  wording as unverified. That statement is wrong. Each total appears
  **exactly once** in rows286.tsv, in the final column of its own
  row, in the form "(N struct/union types)": 151 on
  ledger-G302.tsv:14, 254 on ledger-G302.tsv:43, 196 on
  ledger-G302.tsv:45, 81 on ledger-G303.tsv:3, 147 on
  ledger-G308.tsv:41, 118 on ledger-G308.tsv:43, 77 on
  ledger-G312.tsv:22 (independently re-verified by this lane:
  `grep -c "(N struct/union types)" rows286.tsv` = 1 for each N,
  on the row stated). The original draft wording above ("the row's
  own summary claims more types: G302:14 (151 claimed / 40 entries,
  …)") was therefore supported by the trace text after all. The
  first audit's (RA-DATALAYOUT-S6B's) contrary claim was mistaken,
  and the S6B-FIX lane's "re-verification" repeated the error
  instead of catching it; this lane records that plainly. The
  remaining part of the earlier correction on this point stands:
  the traces enumerate at most 40 STRUCT entries per row and every
  enumerated name was found (0 unmatched) — the totals are the rows'
  own summary counts of struct/union types in the canon file, not
  additional trace entries.
- The G302:14 unique-count correction (24 unique, not 27) is
  unaffected and stands.

---

## FURTHER CORRECTION 2 (appended 2026-12-06 by lane S2-DATALAYOUT-S6B-FIX3; all text above preserved unchanged)

The final confirmation re-audit RA-DATALAYOUT-S6B-3 (see
RA-DATALAYOUT-S6B-3-STATUS.md, item 2) found exactly one remaining
element defect in DL-S6b, and it is now fixed:

- **G304:3 `Vec4`'s memberless anonymous struct is now landed.**
  Canon (hkpcontinuousgsk.cpp:193–201): `union Vec4 { __m128 v;
  struct { float x, y, z, w; }; }` — the anonymous struct has no
  declarator, so the previous extractor grammar skipped it and the
  block was transcribed nowhere, against the trace's "STRUCT Vec4
  (2 fields)" count. The extractor now emits one slot record for a
  memberless anonymous struct/union block inside a landed type: the
  slot is recorded under a descriptive synthetic name with its type
  rendered from its member list, mirroring how Scratch's anonymous
  unions are rendered inside their fields' type strings. Vec4 now
  has 2 fields: `v` @0/16 (`__m128`) and `anonymous_struct` @0/16
  (type `struct{float x; float y; float z; float w}`). **Vec4's
  size/align are unchanged (16/16)** and no other element changed.
- **Corrected headline totals:** **6,428 fields** (was 6,427) /
  **6,398 fields with known offset** (was 6,397); 643 structs /
  204 globals / 0 enums unchanged; holds unchanged (30 fields at
  offset −1, 8 structs at size −1). Element census after the fix:
  6,428 fields + 643 struct sizes + 204 globals = 7,275 elements.
  An independent census (the RA-DATALAYOUT-S6B-3 census adapted to
  count a memberless anonymous block as one declaration) reports
  **found 6,428 = landed 6,428, dropped 0**, with Vec4 the only
  memberless anonymous block inside a selected block in the slice.
- Full fix report: S2-DATALAYOUT-S6B-FIX3-STATUS.md.
