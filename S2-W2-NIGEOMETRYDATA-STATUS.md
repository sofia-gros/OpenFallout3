# S2-W2-NIGEOMETRYDATA status — COMPLETE

Lane: S2-W2-NIGEOMETRYDATA. Worktree A:\Project\openfo3-s2-w28 (port/s2-w28).
Commit: 353ce70 (local only, no push), tree clean. Base 2413b32 verified before start.

## Delivered
- crates/fo3_gamebryo_core/src/geometry_data.rs (new): NiGeometryData runtime + AdditionalGeometryData + DataStreamView + NiBinaryStream/ViewerStrings support types.
  nigeometrydata.cpp: all 29 missing rows (ledger-G067): RTTI name, GetVertexCount, EnsureNormals, NBT-method realloc, Create (bound-computing + raw shell variant), AGD HasSlot, CompareVertices, RegisterStreamables, GetSizeInBytes, GetBound, SetDataConsistency, SetDirtyFlags, IsGeometryDataStreamable, pending-unpack flush, GetBounds/StreamOut/KeyAndMode stream-binding resolutions, LinkObject (version gate 0x0A030007), IsEqual (incl. the original's asymmetric color/texture presence guard, kept verbatim from decomp), two stream writers, both ctors (global id counter, dirty mask 0x8fff), index quicksort (pivot from ledger-G345 MedianOfThree trace 008315d0), SaveBinary, BuildIndexMappings, GetViewerStrings, AGD indexed release (0083c970).
- crates/fo3_gamebryo_core/src/texturing_property.rs (new): NiTexturingProperty + TextureMap family.
  nitexturingproperty.cpp: all 35 missing rows (ledger-G069): RTTI name, global object accessor, clamp/filter string builders, name lookup over the 10 map names, Map default + value ctors (flag packing formula verbatim), Map equivalence + Bump/Shader/Parallax equality trio, ParallaxMap ctor (offset 0.5), property ctor with base map (9 slots, flags 0xf00f scan, modulate forced), SetDecalMap (slot = index+8, count bits 4-11), CreateTexturingProperty, LinkObject (incl. pre-0x14020005 slot 6/7 -> 8/9 remap and >=0x05000011 shader link), ApplyTextures, property Equals (slot 5 bump / slot 7 parallax dispatch), InitializePoint3 names + default property, Map scalar-destroy fn, LoadBinary (all version gates), SaveBinary (property + Map + ShaderMap), BumpMap load, ParallaxMap load, triple-array equality, fixed value 3, empty stream result 0, skin-graph link gate, property scalar-destroy fn.
- crates/fo3_gamebryo_core/src/lib.rs: +2 module declarations only.
- Modernization rows (3 geometry + 6 texturing) NOT implemented, per rule.

## Canon citations
- f3_decomp nigeometrydata_decls.h: field layout +0x8..+0x3C, CONSISTENCY_MASK 28672, NBT_METHOD_MASK 61440, TEXTURE_SET_MASK 1.
- f3_decomp nigeometrydata.cpp: Create 0x00a66b30 body, CompareFloats, IsEqual 0x00a67840 body (asymmetric guard confirmed in source), value ctor 0x00a67b20, quicksort 0x00a67dd0.
- f3_decomp console/nibound_console.cpp: ComputeBoundingSphere 0x00a7ee30 (AABB midpoint + sqrt of max distance squared).
- audit ledger-G345 trace 008315d0: MedianOfThree selection logic.
- f3_decomp nitexturingproperty_decls.h: Map flag packing (clamp <<12 mask 0x3000, filter <<8 mask 0x0f00, index mask 0xff), ApplyMode, UpdateMultiTexture, BumpMap/ParallaxMap/ShaderMap shapes, property size 0x30.

## Modelled / unproven (for the re-audit lane)
- No NiStream runtime exists in the port: NiBinaryStream/LinkStream are in-module models; SerializeValue byte widths follow port NIF convention (bool = 1 byte). Call ORDER and version gates follow the traces exactly.
- AGD FUN_00a72590 size query: modelled as the indexed value's stored byte size. DataStreamEntry::query returns the entry's stored (ptr, count, stride) for any mode; canon mode selects among channels not distinguishable from the traces.
- Viewer-strings text formatting (both files) is structural (names/order/counts from traces); exact NiViewerStringsArray string formats live in another canon unit.
- NiProperty base steps (RegisterStreamables base result, Apply base result, IsEqual base = name compare) are modelled fields/comparisons.
- FUN_00a69b40 tail call of SetDecalMap modelled as UpdateMultiTexture. ShaderMap LoadBinary modelled as base Map load + id read (ledger row 008359f0's six-read shape matches the BumpMap load instead; both bump rows implemented as one load_bump_binary).
- FUN_00a6a000 (RET 3) and FUN_00e7cd40 (RET 0): bodies exact; descriptive names are best-effort (texturing_property_fixed_value / empty_stream_result).
- 0053a1a0 / 00834f70 scalar-destroy rows: implemented as explicit destroy functions (Rust Drop does the work); classified missing (not modernization) in the ledger, hence included.
- No builds/tests run in this lane (rule); commit is in the coordinator verification queue. First compile may surface minor Rust errors (no local toolchain in the lane).
