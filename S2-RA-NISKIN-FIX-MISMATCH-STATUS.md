# S2-RA-NISKIN-FIX-MISMATCH — Independent Re-Audit — COMPLETE

- Lane: S2-RA-NISKIN-FIX-MISMATCH (VM-side, read-only; no code/ledger changes)
- Target: commit 009356ed8652527de945f6ffc891f0ca11fee3a0 on port/s2-w29 (parent 2dbba22), fetched fresh via `git show` from A:\Project\openfo3-s2-w29 (HEAD on PC confirmed = 009356e…)
- Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane), capstone 5.0.7, PE sections mapped from the image itself
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-niskinfix/ (diff.txt, verify.py–verify6.py + outputs)

## Verdicts: PASS 3 / FAIL 1

### Row 1 — 00840280 skin_partition_shared_data: **PASS**
- Binary re-derived by this lane (full CRT scan for `push parent; push name; mov ecx,rec; call 0x7bb010`): record 0x108f468 name 0xe23198="NiDirectionalLight", parent 0x108f41c; ctor 0x7bb010 stores exactly [this]=name, [this+4]=parent, `ret 8` — an 8-byte, 2-field record, nothing else.
- Full parent chain re-derived from the CRT stubs (not taken from the lane): NiDirectionalLight(0x108f468) → NiLight(0x108f41c, "NiLight"@0xe22814) → NiDynamicEffect(0x108f380) → NiAVObject(0x108edc0) → NiObjectNET(0x108ec84) → NiObject(0x108ed88; its stub at 0xcffd80 pushes parent **0**, name 0xe20918="NiObject") = root. Exactly the chain the fix claims.
- Port: `RuntimeTypeRecord { name, parent }` — exactly two fields, nothing else; statics build the identical chain; `skin_partition_shared_data()` returns the directional-light record. Caller behaviour preserved: dereferencing the name field yields "NiDirectionalLight" (canon callers load [record+0]); the returned reference is a stable static address (address-identity aspect preserved).

### Row 2 — 0084dcb0 WeightedPairArray::set_size: **PASS** (with explicit UB judgement below)
- Binary re-traced (0x84dcb0): early-out on n==[this+4]; alloc n*8; copy loop bound is **[this+8] capacity ALONE** (`cmp eax,[esi+8]; jb`), no min; stores only [this]=ptr and [this+4]=n — **no store to [this+8] anywhere**.
- Port now matches BOTH elements: explicit stored `capacity` field returned by `buffer_capacity()`; loop is `for i in 0..old_capacity` (min removed); `set_size` never writes `capacity`.
- **UB judgement (explicit):** the disclosed guard (`i < fresh.len() && i < self.buffer.len()`) diverges from canon ONLY where canon's behaviour is out-of-bounds — old capacity > new_count makes canon write past the fresh n*8 allocation, and old capacity > actual source length makes canon read past the source buffer. Both are undefined behaviour in canon, covered by the owner's UB carve-out (2026-12-05). For every defined input (old_capacity ≤ new_count and ≤ source length) the copies, item_count update, and untouched capacity are identical to canon. The guard is therefore NOT a trace divergence on any defined input.

### Row 3 — 0083a420 rtti_name: **PASS**
- Binary: 0x83a420 = `mov eax, 0x108f40c; ret`. CRT scan: record 0x108f40c name 0xe225cc="NiCamera" (string re-read from .rdata this lane), parent 0x108edc0=NiAVObject → NiObjectNET → NiObject root (chain as Row 1).
- Port: `NiGeometry::rtti_name()` now returns `&'static RuntimeTypeRecord` = CAMERA_RUNTIME_TYPE ("NiCamera", parent NiAVObject chain) — the record, not a string, and not the NiGeometry record (the diff's test asserts pointer-inequality with GEOMETRY_RUNTIME_TYPE, whose name is "NiGeometry").

### Row 4 — 0084ba30 get_viewer_strings: **FAIL (MISMATCH — one element only: base extra-data entries)**
All of the following were re-verified byte-exactly against the exe by this lane and MATCH:
- Own four entries (binary 0x84ba30 re-disassembled): base call first; heading via "--- %s ---" (0xe235b0) → "--- NiGeometry ---"; "GeomData" (0xe23b34) via "%s = %p" (0xe23604) with the DATA pointer at [this+0xb8], emitted unconditionally (port: Rc pointer, 00000000 when none ✓); "shader" (0xe23b2c) via "%s = %s" (0xe23618) with "%s = NULL" (0xe2360c) fallback when the RTTI name pointer is null, gated on shader non-null (port: Some gate + empty-name→NULL ✓); "skin partitions" (0xe23b1c) via "%s = %u" (0xe235dc), gated on skin non-null AND [skin+0xc] non-null (port partition_count model ✓).
- Base composed output (canon chain 0x827590 → 0x825710 → 0x825b40 re-disassembled; every label/format string re-read): "--- NiObject ---", "this" (0xddc25c) via "%s = %p", "m_uiRefCount" (0xe20908) via "%s = %u", "--- NiObjectNET ---", "m_kName" (0xe20860) via "%s = %s"/NULL fallback, "--- NiAVObject ---", m_bAppCulled via "%s = true/false" (0xe235c8/0xe235bc), conditional AlwaysDraw (bit 11), m_localTranslate/m_worldTranslate via "%s = (%g,%g,%g)" (0xe20798), m_localRotate/m_worldRotate via "%s = ((%g,%g,%g),(%g,%g,%g),(%g,%g,%g))" (0xe2076c), m_fLocalScale/m_worldScale via "%s = %g" (0xe235fc), WorldBound via "%s = (%g, %g, %g) , %g" (0xe23830), SelUpdate (bit1), SelUpdateTransforms (bit2), SelUpdateRigid (bit4), SelUpdatePropControllers (bit3) — in canon's exact order (Rigid before PropControllers) — collision entry "m_spCollisionObject" via "%s = %p" when present, conditional "No Decals" (bit10) and "Fixed Bound" (bit13). The port's sequence matches element-for-element, including order and conditionality.
- New fields' trace roles verified: `ref_count` supplies the NiObject-level m_uiRefCount entry ([this+4] in canon); `world_bound` supplies the WorldBound entry (canon reads the bound at [edi+0x20], falling back to a zero-initialised global bound when null — the port's default zero bound is the equivalent).
- **Blocking element — extra-data entries:** canon's NiAVObject viewer (0x827590, at 0x82793c) iterates the extra-data list ([this+0x24], gated on [this+0x2c]) and appends one "%s = %p" entry per element — "{element's RTTI name} = {element pointer}" — positioned between SelUpdatePropControllers and the collision entry. The port appends nothing there; its `extra_data: Vec<i32>` carries no per-element name or identity.
- **Judgement (precise): this element BLOCKS this row's PASS.** Reasoning: (1) Under the project's 100% rule only a fully matching trace passes; this row's observable output is the composed Vec<String>, and for any object with ≥1 extra-data element the composed output provably differs — a proven divergence, not an unproven one. (2) Callee effects are in-scope for a row's verdict by this programme's own precedent: row 0084f370 passed only because its base call was proven a no-op, and row 00851500 is held for a base-ctor effect. (3) Waiving it here as "belonging to the extra-data rows" would drop a proven divergence from every ledger — the extra-data rows audit storage/access functions, not this viewer output; no other row's PASS would ever certify it. (4) Remediation ownership, however, IS the extra-data data model: once `extra_data` gains per-element name+pointer identity, this row can flip with no further viewer-code change. Until then: FAIL-MISMATCH, single named element above; every other element of the row is proven matching.

## Naming grep (whole diff)
PASS — no FUN_/DAT_/Cls_/GlobalObjectO2 and no canon VAs in any added code/comment/test line (grep over the full `git show` output; only flag literals/test values appear).

## Tripwire
CONFIRMED — diff adds exactly 7 `#[test]` functions (3 in skin_partition.rs: shared-data chain, set_size capacity, set_size no-op; 4 in geometry.rs: camera record chain, %g format, viewer sequence, conditional/NULL fallbacks), matching the pre-stated +7; impl record's reported fo3_gamebryo_core 4/0 → 11/0 is arithmetically consistent (this read-only lane did not re-run the suite; the count rests on the impl record's run + the diff's test census).

## Summary
00840280 PASS / 0084dcb0 PASS (guard = UB-only divergence, carve-out applies) / 0083a420 PASS / 0084ba30 FAIL (sole element: base extra-data entries; remediation = extra-data data model, not viewer code).
No ledger edits, no commits by this lane.
