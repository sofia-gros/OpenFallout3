# S2-RA-LOADSAVE-T1-3 — status (COMPLETE)

Lane: independent element re-audit (VM) of Load/SaveBinary Tier-1 slice 3
(7 rows), implementation commit ecc88e82b7911aa9c08fef95c1bc798731f59a83
on port/s2-w13, file crates/fo3_nif/src/stream_load_save.rs.
No PC builds/tests run. No ledger flips.

## Method / provenance
- Code obtained INDEPENDENTLY: PC `git archive` of ecc88e8 from
  A:\Project\openfo3-s2-w13 (HEAD verified = ecc88e8, branch port/s2-w13,
  clean) → A:\tmp\s2ra-t1-3-ecc88e8.tar → scp (inline quoted options) →
  SHA-256 verified on VM BEFORE extracting:
  PC hash = VM hash = 8e5b3f2a7fea4a038bedd0837df2135c0dd722dc8c3e89aaf058076b006906fa.
  Extracted tree at s2-ra-loadsave-t1-3-scratch/tree (file = 1387 lines,
  31 spec rows).
- Evidence basis: REAL exe ~/workspace/openfallout3/playercam-work/
  Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified this lane).
  Every row re-disassembled from the binary (capstone); class identity
  proven via RTTI TD→COL→vtable Load slot (+0x4c); helper bodies
  re-derived (0x823d00, 0x823eb0, 0x82b560, and every base target).
- Scratch: ~/workspace/openfallout3/s2-ra-loadsave-t1-3-scratch/
  (disasm.py, vtfind.py, xrefs.py, disasm-main.txt, disasm-helpers*.txt,
  vtfind.txt, diff-884e1d7-ecc88e8.txt, tar + tree).

## Helper identities (re-derived from the binary this lane)
- 0x823d00 = 3×3 loop of 4 B underlying reads = 9 floats (matrix load).
- 0x823eb0 = 3 sequential 4 B underlying reads at +0/+4/+8 (point-3 load).
- 0x82b560 = ResetStreamState epilogue: one 4 B underlying read, appends
  the value to the stream array at +0x254 (ecx = stream).
- Base targets, all RTTI Load-slot verified: 0xac1e10 =
  NiPSysEmitter::LoadBinary (vtable 00e8cb0c); 0xad20a0 =
  NiPSysCollider::LoadBinary (vtable 00e8f8bc); 0xac5fa0 =
  NiPSysModifier::LoadBinary (vtable 00e8d1d4); 0x845bc0 =
  NiExtraData::LoadBinary (vtable 00e23324).

## Per-row verdicts
| VA | Ledger | Verdict | Binary evidence (real exe) vs port |
|----|--------|---------|-------------------------------------|
| 008515e0 | G069 | PASS | NiTransform is non-polymorphic: ZERO pointer refs to 008515e0 in the whole exe (no vtable exists); direct code callers at 0x850fbf / 0x851123 only. Body: call 0x823d00 (this, 9×4 B at +0x00..+0x24) FIRST, call 0x823eb0 at this+0x24 (3×4 B), one 4 B underlying read at this+0x30, ret 4. NO base call, NO epilogue. Port: SubObject orientation [f32;9], SubObject translation [f32;3], Field scale; `load_transform` reads exactly that sequence (52 B total). Ledger trace (orientation >> translation >> Read(&scale)) matches element-for-element. D1 CONFIRMED. |
| 00ac6210 | G073 | PASS | RTTI: TD NiPSysVolumeEmitter, COL 00eeea88, vtable 00e8d294, Load slot = 00ac6210. Body: call 0xac1e10 (NiPSysEmitter base) FIRST; mov ecx,stream; call 0x82b560; ret 4. No own fields. Port: BaseCall + StreamCall, `load_psys_volume_emitter` = base then epilogue. Exact. |
| 00abf740 | G072 | PASS | RTTI: TD NiPSysCylinderEmitter, COL 00eee654, vtable 00e8c544, Load slot = 00abf740. Body: DIRECT call 0xac6210 (this slice's VolumeEmitter row — not a virtual call) FIRST; 4 B read at this+0x58; 4 B read at this+0x5c. Port chains `load_psys_volume_emitter` (inheriting its base+epilogue), then cylinder_radius, cylinder_height. Exact. D4 CONFIRMED. |
| 00abfea0 | G072 | PASS | RTTI: TD NiPSysBoxEmitter, COL 00eee714, vtable 00e8c6bc, Load slot = 00abfea0. Body: DIRECT call 0xac6210 FIRST; 4 B reads at this+0x58, +0x5c, +0x60 in order. Port chains volume emitter, then width, height, depth. Exact. D4 CONFIRMED. |
| 00ac9be0 | G072 | PASS | RTTI: TD NiPSysPlanarCollider, COL 00eeee00, vtable 00e8da34, Load slot = 00ac9be0. Body: call 0xad20a0 (NiPSysCollider base) FIRST; call 0x82b560 — **epilogue BETWEEN base and fields**; 4 B read at +0x30; 4 B read at +0x34; call 0x823eb0 at +0x38; call 0x823eb0 at +0x44. Port: BaseCall, StreamCall, origin_x, origin_z, first_vector [f32;3], second_plane_vector [f32;3] — exact order/offsets. D2 CONFIRMED, including that the two vectors go through the point-3 loader 0x823eb0 (12 B each), not a colour loader. (The base body 0xad20a0 internally ends with its own 0x82b560 calls — inside the base callback, not row elements; seam precedent slices 1–2.) |
| 00acc8e0 | G072 | PASS | RTTI: TD NiPSysDragModifier, COL 00eef680, vtable 00e8ed6c, Load slot = 00acc8e0. Body: call 0xac5fa0 (NiPSysModifier base) FIRST; call 0x82b560 — **epilogue between base and fields**; call 0x823eb0 at +0x1c; 4 B reads at +0x28, +0x2c, +0x30. Port: BaseCall, StreamCall, drag_direction [f32;3], drag_strength, first_light_parameter, second_light_parameter. Exact. D3 CONFIRMED. |
| 00abbc00 | G349 | PASS on elements (implemented body vs real body); row NOT flip-ready as ledgered — see D5 section | Body at 00abbc00: call 0x8d0e00 FIRST; mov ecx,stream; call 0x82b560; ret 4. No own fields. Port `load_psys_emitter_ctlr`: BaseCall + StreamCall, no fields — element-for-element identical to the REAL body. |

## D5 (00abbc00) — independent re-derivation
- Real body (this lane, from the exe): `call 0x8d0e00` → `call 0x82b560`
  (ResetStreamState, ecx=stream) → ret 4. Nothing else.
- The called base 0x8d0e00 re-derived: call 0x8b2710
  (NiSingleInterpController::LoadBinary) FIRST, then a version-gated
  (stream version vs 0x14010001) string load at this+0x38 via
  0x82bf90 / 0x82bee0. A controller-family base — NOT NiExtraData.
- G349 ledger trace (NiExtraData::LoadBinary base +
  stream.ReadUnsignedInteger()) matches NO element of the real body:
  (1) the base is 0x8d0e00, whereas NiExtraData::LoadBinary is 0x845bc0
  (RTTI vtable 00e23324 Load slot, re-verified this lane) — different
  function, different content; (2) the second element is
  ResetStreamState 0x82b560 (link-register append at stream+0x254),
  not a bare ReadUnsignedInteger field read. **D5 mismap CONFIRMED.**
- Class identity at the VA: 00abbc00 is the Load slot (+0x4c) of
  exactly ONE vtable — NiPSysEmitterCtlr (COL 00eee46c, vtable
  00e8c224; its Save slot +0x58 = 00abbc50). A whole-binary pointer
  scan finds exactly ONE reference to 00abbc00 (that slot), plus one
  code caller at 0xab512b inside 00ab5120, whose body calls 00abbc00
  as its first/base call — corroborating the record's ledger-S021
  note (BSPSysMultiTargetEmitterCtlr records it as its base).
- **Correction to the implementation record's RTTI claim:** the record
  states 00abbc00 is the Load slot of THREE vtables (NiPSysEmitterCtlr
  00e8c224, NiExtraDataController 00e313e4, NiPSysModifierCtlr
  00e8d364), "ICF-shared across three vtables". The binary says
  otherwise: vtable 00e313e4 Load slot = **0x8d0e00** and vtable
  00e8d364 Load slot = **0x8d0e00** (both read directly this lane).
  The sharing is one level down — 0x8d0e00, the base that 00abbc00
  calls, is the shared Load slot of NiExtraDataController and
  NiPSysModifierCtlr; 00abbc00 itself sits in NiPSysEmitterCtlr's
  vtable alone. This does not change the element verdict (the
  implemented sequence is the real sequence), but the arbitration
  lane should not rely on the three-vtable framing.
- Element verdict: **PASS** — implemented body == real body at
  00abbc00, element for element (BaseCall to the 0x8d0e00 controller
  base, then StreamCall epilogue, no own fields).
- Flip-ready: **NO.** The G349 row as ledgered names a staging class
  (FUN_00cc1970, blk_00cc0000_o2.cpp) with a trace that matches no
  element of the real body; flipping it would credit the wrong
  attribution. The implementation is filed under the RTTI-true name
  NiPSysEmitterCtlr. If the coordinator's arbitration lane
  re-attributes / re-keys the row to NiPSysEmitterCtlr::LoadBinary at
  00abbc00, the implementation satisfies it element-for-element and
  would be flip-ready under that corrected attribution. Attribution
  and trace supersession are the arbitration lane's call, per brief.

## Finisher deviation claims — independently re-derived
- D1 (NiTransform: no base call; 9-float matrix + 3-float point +
  scale): CONFIRMED from the binary (see row 1).
- D2 (PlanarCollider epilogue between base and fields; vectors via
  point-3 loader): CONFIRMED.
- D3 (DragModifier same epilogue placement): CONFIRMED.
- D4 (Cylinder/Box chain DIRECTLY through 0xac6210; offsets
  +0x58/+0x5c and +0x58/+0x5c/+0x60): CONFIRMED.
- D5 (G349 trace mismap): CONFIRMED as a mismap; the record's
  three-vtable ICF framing is corrected above (sharing is at the
  0x8d0e00 base, not at 00abbc00).

## Naming grep / 008cf0d0 confinement
- Decompiler identifiers FUN_ / DAT_ / Cls_ / GlobalObjectO2 in
  stream_load_save.rs at ecc88e8: **0 hits** (grep exit 1). PASS.
- Diff 884e1d7 → ecc88e8 (obtained from PC git directly): exactly ONE
  file changed (crates/fo3_nif/src/stream_load_save.rs, +352/−10).
  Contents: header doc-comment rewrite (now lists NiTransform among
  the no-base rows and the after-base epilogue placement), the 7 new
  spec entries, the 7 new load functions + field structs, 7 new tests,
  and the spec-test extension the record describes (24→31 rows; the
  "starts with BaseCall" filter extended to exclude NiTransform).
  The string 008cf0d0 / blend_color appears NOWHERE in the diff; the
  single 008cf0d0 spec entry in the file (line 166, slice 2's) is
  byte-untouched by this slice. CONFIRMED confined.

## Seam judgements
- Base bodies as caller-supplied callbacks, epilogue as caller-supplied
  StreamCall: NON-BLOCKING (slices 1–2 precedent). In every PASS row
  the port invokes base first and the epilogue in exactly the exe
  position (including the two between-base-and-fields placements).
- Cylinder/Box chaining through `load_psys_volume_emitter`:
  NON-BLOCKING and in fact the faithful shape — the exe calls
  0xac6210 directly, and 0xac6210's own sequence (emitter base +
  epilogue) is reproduced by the chained function with the caller's
  callbacks passed through.
- NiTransform [f32;9]/[f32;3] arrays via sequential read_float:
  NON-BLOCKING — identical byte consumption/order to 0x823d00 /
  0x823eb0 (verified against both helper bodies).

## Counts
- Rows audited: 7. **PASS: 7** on element sequence vs the real exe
  (6 unconditionally + 00abbc00 on elements with attribution flagged).
  NOT-PASS: 0.
- Flip-ready list, grouped BY LEDGER (coordinator flips; this lane
  flips nothing):
  - **G069 (1):** 008515e0
  - **G072 (4):** 00abf740, 00abfea0, 00ac9be0, 00acc8e0
  - **G073 (1):** 00ac6210
  - **G349 (0):** — 00abbc00 NOT flip-ready as ledgered (D5: trace
    matches no element of the real body; implementation is element-
    PASS under the RTTI-true NiPSysEmitterCtlr attribution and
    becomes flip-ready only under the arbitration lane's corrected
    attribution).
  - Total flip-ready: **6 rows**.
