# S2-FIX-LOADSAVE-DUP — status (COMPLETE)

Lane: remove the duplicated/mislabelled Load/SaveBinary spec entry on w13
+ clean the spec table's canon-address metadata (fo3_nif,
crates/fo3_nif/src/stream_load_save.rs). Local commit only, no push.
No ledger flips.

## COMMIT (recorded immediately after committing, Improvement #19)
**e8c437ef406c7db857d871eb68504c711322979a** on port/s2-w13.
Base: ecc88e82b7911aa9c08fef95c1bc798731f59a83 (S2-W-LOADSAVE-T1-3 slice 3,
waited for it to land; tree clean and no cargo/rustc running against
w13 at edit time — a PC cargo process from another lane was observed
and waited out before editing, Window-19 hardening).
Diff: 1 file changed, 9 insertions(+), 73 deletions(-).

## What was removed
1. Slice-2 duplicate spec entry: `NiBlendColorInterpolator` Load entry
   (the one keyed 008cf0d0, ops BaseCall + SubObject("color_value")) —
   RA-LOADSAVE-T1-2 proved it duplicates slice 1's quaternion load in
   content and does not implement the real Colour Load at 008d0080.
2. `load_blend_color_interpolator` function and its return struct
   `BlendColorFields` (only referenced by the function and its test;
   crate-wide git grep confirmed no other references).
3. Its test `blend_color_load_reads_four_floats_after_base`.
4. The `canon_va` field from `LoadSaveSpec` and all 31 table entries
   (field removed entirely, not corrected, per brief).
5. Test fallout fixed without behaviour change: the spec-table test
   `spec_table_covers_thirty_one_rows_with_unique_vas` (which read
   `canon_va`) rewritten as
   `spec_table_covers_thirty_rows_with_unique_entries` — row count
   31→30, uniqueness now checked on (class_name, is_load) pairs
   (verified unique across all remaining 30 entries before rewriting).

NOT touched: slice 1's `load_blend_quaternion_interpolator` /
`save_blend_quaternion_interpolator` entries and bodies; every other
entry's ops/body. NiBlendColorInterpolator::LoadBinary (008d0080) NOT
implemented (out of scope for this lane).

## Grep results (on the committed file)
- `load_blend_color_interpolator` / `BlendColorFields` /
  `NiBlendColorInterpolator`: 0 hits.
- `canon_va`: 0 hits (file-wide; crate-wide git grep at base showed
  all 38 canon_va/blend-color matches lived in this one file).
- Exactly ONE body implementing the 008cf0d0 sequence remains:
  slice 1's `load_blend_quaternion_interpolator` (definition + its
  load/save spec entries and tests intact).
- Naming grep over the changed file: FUN_ / DAT_ / Cls_ /
  GlobalObjectO2 — 0 hits; no canon addresses introduced (all VA
  literals in the table were removed with the field).

## VM check/test (DONE)
- Route: PC `git archive` of e8c437e → A:\tmp\s2fixdup-e8c437e.tar →
  scp (inline quoted options) → SHA-256 verified on VM BEFORE
  extracting: PC hash = VM hash =
  cdc62c6b64d3b41041f3b66c3ab9f4b35b1dcca22f4e2654dcfa259822a71099.
  flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR, toolchain 1.99.1.
- cargo check -p fo3_nif: clean, 0 warnings.
- cargo test -p fo3_nif: **31 passed / 0 failed**; doc-tests 0/0.
- Delta reconciliation: T1-3 baseline 32 passed → 31 passed = −1,
  exactly the one removed test
  (blend_color_load_reads_four_floats_after_base). The spec-table
  test was rewritten in place and passes under its new name
  (spec_table_covers_thirty_rows_with_unique_entries). No other
  test count change. Delta fully reconciled.
- Post-commit PC state: HEAD e8c437e, working tree clean.

## Follow-ups for the coordinator (not this lane)
- No ledger flips made here. The removal gets its own scoped RA +
  batch afterwards (coordinator dispatches), per brief.
- NiBlendColorInterpolator::LoadBinary (008d0080, G060) and SaveBinary
  (008cfc60, G041) remain unimplemented — untouched by this lane.
