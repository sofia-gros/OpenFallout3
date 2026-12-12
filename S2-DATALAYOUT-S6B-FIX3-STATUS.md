# S2-DATALAYOUT-S6B-FIX3 — STATUS (one-element fix, complete)

Lane: S2-DATALAYOUT-S6B-FIX3 (VM only, PC untouched — owner gaming,
full PC ban respected). Worktree:
~/workspace/openfallout3/step2-scratch-datalayout-s6b-draft/work,
branch `datalayout-s6b-draft`, on top of FIX2 commit `b25ef3d`.
Scratch: ~/workspace/openfallout3/s2-s6b-fix3-scratch/ (pre-fix
extract_out/manifest copies, adapted census + its output, cargo
check output, private CARGO_TARGET_DIR).

## The defect (RA-DATALAYOUT-S6B-3, item 2)

G304:3 `Vec4`'s memberless anonymous struct was transcribed nowhere
in the landed manifest, though the ledger trace counts Vec4 as
2 fields and the canon body contains the block as a second member
slot. Layout was already canon-correct (16/16); the defect was
transcription-only.

## Canon verified by me directly

f3_decomp `src/havok/physics/internal/collide/gjk/continuous/hkpcontinuousgsk.cpp:193–201`:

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

## The fix (extractor pipeline, no hand-edited data)

`tools-datalayout-s6b/extract_filescope.py`, `parse_fields`: the
inline-type branch previously skipped every inline definition with
no trailing declarator. Now:

- a **named** inline definition with no trailing declarator stays
  skipped (it is a nested type definition, not a field);
- an **anonymous** inline struct/union definition with no trailing
  declarator is itself one member slot of the enclosing block, so
  the extractor emits one slot record for it: a descriptive
  synthetic name (`anonymous_struct` / `anonymous_union`, suffixed
  if repeated in one block) and the type recorded as the same
  ("inline", kind, member list, not-pointer) tuple the FIX2 grammar
  uses for declarator-carrying anonymous types — so the type string
  is rendered from the member list exactly as Scratch's anonymous
  unions are rendered in their fields' type strings, and layout is
  computed from the member list by the existing pseudo-block path.

Extractor + generator were re-run; both outputs regenerated through
the pipeline, never hand-edited.

## Result for Vec4 (idx=265, file 7)

- Before: `size=16 align=16 nfields=1`, sole field `v` @0/16 `__m128`.
- After: `size=16 align=16 nfields=2` — **no layout change** —
  plus the new slot:
  `FIELD struct=265 name=anonymous_struct arr=1 offset=0 size=16
  type=struct{float x; float y; float z; float w}`.
- Manifest: exactly one added line, in Vec4's field list:
  `FieldLayout { name: "anonymous_struct", canon_type:
  "struct{float x; float y; float z; float w}", array_len: 1,
  offset: 0, size: 16 }`.

## Verification

- **Element diff vs b25ef3d confined to Vec4 + census totals.**
  extract_out.txt diff = 3 lines: the Vec4 STRUCT line
  (nfields 1→2; size/align unchanged), the one new FIELD line, and
  the TOTAL line. Manifest diff = the one FieldLayout line above.
  Nothing else in any file changed (`git diff --stat`: extractor
  +26/−5, extract_out 5 lines touched, manifest +1).
- **Census:** TOTAL now `structs=643 fields=6428
  fields_known_offset=6398 globals=204 enums=0 enumvals=0`
  (fields 6,427→6,428, known-offset 6,397→6,398). An independent
  census — the RA-DATALAYOUT-S6B-3 lane's fresh census copied to my
  scratch and adapted only to count a memberless anonymous block
  as one declaration (the slot now landed) — reports
  **FOUND=6428 LANDED=6428 DROPPED=0**, 0 per-struct field-list
  mismatches across all 643 landed structs, and Vec4 as the only
  memberless anonymous block inside a selected block in the slice
  (census_fix3_out.txt in scratch).
- **Reproducibility:** extractor re-run reproduces
  extract_out.txt byte-identically (md5
  `54c969a85b8a4b854aa59b3d9dab6af5` before and after re-run);
  generator re-run reproduces the manifest byte-identically (md5
  `05709b49368c9ac4f80d5bef1acb1208` before and after re-run).
- **Tests (VM, `flock -w 1800 ~/workspace/.cargo-build.lock`,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch):**
  `cargo test -p fo3_physics` → **exit 0; 46 passed, 0 failed**
  (43 lib + 1 + 2 across the crate's test binaries), including the
  manifest-vs-extractor full element diff test.
- **Warnings in touched files = 0** (fresh `cargo check
  -p fo3_physics`: no warning points at
  havok_filescope_g302_data.rs or lib.rs; the crate's 5 remaining
  warnings are pre-existing in untouched mopp/assembler.rs and
  mopp/splitter.rs).
- Decompiler identifiers: none introduced (the new field name and
  type string contain none; grep of the regenerated manifest for
  the decompiler prefixes outside the generated test's own
  cleaning-rule literals = 0 hits).

## Documentation

A FURTHER CORRECTION 2 note was appended to
~/workspace/openfallout3/S2-DATALAYOUT-S6B-DRAFT-STATUS.md (all
prior text preserved), recording the Vec4 slot, the unchanged
16/16 layout, and the corrected totals (6,428 fields / 6,398
known-offset; holds unchanged at 30 offset−1 fields / 8 size−1
structs).

Committed on `datalayout-s6b-draft`, local only (no push).
