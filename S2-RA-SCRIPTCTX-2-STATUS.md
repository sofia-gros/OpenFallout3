# S2-RA-SCRIPTCTX-2 STATUS — FINISHER-READY (DONE)
Lane: S2-RA-SCRIPTCTX-2, independent delta re-audit of S2-MECH-SCRIPTCTX-FIX (commit 408c694, branch scriptctx-draft).
Done: 2026-12-06. VM-only, PC untouched. Scratch: step2-scratch-ra-scriptctx-2/ (own capstone disasm dis3.py, throwaway local clone work/, private target dir).

## Overall verdict: PASS — SCRIPTCTX reaches audit 48/48
All five audit requirements verified independently; no remaining element.

## 1. Diff scope (428fa55 → 408c694)
Exactly 4 files, +52/-18: form_compare.rs, form_compare_more.rs, form_compare_tests.rs, form_compare_more_tests.rs.
Changes confined to rows 004a5a30 (code+doc), 005438a0/00515d40 (code+doc) and their tests
(movable_static_asymmetric_offsets, global_float_symmetric, entry_point_rows). The other 45 RA-PASS rows unchanged in substance.

## 2. Binary re-verification (own disassembly, exe MD5 cca1519163124089e768cfe336c416a5)
- 004a5a30: `mov dl,[edi+0x54]; cmp dl,[esi+0x68]` / `mov eax,[edi+0x50]; cmp eax,[esi+0x64]` (edi=this, esi=cast other) — ASYMMETRIC confirmed; base call arg = `lea ecx,[esi+0x14]` only. Fixed code `by(t,0x54)!=by(o,0x68)`, `dw(t,0x50)!=dw(o,0x64)` MATCHES.
- 005438a0: fld [this+4]; fld [other+4]; fucompp (dae9); fnstsw; test ah,0x44; jp -> true. Truth table: other>this true, other<this true, equal false, NaN true = symmetric !=. Fixed code `fv(o,0x04) != fv(t,0x04)` MATCHES (Rust f32 != gives NaN->true).
- 00515d40: byte +0x20 symmetric; fld [edi+0x24]; fld [esi+0x24]; same fucompp/test/jp. Fixed code `fv(o,0x24) != fv(t,0x24)` MATCHES.

## 3. Tests reproduced + mutations (throwaway clone, flock, CARGO_BUILD_JOBS=2, private target, toolchain 1.99.1)
- Scoped `cargo test -p fo3_script form_compare`: 28 passed / 0 failed (42 filtered) — claim reproduced.
- Full `cargo test -p fo3_script`: 70 passed / 0 failed — claim reproduced.
- Mutations (each applied, scoped run, restored; restored tree clean and re-run 28/0 green):
  - M-sym: 004a5a30 symmetrised (t68/o68, t64/o64) -> movable_static_asymmetric_offsets FAILED. Bites.
  - M-1sided: 005438a0 -> `fv(o) > fv(t)` -> entry_point_rows FAILED. Bites.
  - M-1NaN: 005438a0 -> abs-diff > 0.0 (NaN->false) -> entry_point_rows FAILED. Bites.
  - M-3sided: 00515d40 -> `>` -> global_float_symmetric FAILED. Bites.
  - M-3NaN: 00515d40 -> abs-diff form -> global_float_symmetric FAILED. Bites.
  All discrimination is in the binary's direction (opposite of the original draft's wrong-direction tests).

## 4. False ledger claims withdrawn; ledgers untouched
- S2-MECH-SCRIPTCTX-DRAFT-STATUS.md "Trace notes" carries an explicit CORRECTION: items (a) 004a5a30 and (b) float tails withdrawn (ledger was correct, draft was wrong); item (c) 005a2ed0 sete relabelled as already in ledger-S012, not a correction. Per-row lines corrected.
- No ledger edited: audit/chunks/ledger-S004/S007/S009/S012.tsv mtimes all 2026-12-05 23:36 UTC, predating the fix round; verdict census untouched.

## 5. Warnings
0 in touched files (only the 2 pre-existing fo3_esm warnings elsewhere in the workspace).
