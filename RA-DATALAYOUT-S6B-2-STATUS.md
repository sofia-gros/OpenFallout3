# RA-DATALAYOUT-S6B-2 — STATUS (confirmation re-audit, READ-ONLY, VM-only)

Lane: RA-DATALAYOUT-S6B-2. Target: FIX commit `6cea0f4` on branch
`datalayout-s6b-draft` (on top of draft `6baa510`). Canon: f3_decomp @
f5bac1b ✓ (git log verified). Exe MD5 `cca1519163124089e768cfe336c416a5`
✓ (asserted in the extractor output header; extractor re-run by me
reproduced it). No code/ledger/draft modified. PC untouched.
Scratch: ~/workspace/openfallout3/ra-s6b2-scratch/ (mycensus.py,
census_out.txt, rediff.py, rediff_out.txt, extract_prefix.txt, repro/).

## HEADLINE VERDICT: the FIX is verified — but DL-S6b is NOT fully audit-clean

Every claim the FIX lane made about its own scope checks out under my
independent census, my own semantic re-diff, and a byte-identical
extractor re-run: the 17 dropped fields are landed with canon values,
the 13 PASS rows are element-for-element unchanged, the holds are
exactly the genuine set, and the G302:43 Holder selection is correct.

Two findings keep the slice from being fully clean:

1. **My census surfaces 2 further unlanded declarators that BOTH
   prior censuses missed** — the anonymous-union members `b` and `a`
   of `Scratch` in G312:22 (a row the first audit PASSed and the fix
   did not touch). Landed Scratch is size 0 / 0 fields; the canon
   layout is determinable in-file and is 12 B (see item 2).
2. **The draft-STATUS correction section contains one inaccurate
   withdrawal**: the seven row totals (151/254/196/81/147/118/77) DO
   appear in rows286.tsv, each on its own row (see item 6). The
   original audit's "do not appear" claim was wrong, and the fix lane
   repeated it.

## Item verdicts

1. **The 10 previously FAILed rows — PASS.** My semantic re-diff
   (pre-fix `6baa510` extract_out vs post-fix `6cea0f4`, structs keyed
   by row/name/occurrence, full field tuples compared) shows exactly
   **+17 landed fields** across the 10 rows (G302:9 +2, G302:17 +1,
   G302:43 +2, G302:45 +2, G303:3 +1, G306:4 +2, G306:7 +2, G307:4 +1,
   G308:41 +3, G308:43 +1) — precisely the audit's 17 drops. Spot
   values verified against the canon text and the landed output:
   - Island **100** (pad arr=92 @0, arr @92, count @96); Ctx7a6d70
     **36** (pad @0/28, entries @28, count @32) ✓
   - S00dfa940_Simplex **9,720** (m_usTrailingValue arr=186 @32,
     size 9,672 = 186 × 52) ✓
   - ThisClass **272 in both** G306:4 and G306:7 (pad @8/24,
     pad2 @80/144) ✓
   - hkpMoppDefaultAssembler **exactly 92**, m_codeInfo @40 size 16
     type `hkpMoppCode::CodeInfo`, m_params @56 ✓
   - S_00d27820_Node knock-on **200**; S_00d27820_Arr 8 with the
     recovered `data` @0 (`S_00d27820_Node**`) ✓
   - G308:41 Node (pad-bearing occurrence) 8→**72**;
     FUN_00e06c40_class 4→20 in both G308:41 and G308:43; Box 6→26 and
     Holder 4→52 in both G302:43 and G302:45 ✓
   - hkReferencedObject **4** (m_memSizeAndFlags @0/2,
     m_referenceCount @2/2) ✓
   My census (item 2) name-matches every struct in these 10 rows
   against the canon bodies with zero name diffs.
2. **Own text-level field census — FAIL by 2 (one struct, one row).**
   My census is a fresh implementation with a different lineage from
   both prior scripts: brace-matching block finder over
   comment/string-stripped canon text; direct-member statements by
   excising nested brace spans and splitting on `;`; declarator names
   by a last-identifier rule with array-length contents stripped
   (hex lengths, `::`-scoped, elaborated and qualified types all
   count; functions, typedefs, statics, nested definitions and
   forward declarations do not). Matching to landed structs is by
   best field-name-multiset overlap, not by the extractor's
   trace-count logic. Result: **found 6,427 / landed 6,425 /
   dropped 2**, with per-row reconciliation exact for 22 of 23 rows
   and per-struct field-name lists identical everywhere except:
   - **G312:22 `Scratch`: canon declarators `b`, `a` not landed.**
     Canon (hkpmoppdefaultsplitter.cpp:765): `struct Scratch { union
     { SplitLess first; SplitRange range; } b; union { PositionEntry*
     plane; SplitLess less; } a; };`. Landed: Scratch size 0,
     0 fields, and it is in **no hold class**. The layout is
     determinable from in-file types: SplitLess = 0 (empty, landed),
     SplitRange = 8 (landed), PositionEntry* = 4 → b = 8 @0,
     a = 4 @8, **Scratch = 12**, not 0. Both prior censuses missed
     this because both excise nested blocks together with their
     trailing declarators; anonymous unions have no name to match, so
     their member declarators vanish from the count. (I swept all 23
     canon files for other `} name;` declarators: every other
     occurrence is a function-local variable, and the one other
     in-struct case — the anonymous-union `f26`/`flags26` inside
     hkpSimulationIsland in G302:43/45 — belongs to a struct that is
     not selected in those rows, so Scratch is the only selected-block
     instance.) This is a pre-existing defect in a previously-PASSed
     row, outside the fix's scope, but it means "dropped = 0" does
     not hold for the slice as a whole.
   Reconciliation with the fix lane's total: their 6,425 found =
   6,425 landed is correct *within their census lineage*; the +17/−5
   reconciliation (6,430 → 6,425) also checks out against my numbers
   (my pre-fix-equivalent found would be 6,432 = their 6,430 + the
   same 2 Scratch declarators).
3. **G302:43 Holder adjudication — the FIX is CORRECT.** Trace text
   (rows286.tsv, row ledger-G302.tsv:43) contains exactly one Holder
   entry: `STRUCT Holder (2 fields)`. The canon file
   (hkpworldoperationutil.cpp) contains exactly one `struct Holder`
   (line 963): `char pad[0x30]; Box* box;` = 2 fields, 52 B — the
   block now landed (pad @0/48, box @48). The removed second "Holder"
   was the canon file's **`AudioHolder`** block (line 2430; 5 fields:
   m_cursor, unk04, unk08, unk0c, m_pAllocator), which the pre-fix
   extractor landed under the name `Holder` (pre-fix extract_out
   file=4: idx=165 Holder 1 field/size 4 and idx=181 Holder 5
   fields/size 20) after the no-exact-match fallback swept it in;
   AudioHolder is named by no trace entry in this row. Excluding it
   is correct, and G302:43 structs 41→40 is a selection correction,
   not a drop. One wording refinement to the fix report: the 5-field
   block is named `AudioHolder` in canon, not `Holder` — it only
   carried the name Holder in the pre-fix extractor's output.
4. **The 13 previously PASSed rows — PASS (zero changed elements).**
   My semantic diff of `6baa510` vs `6cea0f4` extractor output (every
   struct size/align/base and every field name/arr/offset/size/type,
   keyed by row/name/occurrence) shows changes **only** in the 10
   FAIL rows plus the G302:43 Holder removal; the 13 PASS rows
   (G302:14, G302:19, G304:3, G304:5, G305:5, G305:8, G308:4, G309:3,
   G310:9, G310:12, G311:8, G312:3, G312:22) have 0 changed structs.
   (G312:22 is unchanged — which is precisely why the Scratch defect
   in item 2 survives.)
5. **Remaining holds — PASS.** Recounted from the post-fix data
   lines: **30 fields at offset −1** (G302:17 8, G302:43 8, G302:45 8,
   G305:8 4, G306:4 2 — exactly the audit-verified genuine set of
   template-type fields and expression-length arrays) and **8 structs
   at size −1** (G302:17 1, G302:43 2, G302:45 2, G305:8 1, G306:4 2).
   The spurious `mutable` hold is gone: hkReferencedObject's
   m_referenceCount lands @2/2 and the struct is size 4 (was −1).
   New totals verified from data lines: 643 structs / 6,425 fields /
   204 globals / 0 enums.
6. **Draft-STATUS correction section — PARTIAL FAIL.** Verified
   accurate: the 17-drop classes and corrected totals (643 / 6,425 /
   30 / 8), all corrected sizes, the Holder selection note (subject
   to the AudioHolder naming refinement in item 3), and **G302:14
   unique count 24** (recounted by me from rows286.tsv: 40 entries,
   24 unique names ✓). The original draft text above the correction
   is preserved unchanged ✓. **Inaccurate:** the correction withdraws
   the claimed row totals (151/254/196/81/147/118/77) as "do not
   appear in the rows286 trace text" — they do appear, each exactly
   once and each on its own row, in the final column of rows286.tsv
   ("(151 struct/union types)" on ledger-G302.tsv:14, 254 on
   G302:43, 196 on G302:45, 81 on G303:3, 147 on G308:41, 118 on
   G308:43, 77 on G312:22). The first audit's contrary claim was
   itself mistaken, and the fix lane's "re-verification" repeated the
   error. The draft's original wording ("the row's own summary claims
   more types: G302:14 (151 claimed / 40 entries, …)") was in fact
   supported by the trace text; the withdrawal should itself be
   withdrawn. This is a documentation defect only — no landed element
   depends on it.
- **Reproducibility (supplementary):** I re-ran the committed
  post-fix extractor from a scratch copy: extract_out.txt md5
  `68bcff664c3da6c334442bd881b12717`, byte-identical to the committed
  output and to the fix lane's claimed md5 ✓. (Cargo tests were not
  re-run by me; the fix lane's reported 46-passed run is consistent
  with the byte-identical artefacts but remains their evidence.)

## Bottom line for the parent

The fix commit `6cea0f4` does exactly what it claims: all 10
previously FAILed rows (G302:9, G302:17, G302:43, G302:45, G303:3,
G306:4, G306:7, G307:4, G308:41, G308:43) are now element-clean with
canon values, the Holder judgment call is correct, the 13 PASS rows
are untouched, and the remaining 30 offset-−1 / 8 size-−1 holds are
the verified genuine set. Those 22 rows are audit-clean.

DL-S6b as a whole is **not yet fully audit-clean**, for two bounded
reasons: (a) **G312:22 `Scratch`** — 2 anonymous-union member
declarators (`b`, `a`) unlanded and unheld, landed size 0 vs canon
12; a small extractor follow-up (land anonymous-union member
declarators, or at minimum record Scratch's union members) plus
re-audit of that one row would close it; (b) the draft-STATUS
correction section's withdrawal of the seven row totals is factually
wrong and should be corrected in the document (the totals are in
rows286.tsv, on their own rows). Neither issue touches the fix's own
10 rows.
