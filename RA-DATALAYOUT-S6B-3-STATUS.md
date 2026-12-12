# RA-DATALAYOUT-S6B-3 — STATUS (final confirmation re-audit, READ-ONLY, VM-only)

Lane: RA-DATALAYOUT-S6B-3. Target: FIX2 commit `b25ef3d` on branch
`datalayout-s6b-draft` (on top of `6cea0f4`), worktree
~/workspace/openfallout3/step2-scratch-datalayout-s6b-draft/work.
Canon: f3_decomp @ `f5bac1b54fc8fde16294c1d6779f27407d0a117b` ✓ (git
rev-parse verified by me). Exe MD5 `cca1519163124089e768cfe336c416a5`
✓ (asserted in the extractor output header and re-asserted by my own
extractor re-run, below). No code/ledger/draft modified; PC untouched
(owner gaming — full PC ban respected). Scratch:
~/workspace/openfallout3/ra-s6b3-scratch/ (mycensus3.py,
census3_out.txt, sweep3.py, sweep3_out.txt, extract_out.txt re-run).

## HEADLINE VERDICT: DL-S6b is NOT fully audit-clean — one element remains

Items 1, 3 and 4 PASS in full. Item 2 FAILs on a narrow,
layout-neutral point: G304:3 `Vec4`'s memberless anonymous struct is
transcribed nowhere in the landed manifest — not as a field, and not
inside any field's type string (contrast Scratch, whose union members
*are* preserved in its fields' type strings). Every other element of
all 23 rows is verified clean, including the verified-genuine holds.

## Item 1 — G312:22 `Scratch` fix: PASS

Canon derivation verified by me directly in the canon file
(hkpmoppdefaultsplitter.cpp): `struct Scratch` at :765 is

```
union { SplitLess first; SplitRange range; } b;
union { PositionEntry* plane; SplitLess less; } a;
```

In-file sizes, all landed in file 22: SplitLess = 0 (empty struct,
:742; landed idx=634 size 0/align 1), SplitRange = 8 (two floats
m_kMinimumCorner/m_kMaximumCorner; landed idx=630 size 8/align 4),
PositionEntry = 32 (idx=631) so `PositionEntry*` = 4. Hence
b = max(0, 8) = **8 @0**, a = max(4, 0) = **4 @8**, **Scratch = 12,
align 4** — exactly as landed (idx=635: size 12, align 4, fields
`b` @0/8 type `union{SplitLess first; SplitRange range}`,
`a` @8/4 type `union{PositionEntry* plane; SplitLess less}`). The
ledger trace independently states "STRUCT Scratch (2 fields)"
(rows286.tsv, ledger-G312.tsv:22) ✓.

Confinement verified from `git diff 6cea0f4..b25ef3d` myself: the
only data changes are the Scratch STRUCT line (0/1/0 → 12/4/2), its
2 new FIELD lines, the TOTAL line (6,425 → **6,427** fields,
6,395 → 6,397 known-offset; 643 structs / 204 globals / 0 enums
unchanged), and the manifest's Scratch entry (size 0→12, align 1→4,
+2 FieldLayout lines). The remaining diff is the extractor's new
inline-type grammar itself. **Nothing else changed.**

Reproducibility: I re-ran the committed b25ef3d extractor from my
scratch copy — extract_out.txt md5 `8e642c64ba3eef5d67d2ca57184995e8`,
byte-identical to the committed output and to the FIX2 lane's claim.
Holds recounted by me from the data lines: **30 fields at offset −1**
(G302:17 8, G302:43 8, G302:45 8, G305:8 4, G306:4 2) and **8 structs
at size −1** (G302:17 1, G302:43 2, G302:45 2, G305:8 1, G306:4 2) —
the same verified-genuine set as RA-DATALAYOUT-S6B-2 item 5.

## Item 2 — G304:3 `Vec4` memberless anonymous block: FAIL (layout-neutral)

Canon (hkpcontinuousgsk.cpp:193–201), verified by me:

```
union Vec4
{
    __m128 v;
    struct
    {
        float x, y, z, w;
    };
};
```

Facts: Vec4 is a **union**; the anonymous struct has no declarator.
Under MSVC its members x/y/z/w are injected into Vec4's scope
(accessible as `vec.x` etc.) and occupy the same storage as `v`:
x @0, y @4, z @8, w @12, block size 16. Landed Vec4 (idx=265):
size **16**, align **16**, 1 field (`v` @0/16, type `__m128`) — so
size, align, every offset, and every embedding struct (Transform
64/16, etc.) are **canon-correct**; nothing downstream shifts.

Adjudication: the FIX2 lane's reasoning is correct on naming and on
layout — there is no declarator name for the block, and no layout
value is wrong. But "element-complete" is the standard of this
slice, and as landed the block is **not element-complete**:

- The ledger trace states "STRUCT Vec4 (2 fields)" for G304:3
  (verified in rows286.tsv) — the trace counts the anonymous block
  as a member slot. The landed manifest has 1 field. This is not
  one of the recorded trace-vs-canon disagreements where canon
  contradicts the trace: the canon body itself contains the block
  as a second member slot.
- x, y, z, w are named declarations — one nesting level down, the
  same position Scratch's union members (first/range/plane/less)
  occupy. Those *were* preserved, inside Scratch's field type
  strings (`union{SplitLess first; SplitRange range}`). For Vec4,
  nothing anywhere in the manifest records x/y/z/w or the block:
  the information is simply absent, not represented in another form.
- Consequently FIX2's "dropped = 0" is exact only under its stated
  restriction (declarations carrying a declarator in the enclosing
  block). Under the slice's element-level standard there is **1
  unlanded member slot** (4 named sub-members) in G304:3.

Remedy (small, mechanical, no layout change): land one slot record
for the anonymous block in Vec4 — e.g. a field @0 size 16 whose type
string renders the block (`struct{float x; float y; float z;
float w}`), mirroring how Scratch's anonymous unions are rendered
in their fields' type strings. That makes Vec4's field count match
both the canon body and the trace's 2, at offsets/sizes already
landed. Until that is done, G304:3 is not fully element-clean.
Severity is transcription-only: no size, offset, or align anywhere
in the slice depends on it.

## Item 3 — Broader sweep (S6a fourth drop class, both forms): PASS

My own fresh census (mycensus3.py — new implementation: brace-matched
block finder, top-level statement splitter, declarator counter that
counts (a) declarators trailing ANY inline type definition —
anonymous `} name;`, named `struct Info {…} m_info;`,
`struct Range {…} ranges[3];` — and (b) elaborated-specifier fields
`class/struct T* name;` with no brace body; memberless anonymous
blocks counted separately as 0 declarations):

- **found 6,427 = landed 6,427, dropped 0**; per-struct field-name
  lists identical for all 643 landed structs (0 mismatches, 0
  unmatched landed structs — my finder also matched the 4 template
  blocks both prior censuses needed hand-counting for, and their
  fields are included in the 6,427).
- Exactly **1 memberless anonymous block inside a selected block**
  in the whole slice: G304:3 Vec4 (item 2). No other.
- Form instances inside **selected** blocks, complete list:
  Scratch `b`, `a` (G312:22, Form A — landed ✓) and
  S_00d27820_Arr `data` (`struct S_00d27820_Node** data;`, G302:17,
  Form B — landed ✓). **No selected-block instance of either form
  is unlanded** (other than the declarator-less Vec4 block, item 2).
- Every other instance in the 23 canon files sits in a block that
  is **not selected** for its row, or is a function-local variable —
  i.e. outside the slice's selection, not dropped from a landed
  struct. Verified individually: `ranges[3]` after named
  `struct Range {…}` in S_00e07da0_Bounds / Bounds / Node07400 /
  Region07400 (G308:41 and G308:43 — none of these blocks is named
  in either row's trace; "Bounds" does not appear in the G308:41/43
  trace text at all); the anonymous-union `f26`/`flags26` inside
  hkpSimulationIsland (G302:43/45, not selected — as RA-S6B-2
  already found); elaborated-specifier fields in WorldRec,
  Cb5750_Deferred, F3_Deferred, IslandList, hkpWorld,
  hkpConstraintInstance, hkpCollidable, hkpEntity, hkpWorldCinfo,
  hkConstraintInternal, hkMotionState, hkpMotion (G302:43/45 — none
  of these names appears in either row's trace entries; they are
  part of the rows' trace-truncation hold, 254/196 claimed vs 40
  enumerated); function locals `v`/`tail` (G307:4), `timer`/
  `timing`/`state` (G302:14), `h` (G312:22). The S6a-style named
  form `struct Info {…} m_info;` has **no instance at all** in a
  selected S6b block.

## Item 4 — Draft-STATUS documentation state: PASS

S2-DATALAYOUT-S6B-DRAFT-STATUS.md read end-to-end by me. The three
layers are preserved verbatim and are now mutually consistent:

- Original draft text (commit 6baa510 figures: 644/6,413, 31 held,
  9 size−1, "27 unique" for G302:14) stands unedited above the first
  CORRECTION, as a historical record.
- First CORRECTION (S6B-FIX): the 17-drop classes, corrected totals
  643/6,425/30/8, corrected sizes, the Holder selection note, and
  the G302:14 24-unique correction — all verified accurate by
  RA-DATALAYOUT-S6B-2 and not disturbed since. Its one error (the
  withdrawal of the seven row totals) is explicitly identified as
  an error in the layer below, not silently edited.
- FURTHER CORRECTION (S6B-FIX2): reverses that withdrawal. I
  re-verified its central claim programmatically against
  rows286.tsv: each of 151/254/196/81/147/118/77 occurs **exactly
  once** in the file, in the form "(N struct/union types)", and
  each on its own stated row (151→ledger-G302.tsv:14,
  254→G302:43, 196→G302:45, 81→G303:3, 147→G308:41, 118→G308:43,
  77→G312:22). The original truncation wording is therefore
  supported, the further correction says so plainly, attributes the
  error to the first audit and the FIX lane's repeated
  "re-verification", and leaves the 24-unique correction standing.
  No remaining contradiction between the three layers that I can
  find: the only superseded statements (original totals, the first
  correction's withdrawal) are each superseded by a named,
  appended correction — the document's end state is accurate.

## Overall verdict

**DL-S6b's 23 rows are not yet fully audit-clean — by exactly one
element.** Settled and verified by this audit: the Scratch fix
(item 1), the broader S6a-class sweep with my own census at
found = landed = 6,427 / dropped = 0 for every declarator-carrying
declaration (item 3), and the documentation record (item 4). The
partial rows' holds (30 offset−1 fields / 8 size−1 structs in
G302:17, G302:43, G302:45, G305:8, G306:4, plus the 7 trace-truncated
rows' un-enumerated types) carry verified hold reasons and are not
diffs. The single remaining defect is G304:3 Vec4's memberless
anonymous struct: layout-correct as landed (16/16, all offsets
right) but transcribed nowhere, against the trace's 2-field count
and the canon body's second member slot. One slot record of the
form used for Scratch's unions closes it; a confirmation pass over
that one struct would then make DL-S6b fully audit-clean.
