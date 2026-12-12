# S2-RA-LOADSAVE-T1-2 — status (COMPLETE)

Lane: independent element re-audit (VM) of Load/SaveBinary Tier-1 slice 2
(12 rows), implementation commit 884e1d70f2087bd207ba9d1ae8cd2e1edc448705
on port/s2-w13. No PC builds/tests run. No ledger flips.

## Method / provenance
- Code obtained INDEPENDENTLY: PC `git archive` of 884e1d7 from
  A:\Project\openfo3-s2-w13 → A:\tmp\s2ra-t1-2-884e1d7.tar → scp (inline
  quoted options) → SHA-256 verified on VM BEFORE extracting:
  PC hash = VM hash = d8f3d4253cb9fd685c90020502b5f7896304436db8f8c7a124bc0490434a6ab7
  (matches the finisher's hash, obtained separately). Extracted tree read
  at s2-ra-loadsave-t1-2-scratch/tree; audited file
  crates/fo3_nif/src/stream_load_save.rs (1045 lines, 24 spec rows).
- Evidence basis: REAL exe ~/workspace/openfallout3/playercam-work/
  Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified this lane).
  Every row disassembled from the real binary (capstone); class identity
  proven via RTTI type-descriptor → COL → vtable slots (NiObject
  LoadBinary slot = vtable+0x4c, SaveBinary = vtable+0x58), per the
  T1-1 precedent and the BINDING S2-ARB-LOADSAVE-VAMAP dispositions.
- Scratch: ~/workspace/openfallout3/s2-ra-loadsave-t1-2-scratch/
  (disasm.py, disasm-main.txt, disasm-helpers.txt, disasm-rtti-check.txt,
  vtables2.py, vtables3.py, refs.py, tar + extracted tree).

## Headline findings — 2 NEW VA mismaps (same failure class as T1-1)
- **0061aa60 (G061) is NOT NiFloatInterpController::LoadBinary.** The body
  at 0061aa60 is a single `jmp 0x65a340`; the target is a large SEH
  game-side function (global-manager references, calls 0xaad3a0 /
  0x4691c0 / 0xaef280 …, no stream argument use, no base call, no stream
  reads/writes). No pointer anywhere in the exe references 0061aa60 (not
  a vtable slot). RTTI proof: NiFloatInterpController TD 00f786d4, COL
  00ee14a8, vtable 00e31514 → Load(+0x4c) = **008d1870**, which is itself
  a `jmp 0x8b2710` = NiSingleInterpController::LoadBinary (the class does
  not override Load; it inherits it). The port's base-call-only sequence
  matches that TRUE body's content, but the row as keyed fails VA
  identity — NOT-PASS, NOT flip-ready (T1-1 precedent: binary arbitrates).
- **00945080 (G067) is NOT NiCollisionObject::LoadBinary.** RTTI proof:
  00945080 is the Load slot (+0x4c) of **bhkExtraData** (TD 0105fcd4,
  COL 00ee4910, vtable 00e7a35c; Save slot = 00945380, whose body calls
  NiExtraData::SaveBinary 0x8459d0 first — consistent). Its body: call
  0x845bc0 (NiExtraData::LoadBinary, RTTI-verified) FIRST, then stream
  call 0x82b620. The TRUE NiCollisionObject::LoadBinary is at
  **00a9f0c0** (TD 00f4d6f4, COL 00edad48, vtable 00e23964, Load slot):
  call 0x825ad0 (NiObject::LoadBinary, RTTI-verified) FIRST, then stream
  call **0x82b560** — a DIFFERENT stream helper than 0x82b620 (0x82b560
  reads one 4 B link and appends to the stream array at +0x254; 0x82b620
  reads one 4 B link, appends to the array at +0x264, then loops calling
  0x82b560). The port's BaseCall+StreamCall sequence matches the
  bhkExtraData body at the keyed VA in shape, and only abstractly
  resembles the true CollisionObject body (base + one stream call) —
  concrete base and epilogue identities both differ. NOT-PASS,
  NOT flip-ready for the G067 NiCollisionObject row.

## THE 008cf0d0 QUESTION — explicit resolution
Binary facts (re-disassembled this lane; ARB dispositions confirmed):
- Body at 008cf0d0: call 0x8b19a0 (NiBlendInterpolator::LoadBinary)
  FIRST; lea ecx,[this+0x30]; call 0x83faa0 (16 B load helper = 4 reads
  × 4 B). This is NiBlendQuaternionInterpolator::LoadBinary (RTTI
  vtable 00e30d7c slot +0x4c).
- Real NiBlendColorInterpolator::LoadBinary at 008d0080: call 0x8b19a0
  FIRST; call 0x83faa0 at +0x30; **then push 0xf79348; call 0x46c400
  (4-float inequality predicate vs the default colour constant); if
  not-equal, mov byte [this+0x40],1.** 
- Real NiBlendColorInterpolator::SaveBinary at 008cfc60: call 0x8b1ee0
  (base Save) FIRST; call 0x83fb40 (16 B save helper) at +0x30.
- Slice 2's entry under 008cf0d0 (`load_blend_color_interpolator`,
  spec class_name "NiBlendColorInterpolator", is_load=true, ops
  BaseCall + SubObject("color_value"), body = base callback + read
  [f32;4]):
  1. **It DUPLICATES slice 1's function in content.** Its element
     sequence (base Load callback, then 4×4 B reads) is identical to
     slice 1's `load_blend_quaternion_interpolator`; only the field
     name/type label differs (color_value vs quaternion_value). As code
     sitting at VA 008cf0d0 it matches the true body there
     element-for-element — because the true body IS the quaternion load.
  2. **It does NOT implement NiBlendColorInterpolator::LoadBinary.** As a
     Colour load it is a WRONG (incomplete) sequence: it omits the
     colour-specific tail of 008d0080 entirely — the 0x46c400 default
     comparison against the constant at 0xf79348 and the conditional
     `byte [this+0x40] = 1` set. It also does not implement the Colour
     Save the ledger row originally claimed (008cfc60: base Save +
     write helper).
  3. Verdict: slice 2's 008cf0d0 entry is **NOT-PASS as labelled**
     (wrong class; a duplicate of the slice-1 quaternion function under
     a colour name). Recommended coordinator fix: **remove the slice-2
     spec entry + `load_blend_color_interpolator` (and its test)** —
     the true Colour Load at 008d0080 (own G060 row, line 391) still
     needs its own implementation including the compare/set-byte tail,
     and the true Colour Save is 008cfc60 (G041 row).
  4. **The G060 008cf0d0 ROW itself is flip-ready on slice 1's proof**,
     per the BINDING ARB disposition: the body at the VA was verified
     element-for-element by RA-LOADSAVE-T1-1 (audited under the mis-keyed
     004af650 key), the ARB attribution-correction annotation is already
     applied in ledger-G060 (verified this lane in the ledger file), and
     the current tree does NOT corrupt that claim — slice 1's
     `load_blend_quaternion_interpolator` is intact and unchanged at
     884e1d7; slice 2 only ADDED the duplicate colour-labelled entry.
     The flip must credit slice 1's function, not slice 2's entry.

## Per-row verdicts
| VA | Ledger | Verdict | Binary evidence (real exe) vs port |
|----|--------|---------|-------------------------------------|
| 00ac00d0 | G001 | PASS | RTTI vtable 00e8c774 Load slot = 00ac00d0. Body: call 0xac5fa0 (NiPSysModifier::LoadBinary, RTTI vtable Load slot) FIRST; mov [this+0xC],0x1964; call 0x82b620 (stream-level call, ecx=stream). Port: BaseCall, ConstAssign update_order=6500, StreamCall — exact order. **Constant verified from binary: 0x1964 = 6500, assigned with NO stream bytes for the field.** |
| 008baab0 | G060 | PASS | RTTI vtable 00e2de8c Load slot = 008baab0. Base 0x8b19a0 (NiBlendInterpolator::Load) FIRST; one 4 B underlying Read at this+0x30. Port: BaseCall + float_value read. Exact. |
| 008ccb60 | G060 | PASS | RTTI vtable 00e3094c Save slot = 008ccb60. Base call 0x78c030 = NiObject::SaveBinary (RTTI NiObject vtable Save slot; empty `ret 4` stub — a real base call, port's BaseCall correct); then one 4 B backing-stream Write (stream+0x250, write fn at +0xC) at this+8. Port: BaseCall + write_u32(num_control_points as u32) — signed i32 preserved bitwise. Exact. |
| 008cf0d0 | G060 | NOT-PASS (slice-2 entry); row flip-ready via slice 1 | See explicit resolution above. |
| 008d0500 | G060 | PASS | RTTI vtable 00e3104c Load slot = 008d0500. Base 0x8b19a0 FIRST; one 1 B underlying Read at this+0x30. Port: BaseCall + read_u8()!=0. Exact (bool byte semantics; see seam note). |
| 0061aa60 | G061 | NOT-PASS | VA identity fails — see headline. Content (base-only) matches the true inherited body at 008d1870→008b2710, but that is a different VA. |
| 00945080 | G067 | NOT-PASS | VA identity fails — body at the VA is bhkExtraData::LoadBinary; true NiCollisionObject::LoadBinary is 00a9f0c0 with different base (0x825ad0) and different epilogue helper (0x82b560). See headline. |
| 00849ce0 | G067 | PASS | RTTI vtable 00dcc7cc Load slot = 00849ce0. Base 0x83d530 (NiAdditionalGeometryData::LoadBinary, RTTI vtable Load slot) FIRST; 4 B Read at this+0x2C; 4 B Read at this+0x30. Port: BaseCall + first_value + second_value reads in order. Exact. |
| 00863fa0 | G068 | PASS | RTTI vtable 00e2652c Load slot = 00863fa0. Base 0x845bc0 (NiExtraData::LoadBinary, RTTI vtable Load slot) FIRST; 4 B Read at this+0xC. Port: BaseCall + read_i32 value. Exact. |
| 0083c460 | G068 | PASS | RTTI vtable 00e22714 Load slot = 0083c460. Base 0x8332a0 (NiDynamicEffect::LoadBinary, RTTI vtable Load slot) FIRST; 4 B Read (dimmer) at this+0xC4; then helper 0x823eb0 (3×4 B load, T1-1-verified) at +0xC8, +0xD4, +0xE0 in order. Port: BaseCall + dimmer + ambient/diffuse/specular [f32;3] each. Exact. |
| 0083fa20 | G068 | PASS | Body: NO base call; three 4 B backing-stream Writes (stream+0x250, write fn +0xC) at this+0, +4, +8. Port: save_color writes red, green, blue, no base. Exact. Naming note: this address is the shared 3-float save — the decomp file nipoint3.cpp itself names it NiColor::SaveBinary (the ledger row's attribution), while T1-1/ARB referred to the same address as the NiPoint3 save helper; the element sequence (3×4 B writes, no base) is identical under either name, so the row's trace matches element-for-element. |
| 00833ab0 | G068 | PASS | Body: NO base call; two 4 B underlying Reads at this+0, +4. Port: load_point2 reads x, y, no base. Exact. (NiPoint2 is non-polymorphic — no RTTI vtable exists; ledger trace matches the body in every element.) |

## Finisher deviation claims — independently re-derived
1. "NiColor SaveBinary and NiPoint2 LoadBinary have no base call at
   all" — **CONFIRMED**: both bodies begin directly with stream
   transfers; neither calls any base function.
2. "Two load rows end with a stream-level epilogue call supplied by the
   caller" — **CONFIRMED as to the bodies at the keyed VAs**: 00ac00d0
   and 00945080 both end with call 0x82b620 (ecx=stream). Caveat: the
   00945080 body is bhkExtraData's, not NiCollisionObject's (whose true
   epilogue is the different helper 0x82b560).
3. "NiPSysMeshUpdateModifier assigns update_order = 6500 as a constant
   with no stream bytes, between base call and epilogue" —
   **CONFIRMED** from the binary: `mov dword [esi+0xC], 0x1964` sits
   between call 0xac5fa0 and call 0x82b620; no read touches that field.
   (The G001 ledger trace's third element, "stream.ReadUnsignedInteger()
   discarded", is the trace's wording for the 0x82b620 stream call,
   whose first step is a 4 B underlying read — position and count match
   the port's StreamCall.)
4. "NiFloatInterpController implemented with no own fields (base call
   only)" — **CONFIRMED in content, REJECTED in VA**: the true class
   body (008d1870) is exactly the inherited base call and nothing else;
   the body at the keyed VA 0061aa60 is unrelated game-side code.
5. "NiCollisionObject implemented with no own fields (base +
   epilogue)" — **shape CONFIRMED in the abstract, identities
   REJECTED**: the true body at 00a9f0c0 is also base + one stream call
   with no own fields, but base = 0x825ad0 and epilogue = 0x82b560,
   whereas the keyed VA's body uses base 0x845bc0 and epilogue 0x82b620.
6. "NiBSplineBasisData count is a signed i32 written via write_u32" —
   **CONFIRMED**: one 4 B write at this+8; the port's `as u32` cast
   preserves the signed value's bits exactly.
7. D1 (008cf0d0 ledger SaveBinary claim vs code's LoadBinary) —
   resolved in the 008cf0d0 section: the ledger's Save/Colour claim is
   wrong in both direction and class; the code's Load direction matches
   the true body at the VA, but its Colour class label is wrong and it
   duplicates slice 1.

## Seam judgements
- Base-class bodies as callbacks: NON-BLOCKING (T1-1 precedent). In
  every PASS body the base call is the FIRST operation and the port
  invokes its base callback first. This includes 008ccb60, whose base
  is the empty NiObject::SaveBinary stub 0x78c030 — canon still performs
  the call, and the port's BaseCall preserves it.
- Stream epilogue as a caller-supplied StreamCall: NON-BLOCKING for
  00ac00d0 (0x82b620's internal link-register logic belongs to the
  stream's own rows, exactly as in T1-1's sub-object seam reasoning).
  For the CollisionObject row the seam does NOT save the row, because
  the true epilogue is a different function (0x82b560) — that is an
  element mismatch, not a seam.
- BlendBool byte→bool: NON-BLOCKING. Canon reads one raw byte into the
  bool field; the port's read_u8()!=0 is the faithful Rust bool
  representation of that byte.
- NiLight colour sub-objects via [f32;3] arrays: NON-BLOCKING. Canon
  calls the 3×4 B load helper 0x823eb0 three times; the port's three
  read_float_array::<3> calls perform the identical 12 B reads in the
  identical order.

## Naming / address grep
- Decompiler identifiers FUN_ / DAT_ / Cls_ / GlobalObjectO2 in
  stream_load_save.rs at 884e1d7: **0 hits** (grep exit 1). PASS.
- LOAD_SAVE_SPECS `canon_va` metadata: still present as a data field,
  now **24 entries** (12 slice-1 + 12 slice-2). Slice-2 state: 9 of its
  12 stored VAs are the true bodies' VAs; 008cf0d0's entry carries the
  WRONG class_name ("NiBlendColorInterpolator" for the quaternion
  body); 0061aa60 and 00945080 store ledger keys that are not the
  named classes' bodies. (Slice 1's three mis-keyed values
  004af650/004af670/004afa50 also remain.) Report only, per brief — the
  planned cleanup is the coordinator's; it does not affect any PASS
  row's element match.

## Counts
- Rows audited: 12. **PASS: 9. NOT-PASS: 3** (008cf0d0 slice-2 entry,
  0061aa60, 00945080 — all three on real-exe VA/class identity, not on
  field-sequence content at the keyed VA).
- Finisher deviation claims re-derived: 7 items — 4 confirmed outright,
  1 confirmed with the bhkExtraData caveat (#2), 2 confirmed in content
  but rejected on VA identity (#4, #5); D1 resolved explicitly.
- Flip-ready list, grouped BY LEDGER (coordinator flips; this lane
  flips nothing):
  - **G001 (1):** 00ac00d0
  - **G060 (4):** 008baab0, 008ccb60, 008d0500 — plus **008cf0d0**,
    flip-ready ONLY on RA-LOADSAVE-T1-1's slice-1 proof + the applied
    ARB attribution annotation (credit slice 1's
    load_blend_quaternion_interpolator; slice 2's duplicate colour
    entry should be removed, not credited).
  - **G061 (0):** — 0061aa60 NOT flip-ready; recommend ledger repair
    toward the true VA 008d1870 (inherited NiSingleInterpController
    Load), whose content the port already matches.
  - **G067 (1):** 00849ce0 — 00945080 NOT flip-ready; recommend ledger
    repair: the keyed body is bhkExtraData::LoadBinary; the true
    NiCollisionObject::LoadBinary row belongs at 00a9f0c0 (base
    0x825ad0 + epilogue 0x82b560), whose abstract shape the port matches
    but whose concrete epilogue differs from the port's StreamCall
    target — a coordinator call whether that row needs its own RA
    after re-keying.
  - **G068 (4):** 00863fa0, 0083c460, 0083fa20, 00833ab0
  - Total flip-ready: **10 rows** (9 on slice-2 implementations +
    008cf0d0 on slice-1 proof). NOT flip-ready: 0061aa60, 00945080.
