# S2-RA-LOADSAVE-T1-1 — status (COMPLETE)

Lane: independent element re-audit (VM) of Load/SaveBinary Tier-1 slice 1
(12 rows, ledger-G060), implementation commit
71793f8818f753c8d5067ec49b6e50a97cc1d6ca on port/s2-w13.
No PC builds/tests run. No ledger flips.

## Method / provenance
- Code obtained INDEPENDENTLY: PC `git archive` of 71793f8 from
  A:\Project\openfo3-s2-w13 → single tar in A:\Project\openfo3-re\staging →
  scp (inline quoted options) → SHA-256 verified on VM BEFORE extracting:
  PC hash = VM hash = 15ae5007b130294b3bc2088fe756d051cdd38775dcbaec02ae
  fa630a6001f152 (10,158,080 bytes). Extracted tree read at
  s2-ra-loadsave-t1-1-scratch/tree; audited file
  crates/fo3_nif/src/stream_load_save.rs (581 lines), wired in lib.rs:12.
- Evidence basis: REAL exe ~/workspace/openfallout3/playercam-work/
  Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief).
  Every row disassembled from the real binary (capstone, PE parsed
  manually); class identity proven via RTTI type-descriptor → COL →
  vtable slots (NiObject LoadBinary slot = vtable+0x4c, SaveBinary =
  vtable+0x58, cross-confirmed on NiBSplineTransformInterpolator and
  NiBSplineCompColorInterpolator vtables).

## Headline finding — 3 Blend rows are VA-mismapped in the ledger
The ledger VAs 004af650 / 004af670 / 004afa50 do NOT hold the claimed
functions in the real exe. Those addresses are game-code (0x004xxxxx)
functions referenced ONLY by the TESLevCharacter / TESLevCreature /
TESLevItem vtables (shared slots) — TESForm-family virtuals, not
Gamebryo interpolators. Their real bodies confirm this: 004af650 calls
0x454390 then a list-loading helper 0x457880 at +0x30; 004af670 calls an
empty `ret 4` stub 0x78c030 then 0x457a00; 004afa50 calls 0x454370 then
0x4571a0. None is a 16-byte quaternion / 12-byte point-3 value transfer.
The TRUE canon bodies (RTTI vtable-verified) are:
- NiBlendQuaternionInterpolator::LoadBinary = 008cf0d0
  (base 0x8b19a0 NiBlendInterpolator::LoadBinary FIRST, then quaternion
  Load helper 0x83faa0 = 4 reads × 4 B at +0x30)
- NiBlendQuaternionInterpolator::SaveBinary = 008cf0f0
  (base 0x8b1ee0 NiBlendInterpolator::SaveBinary FIRST, then quaternion
  Save helper 0x8377c0 = 4 writes × 4 B at +0x30)
- NiBlendPoint3Interpolator::SaveBinary = 008cf700
  (base 0x8b1ee0 FIRST, then NiPoint3::SaveBinary 0x83fa20 = 3 writes ×
  4 B at +0x30)
The implemented sequences match those true bodies element-for-element,
but the rows as keyed (and the `canon_va` values stored in
LOAD_SAVE_SPECS for them) name the wrong addresses. Per the rule
"real-exe VAs — the binary arbitrates", these 3 rows are NOT-PASS and
NOT flip-ready. (008cf0d0 already exists as a separate G060 row —
misattributed there to NiBlendColorInterpolator, whose real Load is
0x8d0080; 008cf0f0 / 008cf700 have no G060 row. Ledger repair is the
coordinator's call, not this lane's.)

## Per-row verdicts
| VA | Verdict | Binary evidence (real exe) vs port |
|----|---------|-------------------------------------|
| 004af650 | NOT-PASS | VA identity fails (see headline). Content matches true body at 008cf0d0, but that is a different row. |
| 004af670 | NOT-PASS | VA identity fails. True body at 008cf0f0 matches content. |
| 004afa50 | NOT-PASS | VA identity fails. True body at 008cf700 matches content. |
| 008ca2c0 | PASS | RTTI vtable Save slot = 008ca2c0. Base Save 0x8d1d80 (NiBSplineInterpolator) FIRST; transform sub Save 0x8afe30 at +0x1c; handles at +0x3c/+0x40/+0x44, each backing-stream Write of 4 B. Port: base cb, save_quat_transform, 3× write_u32 in order. Exact. |
| 008ca350 | PASS | Base Load 0x8d1ca0 FIRST; transform Load 0x8afe80 at +0x1c; handles Read 4 B ×3 at +0x3c/+0x40/+0x44. Port identical order/sizes, handles u32. |
| 008ca750 | PASS | RTTI vtable Save slot = 008ca750. Base Save 0x8d1d80 FIRST; NiPoint3 Save 0x83fa20 (3×4 B) at +0x1c; handle Write 4 B at +0x28. Port identical. |
| 008ca7e0 | PASS | RTTI vtable Load slot = 008ca7e0. Base Load 0x8d1ca0 FIRST; NiPoint3 Load 0x823eb0 (3×4 B) at +0x1c; handle Read 4 B at +0x28. Port identical. |
| 008cab70 | PASS | RTTI vtable Load slot = 008cab70. Base Load FIRST; float value Read 4 B at +0x1c; handle Read 4 B at +0x20. Port identical. |
| 008caff0 | PASS | Direct `call 008ca350` (parent NiBSplineTransformInterpolator::LoadBinary) FIRST — port chains through load_bspline_transform_interpolator, exact. Then ReadComp at +0x48, size 0x18, elem 4 = 6 floats. Port reads [f32;6]. |
| 008cb2b0 | PASS | Direct `call 008ca7e0` (parent Point3 Load) FIRST — port chains identically. Then Read 8 B at +0x2c = 2-float pair. Port [f32;2]. |
| 008cb520 | PASS | Direct `call 008cab70` (NiBSplineFloatInterpolator::LoadBinary) FIRST — port chains identically. Then Read 8 B at +0x24 = 2-float pair. Port [f32;2]. |
| 008cb830 | PASS | RTTI vtable Save slot = 008cb830. Base `call 008cbb80` = NiBSplineColorInterpolator::SaveBinary (RTTI vtable +0x58 verified) FIRST — port takes it as base callback. Then Write 8 B at +0x34. Port writes [f32;2] after base. |

Sub-object layouts verified in binary: NiQuatTransform Load 0x8afe80 /
Save 0x8afe30 = Point3 (3×4 B) at +0, quaternion (4×4 B) at +0xC, scale
4 B at +0x1C → 32 B, order translation/rotation/scale = port's
QuatTransformValue exactly. Point-3 sub-objects = 3×4 B via
0x823eb0 (load) / 0x83fa20 (save). Quaternion sub-objects = 4×4 B via
0x83faa0 / 0x8377c0. All handle fields are 4-byte stream scalar
reads/writes (port u32) — no 8-byte handle anywhere.

## Draft-deviation claims — independently re-derived from the binary
All 8 CONFIRMED as claims about canon content:
1. 008ca2c0 class = NiBSplineTransformInterpolator (RTTI vtable Save
   slot), transform sub-object at +0x1c, three handles are 4-byte
   writes (not the draft's float fields). CONFIRMED.
2. 008ca750 class = NiBSplinePoint3Interpolator (RTTI vtable), point-3
   sub-object at +0x1c, one 4-byte handle at +0x28. CONFIRMED.
3. 008cb520 base is NiBSplineFloatInterpolator::LoadBinary: the binary
   body's first operation is a direct `call 008cab70` (that class's
   RTTI-verified Load). The parameter table's "BASE:m_fFloatValue" is
   garbled. CONFIRMED.
4. 008cb830 last field is a 2-float pair, not an integer: the 8-byte
   Write at +0x34 is matched by float treatment of both halves in the
   class's own binary code — copy code at 0x8cb797/0x8cb79f performs
   `fld [edi+0x34]` / `fld [edi+0x38]` (FPU loads of each half), and
   construction loads a float constant (FLT_MAX, at 0xe30654) into both
   +0x34 and +0x38 via FPU stores. CONFIRMED (the twin IsEqual naming
   agrees; the binary evidence stands alone).
5. 008cb2b0 field is a 2-float pair: Read size operand is 8 at +0x2c.
   CONFIRMED.
6. 008caff0 offset/half-range is 6 floats: ReadComp size operand 0x18,
   element size 4, at +0x48. CONFIRMED.
7. Blend quaternion +0x30 is a 4-float quaternion (16 B) on both sides:
   true bodies 008cf0d0/008cf0f0 use quaternion helpers 0x83faa0 /
   0x8377c0 (4×4 B). CONFIRMED in content (the twin's "colour-typed
   helper" wording is a twin artifact; the real load helper is the
   quaternion loader). Row still NOT-PASS on VA identity.
8. BlendPoint3 +0x30 is a 3-float point-3: true body 008cf700 uses
   NiPoint3 Save 0x83fa20 (3×4 B). CONFIRMED in content. Row still
   NOT-PASS on VA identity.

## Seam judgements
- Base-class bodies as callbacks: NON-BLOCKING. In every binary body
  the base call is the FIRST operation, and every port function invokes
  its base callback first, in the same position. Canon comp-class
  bodies call the parent Load directly (008caff0→008ca350,
  008cb2b0→008ca7e0, 008cb520→008cab70 — all verified as direct call
  targets), and the port chains through the slice's own parent
  functions in exactly that shape. For 008cb830 the canon base chain
  (NiBSplineColorInterpolator::SaveBinary 0x8cbb80 = BSplineInterpolator
  Save + RGBA color 4×4 B at +0x1c + 4 B handle at +0x2c) is supplied as
  one callback; that preserves this row's call order and byte
  semantics — the base chain's elements belong to the base classes' own
  rows, not this one.
- NiQuatTransform validity-byte gate (row 008afe80, G062): NON-BLOCKING
  for this slice, with a recorded caveat. In the real 0x8afe80, after
  translation/rotation/scale are read, IF stream version
  [stream+0xD8] < 0x0A01006E three 1-byte validity flags are read and
  zero-flagged components are reset to a default float. That gate sits
  INSIDE 0x8afe80's own body — it is that row's element, at exactly the
  sub-object seam where canon (and the port) place the call. The port's
  QuatTransformValue reproduces the modern-version layout (3f/4f/1f,
  32 B) exactly, and the canon Save side 0x8afe30 has NO gate (point-3
  save + quaternion save + 4 B scale only), matching the port's save.
  Caveat: until row 008afe80 is itself implemented faithfully and wired
  in place of the port's quat-transform helper, loading a
  pre-0x0A01006E stream would diverge inside the sub-object — that
  divergence is attributable to row 008afe80, not to rows
  008ca2c0/008ca350/008caff0 audited here.

## Naming / address grep (new module)
- Decompiler identifiers FUN_ / DAT_ / Cls_ / GlobalObjectO2: 0 hits. PASS.
- Canon addresses: the LOAD_SAVE_SPECS table stores a `canon_va` data
  field per row (12 entries) — canon addresses present as spec data by
  the GEN-prep design, none in comments (other hex literals are test
  sentinels). Flagged for the coordinator: if the standing rule is "no
  canon addresses in code", this is a module-level cleanup item; it does
  not affect any row's element match. For the 3 Blend rows the stored
  values are additionally the WRONG addresses (see headline).

## Counts
- Rows audited: 12. PASS: 9. NOT-PASS: 3 (004af650, 004af670, 004afa50
  — all on real-exe VA identity, not on sequence content).
- Draft deviations re-derived: 8/8 confirmed (2 of them, #7/#8, confirm
  content for rows that fail on VA).
- Flip-ready VA list (fully proven, 9): 008ca2c0, 008ca350, 008ca750,
  008ca7e0, 008cab70, 008caff0, 008cb2b0, 008cb520, 008cb830.
- NOT flip-ready: 004af650, 004af670, 004afa50 (ledger VA mismapping;
  recommend ledger repair toward 008cf0d0 / 008cf0f0 / 008cf700, whose
  bodies the implementation already matches in content — those rows
  need their own audit/attribution fix before any flip).
Scratch (disasm script + extracted tree + tar):
~/workspace/openfallout3/s2-ra-loadsave-t1-1-scratch/
