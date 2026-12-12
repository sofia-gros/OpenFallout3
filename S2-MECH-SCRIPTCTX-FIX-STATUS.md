# S2-MECH-SCRIPTCTX-FIX STATUS — FINISHER-READY (DONE)
Lane: S2-MECH-SCRIPTCTX-FIX (fix round for S2-MECH-SCRIPTCTX-DRAFT per RA FAIL verdict).
Done: 2026-12-06. VM-only, PC untouched, no pushes.
Clone: step2-scratch-mech-scriptctx-draft/work, branch `scriptctx-draft`.
Start state verified: HEAD = 428fa55, clean tree. Fix commit: **408c694** (on top of 428fa55),
tree clean after commit.

## Binary verification (own capstone disassembly, exe MD5 cca1519163124089e768cfe336c416a5)
- FIX-1 004a5a30: `mov dl,[edi+0x54]; cmp dl,[esi+0x68]` / `mov eax,[edi+0x50]; cmp eax,[esi+0x64]`
  (edi=this, esi=cast other) — ASYMMETRIC confirmed. Base call arg = cast+0x14 only.
- FIX-2 005438a0: fld [this+4]; fld [other+4]; fucompp; fnstsw; test ah,0x44; jp -> true.
  Truth table: other>this true, other<this true, equal false, NaN true = symmetric !=, NaN->true.
- FIX-3 00515d40: byte +0x20 symmetric; fld [this+0x24]; fld [other+0x24]; same fucompp/test/jp
  -> true. Symmetric !=, NaN->true.
All three match the RA spec and the ledger; the draft code was wrong in all three places.

## Fixes applied (diff scope: 4 files, +52/-18, nothing else touched)
- crates/fo3_script/src/form_compare.rs — FIX-1: `by(t,0x54)!=by(o,0x68)`,
  `dw(t,0x50)!=dw(o,0x64)`; doc comment corrected (asymmetric pair; +0x14 shift applies
  only to the base-compare argument).
- crates/fo3_script/src/form_compare_more.rs — FIX-3: `fv(o,0x24) != fv(t,0x24)`;
  FIX-2: `fv(o,0x04) != fv(t,0x04)`; both doc comments corrected (symmetric !=, NaN differs).
- crates/fo3_script/src/form_compare_tests.rs — test renamed
  movable_static_shifted_offsets -> movable_static_asymmetric_offsets; now varies the
  THIS side (a.put_byte(0x54,1) differs; a.put_dword(0x50,1) differs) and asserts the
  cross-side offsets do NOT differ (o-side 0x54/0x50 changes; t-side 0x68/0x64 changes).
- crates/fo3_script/src/form_compare_more_tests.rs — global_float_one_sided ->
  global_float_symmetric (other<this -> true; NaN on either side -> true; byte +0x20 case
  kept); entry_point_rows now asserts other<this -> true, equal -> false, NaN on either
  side -> true.
- The other 45 RA-PASS rows: code and tests unchanged in substance.

## False claims withdrawn
- S2-MECH-SCRIPTCTX-DRAFT-STATUS.md "Trace corrections from binary" rewritten as
  "Trace notes" with an explicit CORRECTION note: items (a) 004a5a30 and (b) float tails
  were NOT ledger corrections — the ledger was correct, the draft was wrong; item (c)
  005a2ed0 sete inversion relabelled (ledger already recorded it, not a correction).
  Per-row lines for 004a5a30 / 00515d40 / 005438a0 corrected to match. No ledger edited.

## Tests actually run (flock -w 1800, CARGO_BUILD_JOBS=2, private target dir
step2-scratch-mech-scriptctx-draft/target-fix, toolchain 1.99.1)
- Scoped `cargo test -p fo3_script form_compare`: 28 passed / 0 failed (42 filtered).
- Full affected crate `cargo test -p fo3_script`: 70 passed / 0 failed.
- Warnings in touched files: 0 (only the 2 pre-existing fo3_esm warnings elsewhere).

## Mutation evidence (each mutation applied, scoped test run, then restored)
- M1: 004a5a30 made symmetric again (t68/o68, t64/o64) -> movable_static_asymmetric_offsets
  FAILED at form_compare_tests.rs:66 (this-side byte assertion). Bites.
- M2a: 005438a0 -> one-sided `fv(o) > fv(t)` -> entry_point_rows FAILED at
  form_compare_more_tests.rs:161 (other<this assertion). Bites.
- M2b: 005438a0 -> NaN->false `(fv(o)-fv(t)).abs() > 0.0` -> entry_point_rows FAILED at
  form_compare_more_tests.rs:167 (NaN assertion). Bites.
- M3a: 00515d40 -> one-sided `>` -> global_float_symmetric FAILED at
  form_compare_more_tests.rs:120 (other<this assertion). Bites.
- M3b: 00515d40 -> NaN->false abs-diff form -> global_float_symmetric FAILED at
  form_compare_more_tests.rs:123 (NaN assertion). Bites.
After restoring, full crate re-run green (70/70) before committing.
