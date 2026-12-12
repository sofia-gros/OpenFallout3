# S2-LOADSAVE-T4-IMPL — status

Lane: S2-LOADSAVE-T4-IMPL, OpenFallout3 STEP 2. Implement the 20 genuinely-remaining Load/SaveBinary rows from S2-RECONCILE-LOADSAVE-STATUS.md. Implementation only — NO ledger edits, NO flips. Local commit only, no push.
Module: crates/fo3_nif/src/stream_load_save.rs, worktree A:\Project\openfo3-s2-w13, branch port/s2-w13.
Scratch: ~/workspace/openfallout3/step2-scratch-loadsave-t4/
Stage: candidate table complete (BEFORE coding); binary evidence gathering next.

## Verified base
PC HEAD = a49578e43201b95019ff7e6eff5766e1c38c5037 (T3-3 commit), branch port/s2-w13, clean tree (git status --porcelain empty) — verified via PC SSH helper this lane. Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 confirmed.

## Candidate list — the 20 rows (authoritative list from S2-RECONCILE-LOADSAVE-STATUS.md)
Verdict = current ledger field-5, re-read in the reconciliation deliverable. Tree check = grep of stream_load_save.rs at a49578e (T3-3 tree copy) + blocks/*.rs existing read impls. No row is already 合格; none is already implemented element-exact in stream_load_save.rs.

### Census-10
| # | VA | Ledger:line | Verdict | Class / body | Existing impl check |
|---|---|---|---|---|---|
| 1 | 00863c60 | G067:58 | 関数がない未実装 | NiIntsExtraData LoadBinary (name per binary evidence, to confirm) | absent in stream_load_save.rs; no blocks impl |
| 2 | 008261a0 | G067:71 | 関数あるが中身が違う | NiAlphaProperty LoadBinary | absent in stream_load_save.rs; differing blocks/shader.rs:138 NiAlphaProperty::read |
| 3 | 008332a0 | G067:105 | 関数あるが中身が違う | NiDynamicEffect LoadBinary | absent; differing blocks/particles.rs:1029 NiDynamicEffect::read |
| 4 | 00838b60 | G067:240 | 関数がない未実装 | NiDefaultAVObjectPalette LoadBinary | absent; no blocks impl |
| 5 | 00825c70 | G068:88 | 関数がない未実装 | NiProperty LoadBinary | absent; no blocks impl |
| 6 | 00850400 | G069:276 | 関数あるが中身が違う | NiSkinInstance LoadBinary | absent; differing blocks/skin.rs NiSkinInstance::read |
| 7 | 00ac1e10 | G072:186 | 関数あるが中身が違う | NiPSysEmitter LoadBinary | absent (stream_load_save has NiPSysEmitterCtlr, a different class); differing blocks/particles.rs:351 NiPSysEmitterCore::read |
| 8 | 00ac5fa0 | G072:237 | 関数あるが中身が違う | NiPSysModifier LoadBinary | absent (has NiPSysModifierCtlr, different class); differing blocks/particles.rs:318 NiPSysModifier::read |
| 9 | 00aca9a0 | G072:289 | 関数あるが中身が違う | NiPSysGrowFadeModifier LoadBinary | absent; differing blocks/particles.rs NiPSysGrowFadeModifier::read |
| 10 | 00ac4240 | G073:19 | 関数あるが中身が違う | NiPSysSpawnModifier LoadBinary | absent; differing blocks/particles.rs NiPSysSpawnModifier::read |

### Missed-10 (census predicate missed; from the same deliverable)
| # | VA | Ledger:line | Verdict | Class / body | Existing impl check |
|---|---|---|---|---|---|
| 11 | 0083b830 | G067:232 | 関数がない未実装 | NiCamera LoadBinary | load absent; only NiCamera SaveBinary spec exists in stream_load_save.rs (line 403) |
| 12 | 00838c40 | G067:241 | 関数がない未実装 | NiDefaultAVObjectPalette SaveBinary | absent; no blocks impl |
| 13 | 00836950 | G067:265 | 関数あるが中身が違う | BSDismemberSkinInstance LoadBinary | absent; differing blocks/skin.rs:228 BSDismemberSkinInstance::read |
| 14 | 00836a10 | G067:266 | 関数がない未実装 | BSDismemberSkinInstance SaveBinary | absent; no save impl |
| 15 | 00851ce0 | G067:290 | 関数あるが中身が違う | BSSegmentedTriShape LoadBinary | absent; differing blocks/particles.rs:1280 BSSegmentedTriShape::read |
| 16 | 0083cc70 | G067:323 | 関数がない未実装 | NiAGDDataBlock LoadBinary (parameterised block load) | absent; no AGD impl anywhere |
| 17 | 0083d2f0 | G067:326 | 関数がない未実装 | NiAGDDataBlock LoadBinary (packed block load) | absent; no AGD impl anywhere |
| 18 | 0083d530 | G067:329 | 関数がない未実装 | NiAdditionalGeometryData LoadBinary | absent; block type not parsed at all |
| 19 | 0083d740 | G067:330 | 関数がない未実装 | NiAdditionalGeometryData SaveBinary | absent |
| 20 | 00855850 | G069:324 | 関数あるが中身が違う | NiTriBasedGeomData LoadBinary | absent as own row; differing composite blocks/geometry.rs NiTriShapeData/NiTriStripsData::read |

Decision for all 20: SELECT, subject to per-row binary proof; any row whose class identity/body cannot be fully proven from the exe will be EXCLUDED with the reason recorded here (never invented).

## Method
Per row: re-derive body from the real exe (capstone disassembly, scratch disas.py) with f3_decomp as drafting source only; binary arbitrates. Follow stream_load_save.rs spec-table shape (LOAD_SAVE_SPECS entries keyed (class_name, is_load), base bodies as callbacks, no canon-VA metadata, descriptive names only). Tests per row in family style, expected values derived from the exe. Baseline: fo3_nif 76/0 at a49578e.

## COMMIT (recorded immediately after committing, Improvement #19)
**d44fcfbb41560a1d6ac6d6c79a5691f3a7896b09** on port/s2-w13 (parent a49578e43201b95019ff7e6eff5766e1c38c5037, T3-3; tree clean after commit). Local only, no push. No ledger flips.
Rows implemented in this commit (20/20, no exclusions):
- Census-10: 00863c60 NiIntegersExtraData Load (G067:58), 008261a0 NiAlphaProperty Load (G067:71), 008332a0 NiDynamicEffect Load (G067:105), 00838b60 NiDefaultAVObjectPalette Load (G067:240), 00825c70 NiProperty Load (G068:88), 00850400 NiSkinInstance Load (G069:276), 00ac1e10 NiPSysEmitter Load (G072:186), 00ac5fa0 NiPSysModifier Load (G072:237), 00aca9a0 NiPSysGrowFadeModifier Load (G072:289), 00ac4240 NiPSysSpawnModifier Load (G073:19).
- Missed-10: 0083b830 NiCamera Load (G067:232), 00838c40 NiDefaultAVObjectPalette Save (G067:241), 00836950 BSDismemberSkinInstance Load (G067:265), 00836a10 BSDismemberSkinInstance Save (G067:266), 00851ce0 BSSegmentedTriShape Load (G067:290), 0083cc70 NiAGDDataBlock Save (G067:323), 0083d2f0 NiAGDDataBlock Load (G067:326), 0083d530 NiAdditionalGeometryData Load (G067:329), 0083d740 NiAdditionalGeometryData Save (G067:330), 00855850 NiTriBasedGeomData Load (G069:324).
Spec table 70 -> 90 entries. Diff: 1 file (crates/fo3_nif/src/stream_load_save.rs); blob-to-blob content diff verified locally = +1700/-4 (PC git's numstat reports 2391/695 — an xdiff block-matching artefact on the repetitive spec table; the committed blob 5844a367 was fetched and diffed byte-for-byte against both the parent blob and the tested VM file). File SHA-256 (CRLF working form) b110c7da73946f0e601e3ee48487117843692ea159468329f6806f35ac24f913.
Tests (VM, tree copy of the a49578e-equivalent base + edited file): flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, toolchain 1.99.1. **106 passed / 0 failed** (= baseline 76 + 30 new test functions); doc-tests 0/0; 0 warnings. Naming grep over the file: FUN_/DAT_/Cls_/canon VAs — zero matches.
PC process check immediately before committing: no cargo.exe / rustc.exe running. No PC builds run by this lane.

## Per-row binary evidence (real Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5; scratch dis_a–dis_d.txt; f3_decomp as drafting source, binary arbitrated)
- 00863c60: base extra-data call; read u32 size; if >0 allocate and read size x i32; else no array. 
- 008261a0: base = NiProperty load; version <0x0a000102: flags = stream property-flags & 0x3fff (no read), else read u16; then read u8 threshold.
- 008332a0: base NiAVObject; >=0x0a010066 read u8 enabled; <0x04010000 signed count + that many discarded u32 link values; >=0x0a00010e one discarded u32 read. (The three gates are mutually exclusive in effect: legacy versions never reach the other two.)
- 00838b60: base call; resolve scene; read u32 count; per entry read-stream-string + resolve, add only when both present.
- 00825c70: base NiObjectNET; <0x0a000102 read u16 into the stream's property-flags field (returned by the port), else nothing.
- 00850400: base NiObject; reset, gated reset (>=0x0a010065), reset, one discarded u32 read — decomp niskininstance.cpp agrees verbatim.
- 00ac1e10: base modifier; 6 floats; particle colour sub-object (4 floats, verified at its body: r,g,b,a in order); radius; >=0x0a030002 radius variation; y value; life-span variation.
- 00ac5fa0: base NiObject; name via fixed-string (<0x14010001) or string-table reader; read u32 update order; reset; read u8 active.
- 00aca9a0: base modifier; f32, u16, f32, u16; initial scale only when the stream version field at +4 (NOT the NIF version) is > 16 — port takes it as the stream_version parameter.
- 00ac4240: base modifier; u16, f32, u16, u16, f32 x4 in trace order.
- 0083b830: base NiAVObject; flags (<0x0a000102: stream AV-object flags supplied by caller, else read u16); 6 frustum floats; ortho (<0x0a000105: false, else read u8); 4 port floats; trailing float; reset; discarded u32; >=0x04010004 second discarded u32; [0x0a000107,0x0a00010f) third.
- 00838c40: base save; save-link scene; write u32 entry count; per entry (map order, caller-supplied) write string + save-link.
- 00836950: base = NiSkinInstance load; read u32 partition count; per partition (u8 flags, u8 bones, u16 vertices); combined flags = OR of flags bytes from 0.
- 00836a10: base = NiSkinInstance save; write u32 count; on a non-little-endian stream each 4-byte record is swapped (u16@+2 swap, then whole-record bswap) before the write and swapped back after — port computes the composed swap on the written value, caller records unmutated.
- 00851ce0: base NiTriShape load; read u32 count; per 20-byte segment: discarded u8, u32 first, u32 second, enabled byte = 0, derived = second, first zeroed when second == 0; active flag = 1 after the loop (also for count 0).
- 0083cc70: **binary arbitrates over the ledger trace: this is a SAVE body** (save stream at +0x250, write fn at +0xc), the parameterised block save that the AGD SaveBinary calls per present block. Writes u32 size; descriptors filtered by block index, stable-sorted by offset; groups split where offset > prev.offset + prev.stride x vertex-count; writes group count, group offsets (first written as 0), per group component count + sizes + component data (caller callback).
- 0083d2f0: read u32 size; old-format = pass_count < 0x40 (the caller — AGD load — passes its key-type field as this argument); allocate (callback); load-complete = 1; read u32 block count; read offsets array; per block: read component count + sizes, component data read of stride x pass_count (callback); finish call (callback).
- 0083d530: base NiObject (binary: the 0x825ad0 base, not NiObjectNET as the trace said); read u16 key type; read u32 key count; per key a key load (callback); read u32 block count; per block read u8 has-block, present blocks created + loaded via the packed block load (callback with block index).
- 0083d740: base save; write u16 key-type field; write u32 descriptor count; per descriptor a descriptor save (callback); write u32 block count; per block write u8 present, present blocks via the parameterised block save (callback with block index).
- 00855850: **binary arbitrates over the ledger trace: the body is base (NiGeometryData load) + ONE u16 read (triangle count)** — the trace had conflated the base class's own body into this row.

## Exclusions
None. All 20 rows were fully proven from the binary and implemented. Two ledger traces were corrected by the binary (0083cc70 Save-not-Load; 00855850 base+u16) — recorded above for the re-audit lane.
Stage: DONE.
