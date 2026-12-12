# S2-RA-APPEND — STATUS (independent re-audit, read-only)

Started 2026-12-06 11:54 JST. VM only. Auditing landing files in
step2-scratch-mech-append-impl-fin/ (hashes re-verified: viewer_string_appends.rs
1b2bcf42…, lib.rs 0ebfc785… — match IMPL-FIN STATUS).

## Plan
1. Own disassembly of all 59 APPEND bodies + 4 helpers (0x847b50, 0x555790,
   0x5b3880, 0x7bb010) + 58 CRT thunks — independent of impl lane extraction.
2. Element-level compare of draft code vs binary traces.
3. Arbitrate the SetSize shrink-count test correction from the binary.
4. Test quality: literals independence, all-fields, 2 mutations.
5. VM test reproduction in own clone (flock, JOBS=2, private target).
6. Diff hygiene: landing files touch only module + registration; no
   decompiler identifiers.

## Progress
- 11:5x Rules/SPEC/STATUS records read. Landing hashes match.
- Own disassembly (ra_verify.py): 59/59 bodies = 27 insns, ONE normalized
  skeleton, call order [lead, 0x847b50, 0x555790, 0x5b3880], ret 4, offsets
  +8/+0xa/+0xe. 354/354 fields (lead/global/strva/string/hex/thunk) agree
  with prep traces.tsv. 58 globals, each exactly 1 CRT thunk.
- Helpers verified from binary: SetSize (all branches incl. u16 truncation,
  zero path) and SetAt (all 6 branches) match draft models exactly. Ctor
  0x7bb010: this[0]=arg1, this[1]=arg2, ret 8 ✓.
- Descriptor mapping (ra_mapping.py): 59/59 row fns use the correct RTTI
  descriptor (name AND parent) vs my thunk extraction. NiObject descriptor
  0x108ed88 thunk uses push-0 parent form; string "NiObject" at 0xe20918.
- **MAJOR FINDING — copy helper 0x847b50**: it calls 0x7ff7e0 with format
  string at 0xe235b0 = "--- %s ---" (bytes verified), which forwards
  (dest, size=len+9, fmt, va_list) to CRT output engine 0xc00f2b via
  0xc00fb1 (_vsnprintf_l/_snprintf_s family), then forces NUL at
  dest[size-1]. So the copied text is "--- <Name> ---" (len+8 chars),
  exactly filling the len+9 allocation. SPEC §3's "text is exactly the
  input; 9-byte reserve is header space" is WRONG, and the draft's
  copy_viewer_string (text = source verbatim) reproduces that error.
  Foundation row 0x847b50 FAIL; all 59 rows' stored-element content
  element FAIL (other elements pass). Tests pin the wrong text, so the
  suite passing does not arbitrate this.
- Test-correction arbitration: corrected SetSize shrink test expectation
  (shrink to 1, count 2→1) matches binary semantics; impl was already
  conformant; landing file differs from original draft ONLY in that test
  (diff-verified, modulo CRLF). PASS.

## Test reproduction (own VM clone from vm-drafts/BASE, flock/JOBS=2/private target)
- Baseline (module stashed): **1013 passed / 0 failed**; warnings lib 1 /
  lib-test 13 (fo3_esm lib 2).
- With landing files: **1215 passed / 0 failed** (= 1013 + 202), warning
  profile IDENTICAL, zero warnings referencing viewer_string_appends.
- Mutations (scoped module run, 202 tests):
  1. copy allocation +9 → +8: **62 failed / 140 passed** — sensitive ✓.
  2. lead/append order swap in append_ni_property_viewer_string:
     **1 failed / 201 passed** (exactly its content test) — sensitive ✓.
  (First mut2 attempt was voided by a transient disk-quota error writing
  the log; rerun cleanly and counted. Clone file restored, hash back to
  landing 1b2bcf42….)
- Test quality: row content tests use independent hex byte literals of the
  expected text + all-fields asserts (texts vec, size, count,
  allocation_size, buffer zero-fill, buffer-pointer identity for no-grow).
  BUT the pinned text is the bare class name — wrong vs binary (see
  finding): the tests faithfully pin the flawed SPEC extraction, so a
  green suite does not arbitrate the content element.

## Diff hygiene
- Landing = exactly 2 files: new module + 1 line in lib.rs
  (`pub mod viewer_string_appends;`). Clone git status confirms nothing
  else. No FUN_/DAT_/Cls_/param_ identifiers; one raw VA (0x00ad27f0) in a
  test comment — a ledger-trace citation, noted as a minor observation,
  not a decompiler-identifier violation.

## VERDICT
- Foundation 0x7bb010 (ctor, G068): PASS (model + the 1 new descriptor
  NiRenderTargetGroup name/parent both match binary thunk data).
- Foundation 0x847b50 (copy, G070): **FAIL** — draft text = bare input;
  binary text = "--- <input> ---" (formatted via 0x7ff7e0 with fmt
  "--- %s ---" @0xe235b0 into the len+9 block; 0x7ff7e0 has 168 callers
  with varied printf formats — unambiguous). Allocation size len+9 is
  numerically right (formatted length len+8 + NUL) but the stored text
  element differs.
- 59 APPEND rows: every element PASS except the stored-element content
  text, which inherits the copy defect in all 59 → **all 59 FAIL on the
  content element** under the 100% element-level rule.
- SetSize/SetAt substrate models: PASS element-for-element (not ledger
  rows; G353 modernization-layer).
- Corrected-test arbitration: PASS.
- **Flip-eligible: 1 of 61 rows** (only the ctor foundation row). Fix is
  small and central: make copy_viewer_string produce
  "--- {source} ---" text (allocation stays len+9) and update the copy
  tests + all 59×content/chain test expectations accordingly; everything
  else in the draft is verified ready.
