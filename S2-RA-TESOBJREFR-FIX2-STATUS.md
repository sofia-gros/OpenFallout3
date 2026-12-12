# S2-RA-TESOBJREFR-FIX2 — independent re-audit of the FIX2 code shape

- Done 2026-12-05 JST. Re-audit ONLY (new protocol): no builds/tests run,
  no PC use. Worktree under audit: A:\Project\openfo3-s2-w23 @ commit
  b835b87 (branch port/s2-w23), crate fo3_physics,
  file crates/fo3_physics/src/refr_runtime.rs.
- Evidence used (all VM-side): ledger-G051 canon traces
  (audit/chunks/ledger-G051.tsv + step2-scratch-tesobjrefr/traces.txt),
  f3_decomp bodies read directly (read-only) in
  src/fallout_shared/tesobjectrefr_o2_variant.cpp, the pre-FIX2 port file
  copy in step2-scratch-tesobjrefr/refr_runtime.rs, and the FIX2 lane's
  staged edit scripts (step2-scratch-tesobjrefr-fix2/fix_refr_lifetimes.py
  + fix_refr_lifetimes2.py — count-asserted replacements, the complete
  old→new text of the b835b87 diff) plus S2-W2-TESOBJREFR-FIX2-STATUS.md.
  The committed file itself was not re-read on the PC (this lane is
  no-PC-use by protocol); the diff content is established by the two
  count-asserted scripts + the FIX2 status (1 file, 37 ins / 34 del).

## OVERALL VERDICT: PASS — 38-row scope

All 6 FIX2-changed elements PASS element-by-element against canon
(ledger traces and f3_decomp bodies agree in every case; no disagreement
needed binary arbitration). The remaining 32 rows' bodies are untouched
by FIX2 (diff-scope check below), so the prior S2-V-TESOBJREFR element
PASS for those bodies carries over to the current HEAD unchanged. This
record plus the already-on-record S2-BATCH-1 build/test PASS for this
exact HEAD (b835b87, fo3_physics check/test PASS) satisfy the flip
conditions; this lane flips nothing itself.

## Per-changed-element verdicts

1. **load_then_swap_record_word — PASS.** Canon row 0090acd0
   (FUN_00c9d4f0): base load FUN_00c85f20 → IF stream byte at 0x1e5 != 1 →
   vGet → IF present, byteswap the u16 at record+0x1a. Decomp body
   (tesobjectrefr_o2_variant.cpp, FUN_00c9d4f0_cls::FUN_00c9d4f0) identical.
   FIX2 change = signature only: added `<'a>` so the FnOnce getter returns
   `Option<&'a mut [u8]>`. Body untouched; the getter is consumed exactly
   once, inside the same endian guard as canon's vGet. No element
   (order, guard, offset 0x1a, swap) changed.
2. **swap_save_swap_record_word — PASS.** Canon row 0090ad10
   (FUN_00c9d530): IF arg byte at 0x1e4 != 1 → GetRef → IF non-null,
   byteswap u16 at +0x1a → CALL save body FUN_00c86060 → repeat the same
   guarded swap. Decomp body identical. FIX2 form switch: the twice-called
   Fn getter became `mut with_record: impl FnMut(&mut dyn FnMut(&mut [u8]))`
   (script 2's Fn→FnMut refinement included). The accessor is invoked at
   exactly the two pre-FIX2 getter call points, both under the same
   `endian_byte != 1` guard, with save_body() between — canon call order
   and guard placement preserved. The local swap closure holds the
   unchanged swap logic verbatim (u16 from bytes [0x1a, 0x1b],
   swap_bytes_u16, copy_from_slice into 0x1a..0x1c). Presence semantics
   preserved under the accessor contract stated in the new doc comment
   (accessor passes the record to the swap closure only when a record is
   present), which is exactly canon's GetRef-returns-null → no-swap and
   the pre-form `if let Some(record)`. In-place write-back into the
   caller's record is preserved (no owned-copy substitution).
3. **save_then_swap_record_dword — PASS.** Canon row 0090c4f0
   (FUN_00c9fbc0): base call FUN_008f7490 → IF byte at 0x1e5 != 1 →
   GetRec → IF present, byteswap the u32 at record+4. Decomp body
   identical (dword taken as `&r->unk4`). FIX2 change = signature only
   (`<'a>` on the FnOnce getter, consumed exactly once, after the base
   call, inside the guard). Body untouched.
4. **load_then_swap_eight_record_words — PASS.** Canon row 0090e130
   (FUN_00c9f700): base load FUN_008f9cf0 → GetRec UNCONDITIONALLY →
   IF record == 0 return → IF byte at 0x1e5 != 1, byteswap eight u32s in
   the order 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c. Decomp body
   identical. FIX2 change = signature only (`<'a>`); the port body keeps
   the unconditional single getter call, the early return on None
   (canon's `if (r == 0) return`), the guard, and the eight-offset order.
5. **save_wrapped_then_swap_four_words — PASS.** Canon row 009142c0
   (FUN_00c9ff00): CALL wrapped body FUN_00c9fbc0 → IF byte at 0x1e5 != 1
   → vGet → IF present, byteswap words [4], [5], [6], [7]. Decomp body
   identical. FIX2 change = signature only (`<'a>` on the FnOnce
   `&mut [u32]` getter, consumed exactly once). Body untouched.
6. **swap_save_swap_four_words — PASS.** Canon row 00914320
   (FUN_00c9ff50): IF byte at 0x1e4 != 1 → vGet → IF present, byteswap
   words [4..7] → CALL wrapped save FUN_00c9fc00 → repeat the same
   guarded swap. Decomp body identical. FIX2 form switch mirrors element
   2: `mut with_record: impl FnMut(&mut dyn FnMut(&mut [u32]))`, invoked
   at exactly the two pre-FIX2 call points under the same guard with
   save_wrapped() between; the swap closure holds the unchanged four
   assignments record[4], [5], [6], [7] = swap_bytes_u32(each), in order;
   presence semantics and in-place write-back preserved as in element 2.

## Diff-scope check (unchanged scope)

FIX2 (b835b87) = 1 file changed, 37 insertions / 34 deletions: the six
signatures above, the two switched bodies (elements 2 and 6), the
Fn→FnMut refinement of those two accessors, and their doc comments. The
staged scripts assert exactly 1 occurrence per replacement (6 + 2 edits,
nothing else), and the FIX2 status confirms the post-edit `git diff` was
reviewed in full with no other change and no remaining
`Option<&mut …>` closure-return in the file. No logic, constants, call
order, or other signatures were touched; no callers of the six functions
exist in the tree (FIX2 lane's `git grep`, on record). Therefore the
prior independent element PASS (S2-V-TESOBJREFR, all 38 rows: variant 33
+ nood_variant 3 + tesobjectrefr.cpp 1 + tesobjectcell variant 1,
including FIX1's 00c6e390 MotionObject body) stands for every body FIX2
did not touch, and the six touched bodies are re-proven above.

## Naming grep over the FIX2 diff

Grep of the complete FIX2 diff text (both staged scripts contain the
full old and new replacement strings) for `FUN_` / `DAT_` / `Cls_` /
`GlobalObjectO2` (also `param_` / `unk<digits>`): **zero hits**. New
identifiers introduced by FIX2 are descriptive only (`with_record`,
`swap_word`, `swap_words`, lifetime `'a`).

## Carried-over notes (unchanged by FIX2, not a fail basis)

The three modelled items recorded by S2-V-TESOBJREFR (debug-line label
not passed in collect_world_object_debug_strings; shared_registry_entry
returns 0 rather than the canon static's address; construct_singleton_helper
returns a zeroed 10-word block) were explicitly left untouched by FIX2
and remain exactly as previously recorded — substrate/modelling notes,
not element mismatches in the six changed functions.

## Flip readiness

- Independent element re-audit of the FIX2 (current) shape: **PASS**
  (this record).
- Build/test for this exact HEAD b835b87: already on record as PASS in
  S2-BATCH-1-STATUS.md (fo3_physics check exit 0, test 4 passed / 0
  failed). No fresh batch run is required by this lane; the coordinator
  flips the 38 rows on these two records.
