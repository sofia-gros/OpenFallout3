# S2-W-LOADSAVE-T1-1 — status

Lane: NiObject Load/SaveBinary Tier-1 slice 1 (fo3_nif, worktree w13, branch port/s2-w13).
Worktree HEAD verified: da8c8fe2b5566fe603ea1114d19223ce4f0f04ff, clean tree, branch port/s2-w13. OK.

## Candidate rows (first Tier-1 rows in parameter_table.tsv order with draft entries) + CURRENT ledger verdicts (checked 2026-12-05 in audit/chunks/ledger-G060.tsv directly)

| # | VA | Class / side | Ledger | Current verdict |
|---|----|--------------|--------|-----------------|
| 1 | 004af650 | NiBlendQuaternionInterpolator LoadBinary | G060 | 関数がない未実装 |
| 2 | 004af670 | NiBlendQuaternionInterpolator SaveBinary | G060 | 関数がない未実装 |
| 3 | 004afa50 | NiBlendPoint3Interpolator SaveBinary | G060 | 関数がない未実装 |
| 4 | 008ca2c0 | NiBSplineTransformInterpolator SaveBinary | G060 | 関数がない未実装 |
| 5 | 008ca350 | NiBSplineTransformInterpolator LoadBinary | G060 | 関数あるが中身が違う |
| 6 | 008ca750 | NiBSplinePoint3Interpolator SaveBinary | G060 | 関数がない未実装 |
| 7 | 008ca7e0 | NiBSplinePoint3Interpolator LoadBinary | G060 | 関数がない未実装 |
| 8 | 008cab70 | NiBSplineFloatInterpolator LoadBinary | G060 | 関数がない未実装 |
| 9 | 008caff0 | NiBSplineCompTransformInterpolator LoadBinary | G060 | 関数あるが中身が違う |
| 10 | 008cb2b0 | NiBSplineCompPoint3Interpolator LoadBinary | G060 | 関数あるが中身が違う |
| 11 | 008cb520 | NiBSplineCompFloatInterpolator LoadBinary | G060 | 関数あるが中身が違う |
| 12 | 008cb830 | NiBSplineCompColorInterpolator SaveBinary | G060 | 関数がない未実装 |

All 12 still open — none skipped as 合格/現代化層. Skipped at selection: 00ac00d0 (G001, no draft entry), 008baab0 (G060, no draft entry).

## Draft deviations found (verified against f3_decomp sources + ledger traces)
1. 008ca2c0: draft class name "A503E0Light" is a twin placeholder; real class is NiBSplineTransformInterpolator (SaveBinary). Draft field "m_kFogTint" is the transform sub-object; draft "m_fValue0/1/2" are the three u32 control-point handles (translation/rotation/scale), written 4 bytes each by the scalar save helper.
2. 008ca750: draft class name "A50880Light" is a twin placeholder; real class is NiBSplinePoint3Interpolator (SaveBinary). "m_kFogTint" is the point-3 value sub-object; "m_fValue" is the u32 control-point handle.
3. 008cb520: parameter table renders the base call as "BASE:m_fFloatValue" — garbled. Canon (fnv 0x00a51660): base call is NiBSplineFloatInterpolator::LoadBinary; the class's own field is only the offset/half-range pair.
4. 008cb830: draft field "m_iFourthElementInteger" implies an integer; the field written (8 bytes) is the float offset/half-range pair (the class's IsEqual in the same canon file names it as a 2-element float array at +0x34).
5. 008cb2b0: draft field "m_fSequenceOffset" is singular, but canon reads 8 bytes at that field — a 2-float offset/half-range pair.
6. 008caff0: draft field "m_afOffsetAndHalfRange" is 6 floats (0x18 bytes, component size 4), not a scalar.
7. 004af650/004af670: the +0x30 sub-object is a 4-float quaternion value (load side invokes it through a colour-typed helper, save side through the quaternion type — same 16-byte layout).
8. 004afa50: the +0x30 sub-object is a 3-float point-3 value (colour save helper writes its 3 components), not a 4-float colour.

## Implementation — DONE
New module `crates/fo3_nif/src/stream_load_save.rs` (wired into lib.rs with one added line `pub mod stream_load_save;`), following stream.rs conventions: functions operate on the underlying/backing `BinaryStream`, take the base class's LoadBinary/SaveBinary as a leading callback (the canon base call is first in every row), then read/write the class's own fields in canon order. Corrected `LOAD_SAVE_SPECS` table (12 rows) included. Comp-class loads chain through the parent-class functions of this same slice (CompTransform → Transform, CompPoint3 → Point3, CompFloat → Float). The transform sub-object is represented by its own field sequence (translation 3f, rotation 4f, scale 1f). Zero decompiler identifiers in code/comments/tests (grep verified).

Rows implemented (12):
- NiBlendQuaternionInterpolator LoadBinary VA 004af650; SaveBinary VA 004af670
- NiBlendPoint3Interpolator SaveBinary VA 004afa50
- NiBSplineTransformInterpolator SaveBinary VA 008ca2c0; LoadBinary VA 008ca350
- NiBSplinePoint3Interpolator SaveBinary VA 008ca750; LoadBinary VA 008ca7e0
- NiBSplineFloatInterpolator LoadBinary VA 008cab70
- NiBSplineCompTransformInterpolator LoadBinary VA 008caff0
- NiBSplineCompPoint3Interpolator LoadBinary VA 008cb2b0
- NiBSplineCompFloatInterpolator LoadBinary VA 008cb520
- NiBSplineCompColorInterpolator SaveBinary VA 008cb830

Canon sources cited: f3_decomp niblendquaternioninterpolator.cpp (@fnv 0x00a554c0/0x00a554e0), niblendpoint3interpolator.cpp (0x00a55ad0), nibsplinetransforminterpolator.cpp (0x00a503e0/0x00a50470), nibsplinepoint3interpolator.cpp (0x00a50880/0x00a50910), nibsplinefloatinterpolator.cpp (0x00a50cd0), nibsplinecomptransforminterpolator.cpp (0x00a51140), nibsplinecomppoint3interpolator.cpp (0x00a51400), nibsplinecompfloatinterpolator.cpp (0x00a51660), nibsplinecompcolorinterpolator.cpp (0x00a51970 + IsEqual 0x00a51730 for the float-pair field).

Rows stopped: none. Note (honest scope): the base-class bodies themselves (NiBlendInterpolator, NiBSplineInterpolator) are separate ledger rows outside this slice and are supplied as callbacks; the NiQuatTransform sub-object's pre-0x0A01006E validity-byte gate belongs to its own row (008afe80, G062) and is not reproduced inside the transform value sequence.

## Tests — VM full fo3_nif suite (git-archive route from the committed tree, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1)
**13 passed / 0 failed** (baseline at da8c8fe: 3 passed / 0 failed; this slice adds 10 tests, all passing; doc-tests 0/0). Byte-sequence assertions compare exact buffers (like-for-like); one test additionally compares sorted-byte multisets.

## Commit
**71793f8818f753c8d5067ec49b6e50a97cc1d6ca** on port/s2-w13 (parent da8c8fe, verified before coding; tree clean after commit). Local only, no push. No ledger flips.

## Remaining Tier-1 rows after this slice: 19 of 31
00ac00d0 (G001), 008baab0, 008ccb60, 008cf0d0, 008d0500 (G060), 0061aa60 (G061), 00945080, 00849ce0 (G067), 00863fa0, 0083c460, 0083fa20, 00833ab0 (G068), 008515e0 (G069), 00abf740, 00abfea0, 00ac9be0, 00acc8e0 (G072), 00ac6210 (G073), 00abbc00 (G349). Of these, 008cf0d0 and 008d0500 already have draft entries (next slice candidates); the other 17 include the 8 draft-dropped rows needing hand-checked generation.
