# S2-DL-CLASS5-RECHECK — STATUS (complete)

Lane: S2-DL-CLASS5-RECHECK (VM only, PC untouched). Re-verification only;
no slice's committed content was edited.
Scratch: ~/workspace/openfallout3/step2-scratch-dl-class5-recheck/
(inventory.py, inventory.json, dump_landed.py, s5_landed.txt,
s6b_landed.txt, FINDINGS.md).
Canon: f3_decomp @ f5bac1b; exe MD5 cca1519163124089e768cfe336c416a5.

## Verdicts

- **DL-S2 (50 rows): CLEAN.** Extractor never parses struct bodies; all
  landed values are exe bytes at ledger VAs / disasm immediates / one
  enum parse in an unaffected file. 13 rows sit in anon-containing files;
  none affected; partial holds (G321:11, G324:10, G329:20 — symbol-only
  globals, no VA) unchanged.
- **DL-S3 (40 rows): CLEAN.** Extractors read exe bytes at fixed VAs +
  disasm; canon parser touches only nimain. 20 rows in anon-containing
  files; none affected; code-side holds unchanged.
- **DL-S4 (44 rows): CLEAN.** The one landed anon-containing struct,
  AgentJob (G298:12), is CORRECT — the S4 FIX had already added
  anonymous-union expansion (sectorIndex @0x30/4 +
  forceManifoldQualityType @0x30/1, size 0x34). All other anon blocks
  (HandleSrc, Vec4_960820, FUN_00992f80_cls, Record9830,
  FNVSourceStringX, SceneObject, Command, Job) are unlanded and not
  embedded by value in landed structs.
- **DL-S5 (45 rows): AFFECTED — 2 rows.**
  - G274:9 ConstraintInfo: landed 16/4 with all four Vector fields
    size 0 @0; correct **80/16** (pivotA @0, pivotB @16, target @32,
    targetB @48, motors @64/12, switched @76, unk4d @77, unk4e @78).
    Root cause: in-file Vector's only member is a declarator-less union;
    extractor computed Vector = 0 (correct 16/16: simd @0/16, x @0,
    y @4, z @8, w @12).
  - G285:8 NativeGotoSchema: landed 4/4 with only relative @0; correct
    **8/4** (header @0/4, type @0/1, b1 @1, b2 @2, b3 @3, relative @4/4)
    — 5 members missing, relative offset and size wrong.
  - Both confined to the single struct record (no by-value embedders
    landed). G277:20 / G290:8 examined and clean (anon blocks unlanded /
    size unaffected). No hold-status changes — both rows were PASS rows.
  - Note: RA-DATALAYOUT-S5 and RA-S5-2 PASSed G274:9; their censuses
    shared the class-5 blind spot.
- **DL-S6b (23 rows): CLEAN (no wrong values).** Explicit answer on
  RA-4: its census (mycensus4.py) counted each declarator-less anon
  block as ONE slot field (`anonymous_<kind>`), NOT its inner members —
  and S6b's post-FIX3 extractor lands exactly that slot representation,
  so the one selected case (G304:3 Vec4, 16/16, slot @0/16 with type
  string preserving x/y/z/w) is value-correct. The other 12 blocks
  (44 members, hkpworldoperationutil.cpp / _rtm_variant.cpp, rows
  G302:43/45) are unselected (not trace-named), unlanded, and not
  embedded by value in landed structs. Optional, coordinator's call:
  expand Vec4's slot to S6a-style member records — representation only.

## Method

Census definition (incl. recursive declarator-less anon members) stated
in FINDINGS.md before counting. Classifier lifted verbatim (ast) from
the FIX3-corrected S6a extractor; verified on the known Vec4 case
(hkpcontinuousgsk.cpp:193–201 → 4 members ✓) before use at scale.
Per-slice file-level totals reconcile exactly with FIX3's
crosscheck_out.txt (S2 134, S3 83, S4 35, S5 40, S6b 52 members).
Landed data diffed from each slice's committed extract_out /
layout_manifest at its latest commit (S2 a2e10e7, S3 76e2dfc,
S4 2a4a33a, S5 3a5a5e2, S6b 542864d).

Full per-block evidence and correct values: FINDINGS.md in the scratch.
