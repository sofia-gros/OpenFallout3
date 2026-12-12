# S2-DATALAYOUT-S5-FIX5 — STATUS (in progress)

Lane: S2-DATALAYOUT-S5-FIX5 (VM only, NO PC work). Fix the 49 pre-existing
extractor drops in 42 blocks found by FIX4 (branch datalayout-s5-draft,
head e2c7fc3). MODE: DRAFT-MAXIMIZATION — no self-certified PASS; re-audit
is a later phase.
Scratch: ~/workspace/openfallout3/step2-scratch-datalayout-s5-fix5/
Before-images: extract_out_before.txt md5 41b3b8e8193b07c01a8cd53c3cccec88,
havok_file_data_before.rs md5 7e6f595839e28579c98cca3746b5ca23.

## Census coverage definition (stated BEFORE counting)
Same as FIX4 (see extractor docstring): a "declaration" is one data-member
declarator in a named canon block body, counting EVERY declarator form:
plain/comma-separated, multidimensional arrays, hex-length and
expression-length arrays, function-pointer members, scoped-type members,
declarators after a nested type definition, elaborated specifiers, and
members of declarator-less anonymous unions/structs recursively.
Excluded: methods, typedefs, statics, friends, access labels (the label
itself; the declaration after it counts), named declarator-less type
definitions, enum definitions. Target: declared == landed, dropped 0,
slice-wide over all 298 selected blocks.

## Progress
- [x] FIX4 + RA-S5-2 STATUS read; diag_out.txt itemization confirmed
      (49 drops = access-label riding ~40, hex/expr array lengths,
      1 scoped type; several statements carry two classes at once).
- [x] Extractor fixes (3 classes, in parse_fields/type_size_align):
      (1) leading access labels stripped repeatedly before skip tests;
      (2) array lengths via restricted integer-expression evaluator
      (decimal/hex, + - * / %, parens, unary; C truncating division),
      multidimensional groups multiply, unevaluable -> arr=None record;
      (3) `::` blanket skip removed; scoped types resolve by pointer
      rules / last component / unknown-size record. Census classifier
      aligned (see EXTRA FINDING) and census is hard-fail again.
- [x] Regenerate + byte-identical re-runs: extract_out.txt md5
      5680796999277c0ee9309ce9fb73f3b0 (before the extra finding below;
      final md5 in the census section), gen byte-identical (see below).
- [x] Before/after element diff: changed struct records = 50 of 298
      (list in scratch elem_diff_out.txt) = 42 directly affected +
      8 explained consequences (55/92/152 base propagation from
      hkpConstraintData or its row-mates, 209 base propagation from
      idx 208, 232/233/234 expression lengths previously landed as
      unknown arr=0, 294 by-value hkVector4D1E4 size 0->16). Only other
      differing line: TOTAL (fields 2218->2268 after extra finding,
      known-offset 2158->2212). FIX4 structs idx 143/224 byte-stable;
      all previously-correct records byte-stable.
- [x] Canon verification per affected block: scratch verify1/2/3.txt
      (canon body + landed fields for all 50 changed blocks, read by
      me). Every restored field's offset matches the offset encoded in
      its canon field name where one exists (unk0C@12, unkA3@163,
      m_fD8@216, f44@68, pad1D@29, unk58@88, ...). Named checks:
      hkpConstraintData size 12, m_ulUserData @8/4; hkTransformCBE7
      size 64, m_data[16] @0/64; WheelConstraintLayout unknown0c @12;
      S00d4f170_StandIn unk0C @12. hkpConstraintChainInstanceAction's
      scoped field lands as a record (offset -1: its base hkpAction
      layout is undetermined in this slice, struct size -1 before and
      after -- pre-existing held state, not an approximation).
- [x] Literal tests: 7 new hand-written tests in gen_port.py
      (hkp_constraint_data_literals, hk_transform_literals,
      breakable_constraint_data_literals, entity_c9c0_literals,
      type7_object858_literals, constraint_data_propagation_literals,
      velocity_motor_pad_literals), all from canon literals I read
      (field-name offset encodings / hex expressions), not from
      extractor output. One pre-existing test corrected:
      velocity_motor_chain_literals pinned size 28, which was itself
      the corrupted landed value (base m_fMinForce dropped); canon
      pad1D[3] @0x1d proves 29+3=32, now asserted.
- [x] Mutation checks (both directions bite):
      (a) literal mutation -- hkpConstraintData expected size 12->13
      in the generated test: ONLY hkp_constraint_data_literals FAILED.
      (b) manifest mutation -- m_data offset 0->1 in the generated
      manifest's FILE_2_STRUCTS entry: BOTH
      manifest_matches_extractor_output and hk_transform_literals
      FAILED. (An extract_out-side mutation + regeneration was also
      run: the manifest test passes by construction there, and
      hk_transform_literals alone FAILED -- proving the literal test
      is independent of the extractor.) Restored by regeneration;
      final extract_out.txt md5 e1d32890af7db5f427d67e3dd5e52612,
      havok_file_data.rs md5 cf26e0dafc2e61fa540ff20a2f545f36, both
      stable across re-runs.
- [x] Scoped cargo test -p fo3_physics under flock (CARGO_BUILD_JOBS=2,
      private target dir, toolchain 1.99.1): **56 passed, 0 failed**
      (53 lib + 1 + 2) on the final restored content. Pre-fix total
      was 49 (46 lib + 1 + 2); the +7 lib tests are the new literals.
      Warnings seen are pre-existing in untouched crates (fo3_esm,
      fo3_gamebryo_core). Private target dir deleted afterwards.
- [x] Census (final): declared 2,268 == landed 2,268, dropped 0,
      mismatched blocks 0, over all 298 selected blocks / 45 files
      (coverage definition at the top of this file; the +1 vs FIX4's
      2,267 is the EXTRA FINDING's unk58). TOTAL fields 2,268,
      fields_known_offset 2,212. Extractor now hard-fails on any
      census mismatch.
- [x] **Committed: 1b3dd55 on branch datalayout-s5-draft** (on top of
      e2c7fc3, local only, no push). 4 files: extract_filedata.py,
      extract_out.txt, gen_port.py, havok_file_data.rs. Tree clean.

## Per-block outcomes (50 changed records)
Directly restored (42 blocks, 49 declarators + the 50th in idx 240):
idx 7, 16, 18, 19, 22, 24, 26, 31, 32, 54, 67, 71, 91, 97, 103, 107,
113, 122, 123, 126, 130, 131, 157, 184, 185, 202, 203, 204, 205, 208,
237, 238, 240, 245, 270, 272, 278, 282, 284, 285, 292, 296 -- every
one verified against its canon body in scratch verify1/2/3.txt.
Consequences (8): idx 55 (same-row derivation from hkpConstraintData),
92 WheelConstraintLayout (G269:5 propagation: unknown0c @12, size
272->352 via the also-restored hkpWheelAtomsQ content), 152
S00d4f170_StandIn (G275:7 propagation: unk0C @12; struct size stays
-1, held as before), 209 (derives from restored idx 208; size
28->32), 232/233/234 (expression lengths 0xe0-0x11=207, 0xac-0x11=155,
0xb0-0x11=159 previously landed unknown; sizes now 236/176/180),
294 (by-value hkVector4D1E4 fields size 0->16, struct 176->224).
Held rows G269:5 / G275:7 now land their first fields at offset 12,
as required. No other record moved; idx 143 (ConstraintInfo) and
idx 224 (NativeGotoSchema) byte-stable.

## Bottom line
All three FIX4 drop classes fixed in the tool (never hand-edited
data), plus one same-class 50th drop found and fixed during canon
verification. Slice-wide census reconciles at declared == landed ==
2,268, dropped 0. This is a DRAFT-phase landing with full evidence;
no PASS is self-certified -- the re-audit of the 23 held rows is a
later phase, per the draft-maximization mode.

## EXTRA FINDING (found during canon verification, fixed in-class)
hkpEntityC9C0 (idx 240) has a 50th dropped declaration that FIX4's diag
missed because BOTH parse_fields and the census classifier skipped any
statement containing '(': `int unk58[(0xe8 - 0x58) / 4];` -- a
parenthesized expression-length array (class 2 sub-case). A slice-wide
scan for '(' inside bracket groups in selected blocks found exactly
this one statement. Fix: the '(' method test in both parse_fields and
census_declarations now ignores bracket-group contents. Result: unk58
lands @88/144 (name encodes 0x58; array ends at 0xe8=232 where m_bFlag
now lands), struct size 92->236, census declared 2267->2268.
