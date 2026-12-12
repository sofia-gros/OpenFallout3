# RA-DATALAYOUT-S6B — STATUS (independent re-audit, READ-ONLY, VM-only)

Lane: RA-DATALAYOUT-S6B. Target: S2-DATALAYOUT-S6B-DRAFT commit `6baa510`,
branch `datalayout-s6b-draft`. Canon: f3_decomp @ f5bac1b ✓ (git log verified).
Exe MD5 `cca1519163124089e768cfe336c416a5` ✓ (md5sum verified).
No code/ledger/draft modified. PC untouched.
Scratch: ~/workspace/openfallout3/ra-s6b-scratch/ (census.py, census_out.txt, repro/, repro2/).

## HEADLINE VERDICT: FAIL — 13 PASS / 10 FAIL rows

The S6a defect is present in S6b, in reduced form. My text-level field
census (statement-level enumeration of the selected canon blocks, a
method that shares nothing with the draft extractor's field grammar)
finds **17 field declarations silently dropped** — absent from the
manifest entirely, in no hold class — and **at least 13 landed struct
sizes wrong**, with surviving-field offsets shifted in the affected
structs and in structs embedding them. Everything the draft *did*
transcribe reproduces exactly (per-row table, pins, holds arithmetic,
reproducibility, manifest test all verified below); the failure is
again transcription completeness of the extractor's field grammar,
which is the pre-fix S6a grammar (the draft STATUS's claim of "S6a's
corrected method applied from the start" is not borne out: the
committed extractor still skips any statement containing `(` or `::`,
accepts only decimal single-dimension array lengths in its field
regex, explicitly refuses hex lengths in its expression fallback, and
skips any statement starting with `struct`).

### Text-level census (item 1) — the numbers

- Declarations found in the 23 rows' selected blocks: **6,430**
  (raw census count 6,431, minus 1 census artefact: a merged
  function-definition chunk in hkVector4's body in hkpgsk.cpp made my
  counter invent a field `this`; canon hkVector4 has exactly the 1
  landed field, verified by reading the body).
- Landed in manifest: **6,413**. Held (transcribed, offset −1): 31 of
  the landed. **Dropped (in neither): 17.** 6,413 + 17 = 6,430 ✓ reconciles.
- Dropped by class:
  - **Hex-length arrays, pure form `char pad[0xNN]` — 15 fields.**
    The field regex takes only `\d+`; the expression fallback
    explicitly excludes `0x…` lengths from even unknown-size recording.
    (Expression forms like `pad[0x20 - 4]` *were* recorded as
    unknown-size holds — those are not in this count.)
  - **`::`-scoped field type — 1 field**: `hkpMoppCode::CodeInfo
    m_codeInfo;` in hkpMoppDefaultAssembler (G308:41). Statements
    containing `::` are skipped wholesale.
  - **`struct`-keyword-prefixed field type — 1 field**:
    `struct S_00d27820_Node** data;` in S_00d27820_Arr (G302:17) —
    the statement starts with `struct`, which is in FIELD_SKIP.
  - **Multi-dimensional arrays — 0 occurrences** in the selected
    blocks of these 23 files (hunted explicitly; this class, the
    largest in S6a, does not occur here).
  - **Function-pointer members — 0 occurrences** in the selected
    blocks (hunted explicitly; none present to drop).

### The 17 dropped fields and the size damage (draft size → canon size)

| row | struct | dropped field | size |
|---|---|---|---|
| G302:9 | Ctx7a6d70 | `char pad[0x1c]` | 8 → **36** (entries/count offsets 0/4 → canon 28/32) |
| G302:9 | Island | `char pad[0x5c]` | 8 → **100** (arr/count 0/4 → canon 92/96) |
| G302:17 | S_00d27820_Arr | `struct S_00d27820_Node** data` | 4 → **8**; knock-on: S_00d27820_Node embeds Arr by value, its size 196 → **200** and unkbc/buf offsets shift +4 |
| G302:43 | Box | `char pad[0x14]` | 6 → **26** |
| G302:43 | Holder | `char pad[0x30]` | 4 → **52** |
| G302:45 | Box | `char pad[0x14]` | 6 → **26** |
| G302:45 | Holder | `char pad[0x30]` | 4 → **52** |
| G303:3 | FUN_00d0a4f0 | `char pad[0x0c]` | 20 → **32** |
| G306:4 | ThisClass | `char pad[0x18]`, `char pad2[0x90]` | 104 → **272** |
| G306:7 | ThisClass | `char pad[0x18]`, `char pad2[0x90]` | 104 → **272** |
| G307:4 | S00dfa940_Simplex | `S00dfa940_Entry m_usTrailingValue[0xBA]` (Entry = 52 B, in-file) | 48 → **9,720** |
| G308:41 | Node | `char pad[0x40]` | 8 → **72** |
| G308:41 | FUN_00e06c40_class | `char pad[0x10]` | 4 → **20** |
| G308:41 | hkpMoppDefaultAssembler | `hkpMoppCode::CodeInfo m_codeInfo` (CodeInfo = hkVector4, 16 B / align 16, in-file) | 76 → **≥92** (exact value needs re-layout; m_params follows m_codeInfo) |
| G308:43 | FUN_00e06c40_class | `char pad[0x10]` | 4 → **20** |

All dropped fields are fully determinable from the canon files
(decimal-evaluable hex lengths; both scoped/struct-prefixed types are
defined in the same file). None is in any hold class.

## Item verdicts

1. **Text-level field census — FAIL.** 6,430 declarations found /
   6,413 landed / 31 of landed held (offset −1) / **17 dropped**,
   classes named above. Per-file census diffs (census − manifest):
   G302:9 +2, G302:17 +1, G302:43 +2, G302:45 +2, G303:3 +1,
   G306:4 +2 (+1 artefact, see headline), G306:7 +2, G307:4 +1,
   G308:41 +3, G308:43 +1; all other rows 0. The 4 template blocks my
   block-finder initially missed (S_00cb5d00_Array ×2 files,
   S00daac40_RayArgument, MergeArray) were censused by hand from the
   canon text: 3/3, 3/3, 1/1, 3/3 fields — no drops there.
2. **Element diff — FAIL (completeness); transcribed subset exact.**
   My census name/order comparison against the manifest matches for
   every struct except the 17 drops above. Per-row structs/fields/
   known-offset/globals/size−1 counts recomputed from extract_out.txt
   data lines match the draft STATUS table for **all 23 rows, 0
   mismatches**. Totals from data lines only: 644 structs / 6,413
   fields / 204 globals / 0 enums ✓. Literal pins **verified**:
   hkpConstraintInstance **52 B / 13 fields**, offsets 0..48 step 4,
   m_data at index 3, m_pConstraintInternal at index 12 (offset 48) ✓;
   BufferRequirements **32 B / 8 fields**, additionalCount @12,
   fixedCapacity @28 ✓.
3. **Membership — PASS.** The 23 rows are exactly the G302–G312
   members of final_groups.json DL-FILESCOPE-GENERIC as listed in the
   draft STATUS. Reconciliation: the group holds 87 rows in
   final_groups.json = S6a 53 + S6b 23 + 11 staging/other, and the
   12th S6c row is DL-RESIDUAL G349:409 (per the S6a audit's
   reconciliation) → slice total 88 ✓; all groups in
   final_groups.json sum to 286 ✓, disjoint.
4. **Holds — counts PASS, genuineness PASS with one exception.**
   Recounted from data lines: **31 fields offset −1** ✓ (distribution
   G302:17 8 / G302:43 8 / G302:45 8 / G305:8 4 / G306:4 2 /
   G308:41 1, matching the draft) and **9 structs size −1** ✓.
   Genuinely indeterminable: the template-type fields
   (ValueWrapper\<hkReal\> ×4, GapValue\<float\>, T) are undefined in
   the 23 files ✓; the expression-length arrays (RNode
   `int unk00[0x28 / 4]`, Agent/Obj pads) are recorded-unknown per the
   S6a-accepted method. **Exception (in already-FAIL G308:41):**
   hkReferencedObject's `mutable hkInt16 m_referenceCount` is held
   −1 only because the extractor does not strip the `mutable`
   qualifier — hkInt16 is a known 2-byte primitive, so that field and
   the struct's −1 size are not genuinely indeterminable.
   **Truncation (7 rows):** verified each of G302:14/43/45, G303:3,
   G308:41/43, G312:22 enumerates exactly 40 STRUCT entries in
   rows286.tsv, and extract_out.txt contains **0 UNMATCHED lines** —
   every enumerated name was found ✓. Two draft-STATUS inaccuracies
   (non-landing): the claimed totals (151/254/196/81/147/118/77) do
   not appear in the rows286 trace text I searched, so that part is
   unverified; and G302:14's enumerated names are 24 unique, not the
   draft's 27.
5. **Trace field-count disagreements — PASS (sample).** All three
   recorded examples verified literally in rows286.tsv and against
   the canon bodies via my census: ListenerOwner trace 11 vs parsed
   **81** ✓; S_00d27820_Node trace 13 vs parsed **49** ✓; Simplex
   (G306:4) trace 5 vs parsed **19** ✓. Canon body wins per SPEC
   §2.1(a) — correct.
6. **Reproducibility — PASS.** Re-ran the committed extractor from a
   scratch copy: extract_out.txt md5 `6662849dcd6b2f4381d06ca4ce5647c2`,
   byte-identical ✓. Re-ran the committed generator in a scratch
   tree: havok_filescope_g302_data.rs md5
   `721cbfbab170dc54479ffd59e8cd6035`, byte-identical ✓. Census
   counted from data lines only (header `#` lines excluded) ✓.
7. **Test completeness — PASS as written, scope-limited.** Read the
   test in havok_filescope_g302_data.rs: `manifest_matches_extractor_output`
   walks every STRUCT/FIELD/GLOBAL line, asserts per-struct
   `fields.len() == nfields` before the per-field walk, compares every
   field's name/type/arr/offset/size, every global's VA/name/type, and
   asserts the total field count — no subset comparison. Caveat, same
   as S6a: it binds manifest ↔ extractor output only; it cannot catch
   extractor ↔ canon errors, which is exactly where this draft fails.
   I could not re-run cargo myself (no cargo binary on this VM
   shell); the draft's reported green run (46 passed) is unverified
   by me, but the byte-identical reproduction in item 6 makes the
   test's outcome over the committed artefacts deterministic.

## Per-row table (23)

PASS = every landed element independently reproduced AND census
reconciles for the row. FAIL rows name the dropped element(s); all
other landed elements in FAIL rows reproduced exactly.

| row | verdict | evidence |
|---|---|---|
| G302:9 | **FAIL** | Ctx7a6d70 drops pad[0x1c] (8→36); Island drops pad[0x5c] (8→100) |
| G302:14 | PASS | census 899 = manifest 899; ListenerOwner 81 verified |
| G302:17 | **FAIL** | S_00d27820_Arr drops `struct S_00d27820_Node** data` (4→8; Node 196→200 knock-on) |
| G302:19 | PASS | |
| G302:43 | **FAIL** | Box drops pad[0x14] (6→26); Holder drops pad[0x30] (4→52) |
| G302:45 | **FAIL** | Box drops pad[0x14] (6→26); Holder drops pad[0x30] (4→52) |
| G303:3 | **FAIL** | FUN_00d0a4f0 drops pad[0x0c] (20→32) |
| G304:3 | PASS | |
| G304:5 | PASS | |
| G305:5 | PASS | |
| G305:8 | PASS | holds (ValueWrapper fields) verified indeterminable |
| G306:4 | **FAIL** | ThisClass drops pad[0x18] + pad2[0x90] (104→272) |
| G306:7 | **FAIL** | ThisClass drops pad[0x18] + pad2[0x90] (104→272) |
| G307:4 | **FAIL** | S00dfa940_Simplex drops m_usTrailingValue[0xBA] (48→9,720) |
| G308:4 | PASS | census reconciles |
| G308:41 | **FAIL** | Node drops pad[0x40] (8→72); FUN_00e06c40_class drops pad[0x10] (4→20); hkpMoppDefaultAssembler drops ::-scoped m_codeInfo (76→≥92); plus hkReferencedObject `mutable hkInt16` hold not genuinely indeterminable |
| G308:43 | **FAIL** | FUN_00e06c40_class drops pad[0x10] (4→20) |
| G309:3 | PASS | MergeArray (template) hand-censused 3/3 |
| G310:9 | PASS | |
| G310:12 | PASS | |
| G311:8 | PASS | |
| G312:3 | PASS | BufferRequirements 32/8 pin verified |
| G312:22 | PASS | |

## Bottom line for the parent

Do NOT flip these 10 rows: G302:9, G302:17, G302:43, G302:45, G303:3,
G306:4, G306:7, G307:4, G308:41, G308:43. The fix is again in the
extractor's field grammar only: accept hex array lengths (pure form),
accept `::`-scoped field types, do not skip statements whose type is
written with the `struct` keyword, and strip the `mutable` qualifier
in type resolution — then re-run, re-diff, and re-audit the changed
rows. (Multi-dimensional arrays and function-pointer members, the
other two S6a classes, provably do not occur in this slice's selected
blocks.) The other 13 rows, membership/reconciliation, holds
arithmetic, the trace-disagreement handling, reproducibility and the
manifest test are all verified sound and need no rework.
