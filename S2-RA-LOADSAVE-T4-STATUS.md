# S2-RA-LOADSAVE-T4 — Independent re-audit (READ-ONLY) — COMPLETE

## Verdict: PASS 17 / FAIL 3

FAIL rows share one defect: canon's trailing call to the stream helper
0x82b620 (NiStream LoadObjectSizeTable: reads a u32 count, appends it to
the +0x264 array, then calls 0x82b560 that many times — each reading
another u32 link) is modelled as a single in-body `read_u32` discard
(spec op Field/ConditionalField "discarded_value") instead of the
family's StreamCall callback. RA-verified family convention
(S2-RA-LOADSAVE-T1-2, rows 00ac00d0/00945080): a 0x82b620 call =
StreamCall, zero in-body bytes. Port consumption diverges from canon
whenever the count > 0.

- FAIL 008332a0 NiDynamicEffect Load (G067:105) — gate ≥0x0a00010e tail.
- FAIL 00850400 NiSkinInstance Load (G069:276) — final element.
- FAIL 0083b830 NiCamera Load (G067:232) — all three tails
  (unconditional, ≥0x04010004, [0x0a000107,0x0a00010f)).

All other elements of those three rows verified PASS-grade (see below).

## PASS rows (17)
00863c60 NiIntegersExtraData Load G067:58 · 008261a0 NiAlphaProperty
Load G067:71 · 00838b60 NiDefaultAVObjectPalette Load G067:240 ·
00825c70 NiProperty Load G068:88 · 00ac1e10 NiPSysEmitter Load G072:186 ·
00ac5fa0 NiPSysModifier Load G072:237 · 00aca9a0 NiPSysGrowFadeModifier
Load G072:289 · 00ac4240 NiPSysSpawnModifier Load G073:19 · 00838c40
NiDefaultAVObjectPalette Save G067:241 · 00836950 BSDismemberSkinInstance
Load G067:265 · 00836a10 BSDismemberSkinInstance Save G067:266 ·
00851ce0 BSSegmentedTriShape Load G067:290 · 0083cc70 NiAGDDataBlock
Save G067:323 · 0083d2f0 NiAGDDataBlock Load G067:326 · 0083d530
NiAdditionalGeometryData Load G067:329 · 0083d740
NiAdditionalGeometryData Save G067:330 · 00855850 NiTriBasedGeomData
Load G069:324.

## Arbitration claims — both VERIFIED from the bytes
(a) 0083cc70 is a SaveBinary: stream arg's save stream at +0x250, write
fn at +0xc, first write = u32 size at this+4, ret 0x14; called per
present block by NiAdditionalGeometryData::SaveBinary (0083d740).
Spec key is_load=false correct.
(b) 00855850 = base NiGeometryData load (0x8321d0, RTTI vtable
00e21724 slot +0x4c) + exactly one u16 read at this+0x40 (~15 insns
total). Ledger trace conflation confirmed.

## Modelling notes — both VERIFIED
GrowFade (00aca9a0): gate is `cmp dword [stream+4], 0x10; jbe` at
00acaa42 — the stream's +4 field, NOT the +0xd8 NIF version; the port's
parameter is that field, compare >16. Correct.
NiDynamicEffect (008332a0): gates are mutually exclusive in effect —
the <0x04010000 legacy loop's range excludes both the ≥0x0a010066
enabled read and the ≥0x0a00010e tail. Correct as modelled.

## Method / identity proofs
- Exe MD5 cca1519163124089e768cfe336c416a5 verified.
- Code fetched via PC SSH helper `git show` from openfo3-s2-w13;
  committed blob SHA-1 recomputed = 5844a36715c802b374eeae583a2816220269b59f
  (matches lane's 5844a367…). Parent blob f6a827b6….
- Diff parent→commit independently: +1700/−4; only removals are the
  old 70-count spec-test lines. No pre-existing entry altered.
  90 entries; (class_name,is_load) uniqueness asserted by updated test.
- All 20 bodies disassembled in full (capstone, scratch dis1–dis4.txt);
  helpers 0x82b560/0x82b620/0x82b5d0/0x83faa0 also disassembled.
- RTTI identities (own vtfind.py, slot +0x4c load / +0x58 save):
  NiIntegersExtraData, NiAlphaProperty, NiDynamicEffect,
  NiDefaultAVObjectPalette (load+save), NiSkinInstance, NiPSysEmitter,
  NiPSysModifier, NiPSysGrowFadeModifier, NiPSysSpawnModifier, NiCamera,
  BSDismemberSkinInstance (load+save), BSSegmentedTriShape,
  NiAdditionalGeometryData (load+save), NiTriBasedGeomData — all match
  spec class names. NiProperty (00825c70) has no vtable slot; identity
  proven as the direct base call inside RTTI-verified NiAlphaProperty's
  body + decomp NiProperty::LoadBinary content match. Bases verified:
  0x845bc0 NiExtraData, 0x826d00 NiAVObject, 0x824d10 NiObjectNET,
  0x825ad0 NiObject, 0x863100 NiTriShape, 0x8321d0 NiGeometryData,
  0x8cbd30→0x78c030 empty NiObject save, 0xc22010→0x825ad0.

## Notable per-row confirmations
- Dismember Save endian path: port's composed swap byte-exact vs
  canon's u16-swap-then-bswap pre-write / bswap-then-u16-swap restore.
- AGD Save grouping: canon compares each descriptor against the
  GROUP-START descriptor's offset+stride×count (edx updated only on a
  new group) — the port does exactly this; stable ascending sort,
  first group offset written as 0.
- AGD Load: old_format = u16 arg < 0x40; load_complete set after the
  allocate callback, before the block-count read — port order matches.
- Camera gate nesting in the port is equivalent (the
  [0x0a000107,0x0a00010f) range is entirely ≥0x04010004).

## Item 4 — blocks/*.rs coexistence (NON-BLOCKING, divergences named)
The commit touches only stream_load_save.rs; the older nif.xml
format-layer reads in blocks/*.rs (dispatched by file.rs for every
class — the same coexistence holds for all 70 previously flipped rows)
remain. Element comparison vs canon LoadBinary:
- Divergent: NiAlphaProperty (shader.rs — no version gate, NiProperty
  base step folded); NiDynamicEffect (particles.rs — flattened
  switch+count+refs layout, no gates); NiSkinInstance (skin.rs — no
  ≥0x0a010065 partition gate; byte sequence agrees in the modern
  regime); BSDismemberSkinInstance (skin.rs — record split as 2×u16
  vs canon u8/u8/u16, no combined-flags OR; byte consumption agrees);
  NiPSysGrowFadeModifier (particles.rs — base_scale read ungated;
  agrees when the +4 field >16, i.e. the FO3 regime);
  BSSegmentedTriShape (particles.rs — byte consumption agrees, but
  canon's first-zeroing, derived=second and active-flag semantics are
  absent).
- Agreeing (modern/FO3 regime, element-for-element): NiPSysModifier,
  NiPSysEmitterCore, NiPSysSpawnModifier reads.
- NiTriBasedGeomData: no same-body blocks implementation exists.
Judged NON-BLOCKING: stream_load_save.rs is the ledger-credited canon
layer; removing/rewriting the format parsers was outside this commit's
single-file scope. Flagged for the coordinator.

## Seams (NON-BLOCKING, named)
- AGD Save with an empty filtered descriptor list: canon's per-group
  component-count step reads an uninitialised group-start sentinel
  (stack garbage — no defined trace); the port deterministically
  writes one empty group (count 1, offset 0, 0 components). Present
  blocks in real files carry descriptors.
- AGD Load's component-data callback receives the byte total only;
  the destination offset (block_offsets[i]) is returned to the caller
  in the fields, consistent with family callback style.
- NiAdditionalGeometryData Save doc comment says "object-net base";
  the canon base (0x78c030) is the empty NiObject save. Cosmetic only;
  the callback composition is correct.

## Tests
30 new test functions counted. Fixtures are hand-built byte layouts
with both sides of every gate (0x0a000101/102, 0x0a010064/65,
0x0a030001/2, 0x14010000/1, GrowFade 16/17, dismember BE composed
swap, AGD grouping). The disclosed NiDynamicEffect fixture fix is
confirmed: the modern fixture now asserts enabled + tail read and the
legacy fixtures assert the link list / negative-count skip — canon
for the first two gates. However the camera/skin/dynamic-effect
fixtures' position assertions (59 / 4 / 5) encode the FAILed
0x82b620-as-single-read model and will need rework with the fix.
Naming grep over the commit diff: no FUN_/DAT_/Cls_/GlobalObjectO2,
no canon VAs.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-loadsave-t4/
(dis1–dis4.txt, vtfind.py, sls_t4.rs, sls_parent.rs, full.diff,
added.txt, blocks/).
