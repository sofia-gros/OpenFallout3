# S2-RA-LOADSAVE-T3-2 — Independent Re-Audit Status

Lane: S2-RA-LOADSAVE-T3-2 (VM, READ-ONLY — no ledgers/code edited)
Scope: Load/SaveBinary Tier-3 slice 2, 8 rows
Impl: fae132c4eea37f88129a2f9c54bb71ec65d2eb80 @ A:\Project\openfo3-s2-w13 (port/s2-w13)
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 — VERIFIED matches expected.
Port file: VM copy SHA-256 2f84159a…590e == lane-recorded committed-file hash; PC tree clean at fae132c, diff +945/-3, 1 file.
Method: own capstone disassembly of all 8 bodies + item-load helper 0x8b17d0 (scratch ~/workspace/openfallout3/step2-scratch-ra-t3-2/).

## Verdicts
| VA | Row | Verdict |
|---|---|---|
| 00b46530 | BSOrderedNode Load | PASS |
| 008b19a0 | NiBlendInterpolator Load | **FAIL** — item priority gate missing (below) |
| 008b1ee0 | NiBlendInterpolator Save | PASS |
| 008b2e90 | NiBlendAccumTransformInterpolator Save | PASS |
| 008b3c60 | NiBlendAccumTransformInterpolator Load | **FAIL** — inherited from 008b19a0 (own accum elements exact) |
| 008b6310 | NiColorData Load | PASS |
| 008cd8b0 | NiBoolData Load | PASS |
| 008c3180 | NiPosData Load | PASS |

## FAIL element (008b19a0, inherited by 008b3c60)
Item-load helper 0x8b17d0 @ 008b1865: `cmp [stream+0xd8], 0x0a01006e; jae 0x8b18a1` — priority is a **u32 read + 0x80000000→0x80 conversion only when version < 0x0a01006e**; at >= 0x0a01006e it is a **single-byte read** into item+0xc. Port `load_blend_interp_item` takes no version and ALWAYS reads u32 (`priority_from_u32(stream.read_u32())`) → +3 bytes/item stream desync in the whole >= 0x0a010070 regime and the 0x0a01006e–0x0a01006f legacy regime. Lane's STATUS evidence misstates this element ("read priority as u32 with the same conversion", no gate). Tests don't catch it: modern-regime test (0x0a010070) fixture itself encodes the priority as u32 0x80000000 (self-consistent with the code, wrong vs binary); mid-regime test (0x0a01006f) uses array_size 0 (no items); accum-load test at 0x0a010070 repeats the u32 fixture. Legacy test (0x0a01006d < 0x6e) is correct for its regime.
Fix shape (for the implementing lane, not done here): pass stream_version into load_blend_interp_item; if >= 0x0a01006e read_u8, else priority_from_u32(read_u32); fix the two fixtures to 1-byte priority at >= 0x6e (modern total position 51 → 48; accum 183 → 180).

## Verified exact (binary vs port)
- BSOrderedNode: base call; bound LoadBinary on member +0xac; cmp version vs 23 (jbe) — read 1 byte into +0xbc only if > 23, else byte = 1. Port identical.
- Blend Load (all other elements): >= 0x70 flags byte + `and 0xfb` (~4); size via the shared 0x6e gate (u16 low-byte + discarded u16 below, byte at/above); alloc stride 0x18; modern: threshold BEFORE the 4 bytes/4 f32s, item loop, resolve → +0x18, flags&1 → no reads/resolve (port default-fill = state-equivalent); legacy: items FIRST, manager byte → flags bit0, threshold, only-highest byte → flags bit1, count/single (u16 pair < 0x6e else bytes), >= 0x6c resolve then single-time, high/next (i32 pair with INT_MIN→-128 < 0x6e else bytes). All match.
- Blend Save: base; flags byte; +0xd byte; threshold f32; flags&1 → return (canon also skips SaveLinkID — jne lands past it); else 4 bytes (+0xe/+0xf/+0x10/+0x11), 4 f32s (+0x20/+0x24/+0x28/+0x2c), item saves (stride 0x18), SaveLinkID on +0x18 last. Match.
- Accum Save: Blend Save call; loop count = byte +0xd; item = array(+0x50) + i*0x68; quat save +4, quat save +0x24, matrix save +0x44; quat save +0x30 last. Match.
- Accum Load (own elements): Blend Load call; alloc count*0x68 → +0x50; quat load +4, quat load +0x24, matrix load (9 f32) +0x44; quat load +0x30. Match.
- NiColorData: base; u32 count; if >0: u32 type UNCONDITIONAL; create table[type] (stream, count) → keys; set call (keys, count, type). NO fill call, NO size lookup in the body (size is setter-internal). Port matches via callback.
- NiBoolData: type local = 5 (STEPKEY) set before count read; u32 count; if >0: type read iff version >= 0x0a010068 (cmp [stream+0xd8], jb skip); size byte table[type] → +0x14; create → fill(keys, count, size) → set(keys, count, type). Port matches.
- NiPosData: base; u32 count; if >0: u32 type UNCONDITIONAL (no version cmp anywhere in body — independently confirmed); size/create/fill/set as Bool. Port matches.

## Callback seam — NON-BLOCKING, trace preserved exactly
All create/fill/size tables (0x1092640, 0x1092670, 0x1092040, 0x1091fbe, 0x1092610, 0x1091fe0, 0x1091fa6) verified BSS: .data RVA 0xB46000 raw size 0x126800, table section offsets 0x14bfbe–0x14c670 all exceed raw size → zero in file image, runtime-registered. They cannot be ported as data; the port's ONE caller-supplied key-group callback per class preserves the stream-visible trace exactly (count u32 read, NiBoolData's gated type read with default 5, NiColor/NiPos unconditional type read, key bytes consumed by the callback). Same standing precedent as base calls / link resolution / string readers (RA-T3-1). NiColor nuance: canon has create+set only; the callback returning (keys, size) is a superset modeling with identical stream trace.

## Other checks
- Spec table: count test updated 59 → 67, asserts len 67 + sort/dedup uniqueness of (class_name, is_load) — verified in committed test.
- Naming grep over the whole committed file: FUN_/DAT_/Cls_/GlobalObjectO2/canon_va — zero matches.
- Lane's two disclosed fixture corrections: TEST-side only, confirmed — current legacy fixture uses 0x0a01006d (>= 0x0a01006c resolve gate) and the mid-regime fixture order matches the binary (resolve+single-time before high/next); production code on those paths matches the binary.
- Minor observation (non-blocking): Blend Save / Accum Save split canon's single +0xd byte (written AND loop bound) into caller-supplied entry_count + items.len(); byte stream identical under consistent fields (module's field-struct pattern).

## Ledger-trace defects found (flag, not flip-blocking; binary is clear)
1. G060 008b19a0 trace: places "FOR: items" OUTSIDE the !(flags&1) block in the >= 0x0a010070 regime — binary skips item loads AND the resolve when flags&1 (jne → ret after threshold). Port implements it correctly; trace text wrong.
2. G060 008b19a0 trace: delegates the item body to "LoadInterpItem::LoadFromStream" without the item-internal version gate on the priority read (u32+conversion < 0x0a01006e, single byte >=) — incomplete by delegation; this is exactly the element the implementation got wrong.
3. G060 008b1ee0 trace: labels the written +0xd byte "entryCount (m_ucInterpCount)" — binary writes the +0xd array-size byte (interp count lives at +0xe); label imprecise, byte size/order right.
4. G007/G060/G061 traces for BSOrderedNode, NiBoolData, NiPosData, NiColorData: checked against binary — accurate (incl. NiBoolData STEPKEY default + 0x0a010068 gate, NiPosData unconditional type read).

Stage: DONE.
