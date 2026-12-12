# S2-ARB-LOADSAVE-VAMAP — status (COMPLETE)

Lane: binary+ledger arbitration (VM only, no builds, no ledger edits, no
flips) for the RA-LOADSAVE-T1-1 VA-mismap finding in ledger-G060.

Evidence basis: real exe ~/workspace/openfallout3/playercam-work/
Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified this lane).
All bodies below disassembled by this lane from that binary (capstone);
class identity proven by this lane via RTTI type-descriptor → COL →
vtable slots (NiObject LoadBinary slot = vtable+0x4c, SaveBinary =
vtable+0x58). Scratch (disasm + vtable script):
~/workspace/openfallout3/s2-arb-loadsave-vamap-scratch/

## RTTI vtable proof (this lane, from the real exe)
- NiBlendQuaternionInterpolator: TD 00f79238, COL 00ee1254, vtable
  00e30d7c → Load(+0x4c) = **008cf0d0**, Save(+0x58) = **008cf0f0**.
- NiBlendPoint3Interpolator: TD 00f79264, COL 00ee12b0, vtable 00e30e6c
  → Load(+0x4c) = 008cfa70, Save(+0x58) = **008cf700**.
- NiBlendColorInterpolator: TD 00f7928c, COL 00ee130c, vtable 00e30f5c
  → Load(+0x4c) = **008d0080**, Save(+0x58) = **008cfc60**.
- NiBlendInterpolator (base): vtable 00e2d34c → Load = 008b19a0,
  Save = 008b1ee0 (matches the first call in every true Blend body).
- 004af650 / 004af670 / 004afa50 are referenced ONLY as slots in the
  TESLevCharacter (vtable ~00dc7900), TESLevCreature (~00dc7af8) and
  TESLevItem (~00dc7cc8) vtables. No Gamebryo vtable references them.

Helper identities (disassembled this lane):
- 0x83faa0 = 16-byte value Load: 4 stream reads × 4 B at +0/+4/+8/+0xC
  (shared quaternion / colorA loader).
- 0x8377c0 = 16-byte value Save: 4 stream writes × 4 B, same layout.
- 0x83fa20 = NiPoint3 Save: 3 stream writes × 4 B.
- TES-side helpers at the mismapped VAs are NOT value transfers:
  0x454390 = TESForm-family base load (flag-gated 4 B read + vtable
  call), 0x457880 = large SEH list-loading loop (allocates/loads list
  records), 0x78c030 = bare `ret 4` empty stub, 0x457a00 = 10-byte
  stream-flag test (no writes), 0x454370 = flag-gated single 4 B write,
  0x4571a0 = linked-list writer loop (walks list at this+0x14, writes
  per-node records).

## Q1 — the three mismapped G060 rows: trace follows the Blend body

### Row 004af650 (G060 line 11) — trace follows the BLEND body (008cf0d0)
Trace elements vs body at the row's VA vs true body at 008cf0d0:
- SIG LoadBinary, NiStream& — generic shape matches both bodies.
- Trace: CALL NiBlendInterpolator::LoadBinary FIRST. Body at 004af650
  calls **0x454390** (TES base load), NOT 0x8b19a0. Body at 008cf0d0
  calls **0x8b19a0** FIRST. → trace matches 008cf0d0.
- Trace: CALL value LoadBinary at this+0x30, 16-byte quaternion value.
  Body at 004af650 calls **0x457880** at +0x30 (list loader, not a
  16 B transfer). Body at 008cf0d0 calls **0x83faa0** at +0x30
  (4 reads × 4 B = 16 B). → trace matches 008cf0d0.
- (Trace's "(RgbaColor*)" cast on the +0x30 value is a naming artifact —
  helper 0x83faa0 is shared by quaternion and colorA; the trace's own
  annotation says "16-byte quaternion value". Does not change the
  element match.)
**Disposition: trace follows the Blend body. This row is a MIS-KEYED
DUPLICATE of the true-VA work item at 008cf0d0 — NOT genuine TES work
at 004af650.**

### Row 004af670 (G060 line 12) — trace follows the BLEND body (008cf0f0)
- Trace: CALL FUN_00a37ec0 base SaveBinary FIRST (= 0x8b1ee0, the
  NiBlendInterpolator Save). Body at 004af670 calls **0x78c030**, an
  empty `ret 4` stub — NOT 0x8b1ee0. Body at 008cf0f0 calls **0x8b1ee0**
  FIRST. → trace matches 008cf0f0.
- Trace: CALL ((NiQuaternion*)(this+0x30))->SaveBinary. Body at
  004af670 calls **0x457a00** at +0x30 (flag test, writes nothing).
  Body at 008cf0f0 calls **0x8377c0** at +0x30 (4 writes × 4 B = 16 B
  quaternion save). → trace matches 008cf0f0.
**Disposition: trace follows the Blend body. MIS-KEYED DUPLICATE of
the true-VA work item at 008cf0f0 — NOT genuine TES work at 004af670.**

### Row 004afa50 (G060 line 13) — trace follows the BLEND body (008cf700)
- Trace: SIG NiBlendPoint3Interpolator::SaveBinary; CALL FUN_00a37ec0
  base SaveBinary FIRST. Body at 004afa50 calls **0x454370** (TES
  flag-gated 4 B write), NOT 0x8b1ee0. Body at 008cf700 calls
  **0x8b1ee0** FIRST. → trace matches 008cf700.
- Trace: CALL value SaveBinary at this+0x30 (point3 value). Body at
  004afa50 calls **0x4571a0** at +0x30 (linked-list writer loop). Body
  at 008cf700 calls **0x83fa20** at +0x30 (3 writes × 4 B = 12 B
  point-3 save). → trace matches 008cf700.
**Disposition: trace follows the Blend body. MIS-KEYED DUPLICATE of
the true-VA work item at 008cf700 — NOT genuine TES work at 004afa50.**

Summary Q1: all three rows are (b) — the trace follows the Blend body
at the true VA in every element (base call identity, +0x30 offset,
value size/type). None of the three traces describes the TESForm-family
body actually at its keyed VA in any element beyond the generic
thiscall/ret-4 shape. The bodies at 004af650/004af670/004afa50 are real
TES work, but they are NOT the work these rows describe; whether those
TES bodies have their own rows elsewhere is outside this lane's brief
(the three VAs appear as row keys ONLY in ledger-G060 — verified by
grep over audit/chunks/*.tsv).

## Q2 — the existing 008cf0d0 row (G060 line 368): trace does NOT describe the body
Row attribution: NiBlendColorInterpolator, trace = SaveBinary; CALL
FUN_00a37ec0 base SaveBinary; CALL m_kColorValue.SaveBinary.
Actual body at 008cf0d0 (disassembled this lane): call **0x8b19a0**
(NiBlendInterpolator::**Load**Binary) FIRST; lea ecx,[esi+0x30]; call
**0x83faa0** (16 B **Load** helper). It is a Load, not a Save; the
value is the quaternion member, not m_kColorValue. The trace matches
the body in NO element except the generic shape and the +0x30 offset.
(The trace's shape — base Save + color-value Save — resembles the real
NiBlendColorInterpolator::SaveBinary at 008cfc60, which already has
its own row in ledger-G041 line 110, attribution FUN_008cfc60.)

**Flip-eligibility statement (explicit, two parts):**
1. On its own stored trace, the 008cf0d0 row is NOT flip-eligible: the
   trace describes a different function (Color Save) than the body at
   the VA (Quaternion Load).
2. The body actually at 008cf0d0 (NiBlendQuaternionInterpolator::
   LoadBinary) WAS verified element-for-element by RA-LOADSAVE-T1-1:
   the port implementation audited there (filed under the mismapped
   004af650 key) matches this body exactly (base Load 0x8b19a0 first,
   quaternion Load helper 0x83faa0 = 4 reads × 4 B at +0x30). Therefore
   **once the coordinator corrects this row's class attribution to
   NiBlendQuaternionInterpolator::LoadBinary AND supersedes the stored
   trace by annotation (text below), the row is flip-eligible on the
   RA's existing element proof, with no new RA required for the body
   itself.** The flip decision remains the coordinator's.

## Q3 — cross-ledger search for 008cf0f0 / 008cf700
Both VAs DO have rows in other chunk ledgers (grep over all
audit/chunks/*.tsv, row-key match; neither has a G060 row):
- **008cf0f0 — ledger-G073 line 79**, attribution
  NiPSysVortexFieldModifier LoadBinary. Its trace (base
  NiPSysFieldModifier::LoadBinary + NiColor Load at +0x30, "direction
  vector") does NOT describe the body at 008cf0f0 either: the real
  body is NiBlendQuaternionInterpolator::SaveBinary (base Save
  0x8b1ee0 + quaternion Save 0x8377c0 at +0x30) — the G073 trace has
  the direction (Load vs Save), base class and value type all wrong.
  That row is itself VA-misattributed; flagged for the coordinator.
- **008cf700 — ledger-G072 line 57**, attribution
  NiPSysGravityFieldModifier SaveBinary. Its trace (base
  NiPSysFieldModifier::SaveBinary + NiColor Save at +0x30) parallels
  the real body only in direction (Save) and the +0x30 offset: the
  real body is NiBlendPoint3Interpolator::SaveBinary (base Save
  0x8b1ee0 = NiBlendInterpolator, + NiPoint3 Save 0x83fa20 = 3×4 B at
  +0x30) — base class and value type in the G072 trace are wrong.
  That row is itself VA-misattributed; flagged for the coordinator.
So neither body is outside the audit's row universe, but neither
existing row correctly names it: the BlendQuaternion Save work item
currently exists only as the mis-keyed G060 row 004af670, and the
BlendPoint3 Save work item only as the mis-keyed G060 row 004afa50
(plus the misattributed G073/G072 rows keyed at the true VAs).

## Q4 — RA's claim about 0x8d0080: VERIFIED; row exists in G060
- RTTI: NiBlendColorInterpolator vtable 00e30f5c, Load slot (+0x4c) =
  008d0080. The RA's claim is correct.
- Body at 008d0080 (disassembled this lane): call 0x8b19a0 (base Load)
  FIRST; lea edi,[esi+0x30]; call 0x83faa0 (16 B load); push 0xf79348;
  call 0x46c400 (4-float inequality predicate vs the default constant
  at 0xf79348); if not-equal, mov byte [esi+0x40],1.
- Row existence: **008d0080 already has a row — ledger-G060 line 391**,
  attribution NiBlendColorInterpolator_shell, LoadBinary. Its trace
  describes the body element-for-element: base Load ✓; 16-byte color
  load at +0x30 ✓; IF(color != default) set *(bool*)(this+0x40)=true
  ✓. Only artifact: the trace names the default constant
  &DAT_011a9430, whereas the exe pushes 0x00f79348 — a trace-side
  naming/address artifact, not an element mismatch. No other ledger
  has a row keyed 008d0080. This row needs NO repair beyond (at most)
  the optional constant-address note in the annotations below.

## Q5 — recommended annotation texts (coordinator executes; verdicts unchanged)
Append to the row's difference/annotation field, verbatim:

G060 row 004af650:
"[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] VA-MISMAP: exe body at
004af650 (MD5 cca1519163124089e768cfe336c416a5) is a TESForm-family
virtual (slots in TESLevCharacter/TESLevCreature/TESLevItem vtables
only): call 0x454390, then list-load helper 0x457880 at this+0x30.
This row's canon_trace instead describes
NiBlendQuaternionInterpolator::LoadBinary, whose true body is at
008cf0d0 (RTTI vtable 00e30d7c slot +0x4c). MIS-KEYED DUPLICATE of
the 008cf0d0 work item; not TES work under this row. Verdict
unchanged by ARB."

G060 row 004af670:
"[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] VA-MISMAP: exe body at
004af670 is a TESForm-family virtual (TESLevCharacter/Creature/Item
vtables only): call 0x78c030 (empty ret-4 stub), then flag-test
0x457a00 at this+0x30. This row's canon_trace instead describes
NiBlendQuaternionInterpolator::SaveBinary, whose true body is at
008cf0f0 (RTTI vtable 00e30d7c slot +0x58). MIS-KEYED DUPLICATE of
the 008cf0f0 work item; not TES work under this row. Verdict
unchanged by ARB."

G060 row 004afa50:
"[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] VA-MISMAP: exe body at
004afa50 is a TESForm-family virtual (TESLevCharacter/Creature/Item
vtables only): call 0x454370, then linked-list writer 0x4571a0 at
this+0x30. This row's canon_trace instead describes
NiBlendPoint3Interpolator::SaveBinary, whose true body is at
008cf700 (RTTI vtable 00e30e6c slot +0x58). MIS-KEYED DUPLICATE of
the 008cf700 work item; not TES work under this row. Verdict
unchanged by ARB."

G060 row 008cf0d0:
"[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] MISATTRIBUTION: exe body at
008cf0d0 is NiBlendQuaternionInterpolator::LoadBinary (RTTI vtable
00e30d7c slot +0x4c): call 0x8b19a0 (NiBlendInterpolator::LoadBinary)
FIRST, then 16-byte load helper 0x83faa0 (4 reads x 4 B) at
this+0x30. The stored canon_trace (NiBlendColorInterpolator
SaveBinary) does NOT describe this body and is superseded by this
annotation. NiBlendColorInterpolator::LoadBinary is at 008d0080
(own row, this ledger line 391); its SaveBinary is at 008cfc60
(row in ledger-G041). RA-LOADSAVE-T1-1 verified the port
implementation of THIS body element-for-element (audited under the
mis-keyed 004af650 row); with this attribution correction the row
is flip-eligible on that proof. Verdict unchanged by ARB."

G073 row 008cf0f0 (cross-ledger, coordinator's call):
"[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] MISATTRIBUTION: exe body at
008cf0f0 is NiBlendQuaternionInterpolator::SaveBinary (RTTI vtable
00e30d7c slot +0x58): call 0x8b1ee0 (NiBlendInterpolator::SaveBinary)
FIRST, then quaternion Save helper 0x8377c0 (4 writes x 4 B) at
this+0x30. The stored canon_trace (NiPSysVortexFieldModifier
LoadBinary) does not describe this body. Verdict unchanged by ARB."

G072 row 008cf700 (cross-ledger, coordinator's call):
"[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] MISATTRIBUTION: exe body at
008cf700 is NiBlendPoint3Interpolator::SaveBinary (RTTI vtable
00e30e6c slot +0x58): call 0x8b1ee0 (NiBlendInterpolator::SaveBinary)
FIRST, then NiPoint3 Save helper 0x83fa20 (3 writes x 4 B) at
this+0x30. The stored canon_trace (NiPSysGravityFieldModifier
SaveBinary) matches only in direction and offset. Verdict unchanged
by ARB."

G060 row 008d0080 (optional note only; no repair needed):
"[ARB S2-ARB-LOADSAVE-VAMAP 2026-12-05] VERIFIED: 008d0080 is
NiBlendColorInterpolator::LoadBinary (RTTI vtable 00e30f5c slot
+0x4c); stored trace matches the exe body element-for-element. The
default-color constant named &DAT_011a9430 in the trace is at
0x00f79348 in the exe. Verdict unchanged by ARB."

## Counts
- Mismapped G060 rows arbitrated: 3/3 — all "trace follows the Blend
  body" (mis-keyed duplicates), none stands as TES work.
- 008cf0d0 row: trace ≠ body; flip-eligible on RA-LOADSAVE-T1-1's
  element proof after coordinator's attribution+trace annotation.
- Cross-ledger: 008cf0f0 row exists (G073, misattributed);
  008cf700 row exists (G072, misattributed); 008d0080 row exists
  (G060, correct, trace verified).
- No ledger edited, nothing flipped, no PC work.
