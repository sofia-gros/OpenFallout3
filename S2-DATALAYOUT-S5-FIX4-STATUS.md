# S2-DATALAYOUT-S5-FIX4 — STATUS

Lane: S2-DATALAYOUT-S5-FIX4 (VM only, NO PC work). Fix the 2 class-5-corrupted
landed rows found by S2-DL-CLASS5-RECHECK in the DL-S5 slice
(branch `datalayout-s5-draft`, worktree
~/workspace/openfallout3/step2-scratch-datalayout-s5-draft/work, base 3a5a5e2).
Owner authorization: git/builds/tests on this project's worktrees pre-approved;
owner go-ahead 2026-12-06 11:48 JST covers VM draft-tree commits and scoped
cargo check/test under flock.
Scratch: ~/workspace/openfallout3/step2-scratch-datalayout-s5-fix4/
Canon: f3_decomp @ f5bac1b; exe MD5 asserted by the extractor
(cca1519163124089e768cfe336c416a5).

## Targets (from the recheck FINDINGS, verified against canon by me)
- G274:9 ConstraintInfo (hkppoweredchaindata_gs_ehsc_nogs_noehsc_variant.cpp,
  canon lines 178–190 Vector, 238–246 ConstraintInfo): landed WRONG 16/4,
  Vector fields size 0. CORRECT **80/16**: pivotA @0/16, pivotB @16/16,
  target @32/16, targetB @48/16, motors @64/12, switched @76, unk4d @77,
  unk4e @78/2. Root: in-file Vector's only member is a declarator-less union.
  Canon re-read by me 2026-12-06: matches exactly.
- G285:8 NativeGotoSchema (hkpconstraintsolversetup.cpp:2149): landed WRONG
  4/4, only relative @0. CORRECT **8/4**: header @0/4, type @0/1, b1 @1,
  b2 @2, b3 @3, relative @4/4. Canon re-read by me: matches exactly.
- G277:20 / G290:8 examined CLEAN by the recheck — do not touch.
- No other landed element may move; a third moving element = stop + report.

## Method
Port the S6a FIX3 mechanism (branch datalayout-s6a-draft @ 5e05cd5) into the
S5 extractor: synthetic-block registration for declarator-less anonymous
union/struct bodies + recursive placeholder expansion at emission, plus a
completeness census whose classifier counts the same members in the
enclosing block recursively.

## Census coverage definition (stated BEFORE counting)
A "declaration" is one data-member declarator in a named canon block body.
The count includes EVERY declarator form: plain and comma-separated
declarators; multidimensional arrays; hex-length and expression-length
arrays; function-pointer members; scoped-type members; declarators after a
nested type definition (`union {…} name;` counts as its declarators; the
nested block's own members belong to the nested block) and elaborated
`class T*` / `struct T` specifier forms; and — the class-5 clause —
**members of anonymous unions/structs nested WITHOUT a declarator are
members of the enclosing block, recursively (including anonymous structs
inside anonymous unions, and bitfield members)**. Excluded: methods,
typedefs, statics, friends, access labels, named declarator-less type
definitions, enum definitions. Reconciliation target over the slice's
selected (landed) blocks: declared = landed, dropped 0 (S5 records
unknown-size fields as landed offset −1 records, so there is no separate
held bucket in this slice's census).

## FINDING (census probe, 2026-12-06) — pre-existing NON-class-5 drops

The census probe (the S6a-corrected classifier lifted verbatim, run over the
slice's 298 selected blocks against the UNMODIFIED extractor; probe output
byte-identical to the committed extract_out.txt, so the probe is faithful)
reconciles **declared 2,267 vs landed 2,213 — 54 dropped**, of which only
**5 are class-5** (NativeGotoSchema's anon-union members; ConstraintInfo's
defect is size-side via the unselected Vector block, not a member drop).
The other **49 drops in 42 blocks** are real under the census definition
above but belong to OTHER, earlier drop classes that the S5 grammar never
handled and the S5 audits never saw (landed-vs-extractor comparisons shared
the grammar — the same blind-spot pattern as class 5):
- `public:` / access labels riding onto the next statement: parse_fields
  skips the whole statement, losing the first field after every label
  (~40 fields; e.g. hkTransformCBE7 landed 0 fields / size 0, canon
  `float m_data[16]` = 64 bytes; hkBaseE3B8's `void* m_pOwnerObject`;
  hkpBreakableConstraintDataD4E0 loses 7 declarators behind one label).
- Hex-length arrays (class 2): `char pad0[0x10];` — the declarator regex
  accepts only decimal lengths and the expression-length fallback
  explicitly excludes hex, so these are dropped (hkpHingeTransforms,
  hkpPrismaticTransforms, GenericConstraintAtomScheme, several pads).
- Scoped types (class 3): `FUN_00cf3f40::hkpConstraintInstance*
  m_pConstraintChainInstance;` dropped by the `::` skip
  (hkpConstraintChainInstanceAction landed 0 fields).
Per this lane's binding stop rule (no third landed element may move), these
49 are NOT fixed here — landing them would rewrite 42 struct records. They
are reported as a finding for a separate coordinator decision / fix lane.
Consequence for verification item (4): after the class-5 port, the census
reconciles **for the class-5 scope** (NativeGotoSchema declared 6 = landed
6; every anon-block member in the landed path counted and landed), while
the slice-wide census still shows the 49 pre-existing non-class-5 drops.
The extractor therefore emits CENSUS lines as a report (S6a format) WITHOUT
S6a's hard SystemExit, so regeneration is not blocked by the known finding.
Full per-block probe detail: scratch diag_out.txt.

## Progress
- [x] Recheck FINDINGS read; both canon definitions re-read and confirmed.
- [x] Before-images saved in scratch (extract_out_before.txt md5
      834cca1952fc2bffddd20c8eff015710, havok_file_data_before.rs).
- [x] Census probe on the unmodified extractor: declared 2,267 / landed
      2,213 / dropped 54 (5 class-5 + 49 pre-existing other-class —
      FINDING above).
- [x] FIX3 mechanism ported into tools-datalayout-s5/extract_filedata.py
      (split_nested + synthetic registration + placeholder fields with an
      anon flag, union branch in compute(), recursive expand_fields at
      emission, census_declarations + CENSUS lines ported from S6a).
      Extractor runs need PYTHONPATH=~/.local/lib/python3.12/site-packages
      (capstone lives in the hatch user site; the agent shell is root).
- [x] Regenerate: re-runs byte-identical (extract_out.txt md5
      41b3b8e8193b07c01a8cd53c3cccec88, twice). Both layouts verified from
      extractor output: ConstraintInfo **80/16** (pivotA @0/16, pivotB
      @16/16, target @32/16, targetB @48/16, motors @64/12, switched @76,
      unk4d @77, unk4e @78/2); NativeGotoSchema **8/4** (header @0/4,
      type @0/1, b1 @1, b2 @2, b3 @3, relative @4/4).
- [x] Full before/after element diff (scratch elem_diff.py over STRUCT /
      FIELD records keyed by struct idx, plus all other lines): changed
      struct records = **idx 143 and idx 224 ONLY**; the only other
      differing line is the TOTAL rollup (fields 2213→2218, known-offset
      2153→2158). G277:20 / G290:8 records unchanged.
- [~] Census: class-5 scope reconciles (NativeGotoSchema declared 6 =
      landed 6; slice landed 2213→2218 = +5 anon members; mismatched
      blocks 43→42). Slice-wide declared 2,267 vs landed 2,218 — the
      remaining 49 dropped are the pre-existing non-class-5 FINDING
      above, NOT landed by the stop rule.
- [x] Literal tests for both structs added via gen_port.py
      (constraint_info_powered_variant_literals — all 8 fields
      name/offset/size + motors type/array_len; native_goto_schema_literals
      — all 6 fields name/type/offset/size). Regenerated
      havok_file_data.rs diff vs before-image: ONLY the two struct
      entries + the two new tests.
- [x] cargo test -p fo3_physics under flock (CARGO_BUILD_JOBS=2,
      private target dir): **49 passed, 0 failed** (46 lib + 1 + 2),
      on the final content, twice (initial run + post-mutation restore
      run). Warnings in touched files: 0 (the one warning seen is the
      pre-existing fo3_esm unused-import in an untouched file).
- [x] Mutation checks (both directions, tests bite):
      (a) literal mutation — ConstraintInfo expected size 80→79 in the
      generated test: constraint_info_powered_variant_literals FAILED
      (left 80, right 79), other 5 havok_file_data tests passed.
      (b) manifest mutation — NativeGotoSchema `relative` offset 4→5 in
      the generated manifest: BOTH manifest_matches_extractor_output
      and native_goto_schema_literals FAILED (left 5, right 4).
      Restored by regeneration; final full run green (above).
      Note: mid-lane the VM hit intermittent EDQUOT ("Disk quota
      exceeded") on cargo artifact writes fleet-wide (small writes
      still landed; df showed 44G free). Workaround used: freed my own
      FIX4 target dir (839M) and ran with CARGO_INCREMENTAL=0 against
      the slice's existing draft-scratch target dir.
- [x] Byte-identical re-runs: extractor twice (extract_out.txt md5
      41b3b8e8193b07c01a8cd53c3cccec88) and generator (havok_file_data.rs
      md5 7e6f595839e28579c98cca3746b5ca23 stable across re-runs).
- [x] **Committed: e2c7fc3 on branch datalayout-s5-draft** (on top of
      3a5a5e2, local only, no push). 4 files: extract_filedata.py,
      extract_out.txt, gen_port.py, havok_file_data.rs.

## Bottom line
Class-5 fix landed and fully verified for the two recheck-flagged rows;
no other landed element moved. OPEN FINDING for the coordinator: the
49 pre-existing non-class-5 dropped declarations in 42 blocks (access-
label riding / hex-length arrays / scoped types — itemized in the
FINDING section above, per-block detail in scratch diag_out.txt) mean
the slice-wide census reads declared 2,267 vs landed 2,218. Those rows
were audit-PASSed under the shared blind spot; a separate fix lane +
re-audit is recommended before any flip of DL-S5 rows whose blocks are
in the mismatch list (scratch run1.log / CENSUS lines in extract_out.txt
name all 42).
