# S2-DATALAYOUT-S6C-FIX — STATUS (VM fix lane, in progress)

Lane: fix RA-DATALAYOUT-S6C defects in clone step2-scratch-datalayout-s6c-draft/work,
branch datalayout-s6c-draft (base 63eef6a). Fixes go into the extractor/census/
generator (tools-datalayout-s6c/); the manifest is regenerated, never hand-edited.
Authorization: owner go-ahead 2026-12-06 11:48 JST covers git/builds/tests on
project worktrees; execution-risk notices on project output recorded, work continues.

## Root causes identified (from RA STATUS + own canon reading)
- Held CSpeedTreeRT/A616E0 fields: `_eval_const_expr` substitutes identifiers with
  regex `[A-Za-z_]\w*`, which matches the `x1c` inside hex literals (`0x1c`) and
  fails -> every hex / hex-expression array length (`char unk14[0x1c]`,
  `A616E0Entry* m_entries[0x2c9]`, `char reserved[0x45-0x10]`) was unevaluated.
- Phantom hkMatrix3 field `this` (type `*`): a non-declarator statement inside the
  block body leaked through field parsing; no keyword/punctuation guard existed.
- g_ VA losses: extractor only decoded VA from `DAT_`/`str_` names; canon
  `g_<hex>`-coded names (pure, `g_unk<hex>`, `_arg1`-suffixed, and trailing
  `_<7-8 hex>` components) fell through to va=0, and gen_port blanked the name.
- Junk globals (G083:6 x4, G091:17 x2): (a) globals loop stripped `__declspec(...)`
  with regex `[^)]*`, stopping at the inner `)` of `align(16)` and leaving a
  leading `)` in the type (`) const float` etc.); (b) extern initializers
  (`extern const float DAT_0104da4c = 1.19...e-7f;`) were not stripped, so the
  declarator-name regex matched the trailing `f` of the float literal.
- S022 str_00ea72a0: ADJUDICATED REAL (see below).

## S022 adjudication (item 5) — REAL canon global, keep landed
Canon evidence: f3blk_00ba0000_o2.cpp:3036 declares it on the same line as two
other externs: `extern char str_00ea72a0[];` (after `extern Logger DAT_01068a70;`),
and :3065 uses it (`DAT_01068a70.FUN_0042f100(str_00ea72a0,0x44)`); the exe
bytes at 0x00ea72a0 are the string "no frond geometr..." matching that log call,
and f3_decomp/build/units.json maps the mangled symbol
`?str_00ea72a0@tree_ba4bd0@f3m_00ba4bd0@@3PADA` to 0x00ea72a0. The RA census
missed the declaration (multiple extern statements on one line after an inline
struct definition). It stays landed exactly as-is (va + char + init bytes).

## SlotObject (item 6) — RA diff is a pairing artifact; canon SlotObject is `int`
The struct literally named SlotObject (blk_00a60000_o2.cpp:1487, the one
g_pendingTable points to) declares `int m_iObjectReferenceCount; // +0x04`.
The `long` at :941 belongs to class NiShader and the `long` at :1281 to
FUN_00a61ec0_cls — both also have a field of that name, and the RA matcher paired
blocks by field-name sequence. Extractor span check confirms the selected block
is the :1487 SlotObject. Keeping `int` (canon-faithful); RA-2 to adjudicate.

## Results (regeneration done; element diff in step2-scratch-datalayout-s6c-fix/element_diff.txt)
- Item 1 DONE: hkMatrix3 (hkmatrix3.cpp) 64/4 fields -> 48/3 fields; phantom
  `this` removed (guard in both the plain-declarator and function-pointer
  paths of parse_fields, plus the census counter). Totals: structs 117,
  fields 684 -> 683, globals 1182 (unchanged count), enums 1/2.
- Item 2 DONE: all 56 offset--1 fields now have canon offsets; 10 of 11
  size--1 structs now sized (five 13-field CSpeedTreeRT -> 160, 6-field -> 72,
  5-field -> 72, 7-field -> 100, 4-field -> 72, A616E0Pool -> 19992 with
  m_buckets @0 size 19992 arr 7 — all matching the RA's computed values).
  fields_known_offset 628 -> 683 (every landed field). The one remaining
  size--1 struct is the defensible hold: Alloc with base
  std::allocator<Outer> (STL type defined nowhere in the 16 canon files).
  Root cause was the hex-literal identifier-substitution bug in
  _eval_const_expr (see above).
- Item 3 DONE: address-coded globals now land VA + canon name. 43 records
  changed VA 0 -> real VA: the RA's 18 `g_<8hex>`/`g_unk<8hex>` records plus
  the same canon address-coding forms the RA list itemized by type only
  (`g_..._arg1`, `g_aspObjects_11f4514`, `g_kSettings_11f4600`,
  `g_target_00...`, `g_vtblInst...`, `g_011c5f80`, `g_01269fe8`, ...) and 4
  `_DAT_`/`_data_` address-coded names of the same class. gen_port now keeps
  canon `g_` names in the manifest (DAT_/str_ names remain VA-only).
  init_bytes follow the unchanged .data/.rdata-raw rule (e.g.
  g_vtblInst0104da28 and DAT_0104da4c gained exe bytes; .rsrc/BSS VAs none).
- Item 4 DONE: junk records gone. Rule changes: (a) __declspec stripping in
  the globals harvest is balanced-paren (strip_declspec), not `[^)]*`;
  (b) extern initializers are stripped before declarator parsing;
  (c) harvest guard: a parsed type containing `)` or `=` is never emitted.
  The G083:6 x4 and G091:17 x2 junk-typed records are replaced by the real
  canon declarations they garbled (`const float`/`float` DAT_01017d10,
  DAT_010c71e0, DAT_01267e30; `const __m128` g_signClear; `const float`
  g_absMask/g_rowMask; DAT_0104da4c now lands as itself instead of the
  junk name `f`).
- Item 7 caveats:
  - const-dropped type strings FIXED: _clean_type and the statement-leading
    strip no longer drop const/volatile. Changed records: NiFixedString
    m_kHandle -> `const char*`, BB5F0C0RTTI m_pcName -> `const char*`,
    m_pBaseRTTI -> `const BB5F0C0RTTI*` (exactly the RA's three).
  - base=0 for hkReferencedObject / empty-block size-0: KEPT as the
    slice's recorded convention, now stated explicitly in the generated
    manifest header. Reason: the manifest records the member layout the
    canon blocks in the 16 slice files declare; hkReferencedObject is not
    defined in those 16 files (whole-canon definition
    f3blk_00560000_o2_2.cpp:1243 gives 8, which would make ReferenceObject
    8 and RagdollInstance#1 48 — RA-2 adjudicates whether whole-canon
    scope should override the slice scope). Asserting MSVC's empty-class
    sizeof=1 for the ~20 memberless stand-in blocks would likewise
    invent sizes canon text does not state and shift dependent offsets.
  - single-struct vptr inconsistencies: ADJUDICATED as RA pairing
    artifacts. FUN_00a744a0 and FUN_00aa09c0_base are not selected blocks
    in this slice at all; among selected 0-field blocks the vptr rule is
    consistent (DeviceInterface 2 virtuals -> 4/4; S_a819e0_O virtuals ->
    4/4; non-polymorphic memberless blocks -> 0/1 under the size-0
    convention above).
- Item 8 DONE: full before/after element diff (keyed by file+span for
  structs/fields, file+VA+name for globals) shows ONLY the intended
  record classes above — 24 struct/field diff keys + the global classes
  listed; no other record changed. Census re-run (census.py, coverage =
  every declarator form in the selected blocks, stated in its docstring):
  declared 683 == landed 683, dropped 0, mismatched structs 0.
- Manifest test strengthened: gen_port now also emits independent-literal
  tests (hkmatrix3_literals, a616e0_pool_literals, speedtree_literals,
  g_global_literals) whose expected values are hard-coded from canon, not
  derived from extractor output, so extractor-level errors of the fixed
  classes fail the suite. The extractor-diff test remains as a
  generator-consistency check only.

## Progress
- [x] Item 1 phantom hkMatrix3 (size 64->48, fields 684->683)
- [x] Item 2 wrongful holds (56 fields + 10 structs; Alloc/stl hold stays)
- [x] Item 3 g_ globals VA+name landed
- [x] Item 4 junk globals removed (rule changes stated)
- [x] Item 5 S022 adjudication — DONE (above, real, kept)
- [x] Item 6 SlotObject — adjudicated (above, `int` is canon)
- [x] Item 7 caveats (base=0 / empty-block / const / vptr)
- [x] Item 8 regenerate + before/after diff + census re-run
- [x] Tests re-run DONE: quota had freed; `cargo test -p fo3_physics`
  under flock (PATH incl. toolchain 1.99.1 bin, CARGO_BUILD_JOBS=2,
  private target dir in the fix scratch, deleted after): **51 passed /
  0 failed** (48 lib incl. the 4 new independent-literal tests, + 1 + 2
  integration; doc-tests 0). The RA's unverified lane claim was 47/0;
  the +4 lib tests are the new literal tests added by this lane.

## Commits (branch datalayout-s6c-draft, tree clean)
- db922a4 DL-S6c fix: extractor/census/generator root-cause fixes
- e738dad DL-S6c fix: regenerate manifest (117 structs, 683 fields, 1182 globals)
