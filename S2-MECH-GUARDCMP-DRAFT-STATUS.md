# S2-MECH-GUARDCMP-DRAFT — STATUS (COMPLETE)

Lane: S2-MECH-GUARDCMP-DRAFT (VM only; PC untouched per gaming ban).
Workdir: ~/workspace/openfallout3/step2-scratch-mech-guardcmp-draft/work
Branch: guardcmp-draft (cloned --local from vm-drafts/BASE, git identity set).
Spec: step2-scratch-mech-guardcmp-prep/SPEC.md + traces.tsv/traces.txt (binary-read).
Per-row tails re-extracted to step2-scratch-mech-guardcmp-draft/tails.json (77/77);
every row's tail was read from the binary disassembly at its VA (trap T1 respected:
no decomp-VA names used; no FUN_/DAT_/Cls_ identifiers in code or comments).

## Result: 77/77 rows implemented, 0 holds

| Slice | Rows | Tests (new) | Commit |
|---|---|---|---|
| GC-1 VFWD54 forwards | 25 | 75 | 0264418 |
| GC-2 small compares (+0xacdb70 in fo3_nif) | 19 | 63 core + 3 nif | fa1ad9f |
| GC-3 DCALL | 8 | 24 | 249b9a2 |
| GC-4 forwards/presence | 6 | 18 | b9a2611 |
| GC-5 COMP-EQ (+0xac6610, 0xac7f50 in fo3_nif) | 13 | 49 core + 8 nif | 32f7ba3 |
| GC-6 BIG (+0x8c8150 in fo3_nif) | 6 | 31 core + 5 nif | 56c9214 |

New tests total: 276. Full scoped suites (VM, flock + CARGO_BUILD_JOBS=2,
private target dir): fo3_gamebryo_core 1276 passed / 0 failed;
fo3_nif 284 passed / 0 failed (no regressions).

## Model
- fo3_gamebryo_core::guard_cmp_common: FieldImage (raw field bytes with
  dword/word/byte/float/pointer offset accessors), MemberObject trait
  (vtable +0x54 forward / +0x5c member IsEqual / +0x20 stream forward),
  guard seam = &mut dyn FnMut(&FieldImage,&FieldImage)->bool, plus
  float_equal_original (x87 semantics: unordered/NaN = not equal),
  presence_pair and member_equal_step helpers.
- 73 rows in fo3_gamebryo_core modules guard_cmp_gc1/gc1b/gc2..gc6;
  tests in matching *_tests modules; every new file ≤ 400 lines.
- GUARDCMP52 vs GUARDCMP25 distinction preserved in docs and structure:
  52 rows return the guard's false directly; 25 rows' tail failures go
  through the shared zeroing false exit (observable false, explicit
  per-step false returns in code).
- Key per-row facts pinned by tests with independent literals: guard
  true/false per row, VFWD54 discarded result + null-guard variants
  (binary-verified unguarded singles: 0xa9f140, 0x8d1680, 0x862cd0,
  0x860980, 0xad0dd0, 0xaaa230), ICMP widths (word rows 0x8557e0 and
  0xacdb70, byte row 0x8d0210, mask-7 rows 0x8c54e0/0x8483f0),
  VCMP5C unconditional member deref, FLAGBYTE truth table, FCMP NaN,
  DCALL polarity per row (setne: 0x8b2ef0, 0xaca240; sete: other 6) and
  arg-order variants, LOOPFWD stride 24, PTRPAIR presence-only,
  0x8b1000 member pointer-identity step, 0x8466c0 third-array extra
  element + byte-count memcmp.

## Deviations / notes (binary governs over SPEC summary)
- COMPFWD 0x82f250: SPEC §3.8 summary says "return true", but the binary
  returns the member forward's own result when a member exists
  (no `mov al,1` on that path); implemented binary-faithful, test pins it.
- The 4 divergent fo3_nif rows are implemented in place as traced
  is_equal / is_equal_traced methods (the established fo3_nif pattern,
  cf. NiPSysCollider::is_equal). Their PartialEq derives were NOT removed:
  the NiBlock enum in blocks/mod.rs derives PartialEq and requires every
  variant struct to implement PartialEq, so removing a derive breaks the
  enum. The traced methods are the rows' implementations.
- 0x8c8150 (NiTransformData): the binary's per-group key stride bytes
  (0x1c/0x1d/0x1e) have no counterpart in the parsed model — key stride
  is fixed by key type there — so stride equality is subsumed by the
  type-equality steps; recorded here as the one model-layer caveat.
- Minor test-only warnings remain (unused glob imports in two GC-1 test
  files, fn-pointer-const comparison warnings in GC-3 tests); no
  production-code warnings from this lane.
