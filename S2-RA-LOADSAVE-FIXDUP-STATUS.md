# S2-RA-LOADSAVE-FIXDUP — status (COMPLETE — PASS)

Lane: scoped independent re-audit (VM) of the Load/SaveBinary
duplicate-removal fix @ e8c437e (parent ecc88e8) on port/s2-w13,
crates/fo3_nif/src/stream_load_save.rs. No ledger flips, no PC
builds/tests (per brief; FIX lane's own VM check/test stands unrepeated).

## VERDICT: PASS

The removal is exactly as described, with no other change.

## Independent acquisition + hashes
- PC (A:\Project\openfo3-s2-w13, HEAD verified e8c437e, parent ecc88e8):
  `git archive` of both commits → A:\tmp\ra-fixdup-*.tar.
- scp to VM with inline quoted options (no variable expansion).
- SHA-256 verified on VM BEFORE extracting — PC hash = VM hash for both:
  - e8c437e.tar: cdc62c6b64d3b41041f3b66c3ab9f4b35b1dcca22f4e2654dcfa259822a71099
    (also matches the FIX lane's independently recorded hash)
  - ecc88e8.tar: 8e5b3f2a7fea4a038bedd0837df2135c0dd722dc8c3e89aaf058076b006906fa
- Whole-tree `diff -rq old new`: ONLY
  crates/fo3_nif/src/stream_load_save.rs differs. No other file touched.

## 1. Diff fidelity (file: 1387 → 1323 lines; unified diff = 5 hunks only)
The complete diff consists of exactly:
1. `canon_va: u32` field removed from `LoadSaveSpec` struct, and the
   `canon_va: 0x…` line removed from every entry (old file: 33 canon_va
   lines = 1 field decl + 31 entries + 1 test use; new file: 0).
2. The duplicate spec entry removed: `NiBlendColorInterpolator`,
   is_load=true, canon_va 0x008c_f0d0, ops [BaseCall, SubObject("color_value")].
   Independent parse: old table 31 entries → new table 30 entries;
   set difference = exactly that one (class_name, is_load) pair.
3. `BlendColorFields` struct + `load_blend_color_interpolator` function
   removed (old body: base_load + read_float_array into color_value —
   structurally identical to the quaternion load, confirming the
   duplication RA-LOADSAVE-T1-2 reported).
4. Spec-table test rewritten (see §3).
5. Test `blend_color_load_reads_four_floats_after_base` removed.
NO other hunk exists.

Byte-compare of everything remaining: after applying only the
described removals + the spec-test rewrite to the parent text, the
result is byte-identical to the committed e8c437e file (normalized
comparison: prefix-identical, sole residual = trailing-newline
artefact of the comparison method itself). Individually verified
byte-identical: `load_blend_quaternion_interpolator` and
`save_blend_quaternion_interpolator` bodies. Function inventory diff:
old 25 fn names → new 24; differences = only the removed
blend_color test and the renamed spec-table test. Every remaining
function/body is unaltered.

## 2. Grep on the committed file (independent)
- `canon_va`: 0. `load_blend_color_interpolator`: 0.
  `BlendColorFields`: 0. `NiBlendColorInterpolator`: 0.
- 008cf0d0 in any spelling (008cf0d0 / 8c_f0d0): 0 — no canon address
  remains anywhere in the file.
- Exactly ONE body implementing the 008cf0d0 sequence remains:
  slice 1's `load_blend_quaternion_interpolator` (base_load, then
  read_float_array → quaternion_value [f32;4]), with its Load AND
  Save spec entries (NiBlendQuaternionInterpolator, is_load true/false,
  ops [BaseCall, SubObject("quaternion_value")]) and its Save
  counterpart `save_blend_quaternion_interpolator` all intact and
  byte-identical to the parent.
- Naming grep: FUN_ / DAT_ / Cls_ / GlobalObject — 0 hits. No canon
  addresses introduced; the only long hex literals in the file are the
  pre-existing 0xDEAD_BEEF test sentinels, present identically in the
  parent.

## 3. Spec-table test
New test `spec_table_covers_thirty_rows_with_unique_entries` asserts
exactly what it claims, read directly: LOAD_SAVE_SPECS.len() == 30;
collects (class_name, is_load) keys, sorts, dedups, asserts 30 unique;
retains the parent test's other assertions unchanged (all ops
non-empty; BaseCall-first except NiColor/NiPoint2/NiTransform).
Independent parse of the table confirms the claim is true: 30 rows,
30 unique (class_name, is_load) pairs, no duplicates.
The only removed test was the duplicate's own
(`blend_color_load_reads_four_floats_after_base`, which exercised only
`load_blend_color_interpolator`); no other test was removed or altered
beyond the spec-table rewrite.

## 4. Standing note (explicit, per brief)
The flipped G060 008cf0d0 row's standing depends on slice 1's entry
remaining intact — it does: the quaternion Load entry, body, Save
counterpart and tests are byte-identical to the parent ecc88e8.
The real NiBlendColorInterpolator::LoadBinary (008d0080) remains
unimplemented, untouched by this fix and out of this lane's scope.

## Verdict
**PASS** — the e8c437e removal is faithful and complete: exactly the
duplicate entry/function/struct/test plus the canon_va field, nothing
else changed in the file or the tree.
