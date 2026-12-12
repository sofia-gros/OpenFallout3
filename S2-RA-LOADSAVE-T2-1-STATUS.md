# S2-RA-LOADSAVE-T2-1 — independent element re-audit (VM only)

Scope: commit 268bfb6 (parent e8c437e), crates/fo3_nif/src/stream_load_save.rs, 8 rows (all G060).
Method: own capstone disassembly of real Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5, matches brief) at all 8 VAs + 008cab10; ledger-G060.tsv traces; port code from the lane's git-archive tar. Implementation tests NOT used as evidence. One tool result carrying this project's own disassembly output was flagged by an execution-risk check; noted here per owner pre-authorization (2026-11-26 / 2026-12-04) and the audit continued on the read text only — no code from it was run beyond the already-completed read-only disassembly.

## Diff scope / naming
- diff -rq of 268bfb6 tree vs e8c437e tree: ONLY stream_load_save.rs differs. PASS.
- Naming grep over the whole committed file (code+comments+tests): FUN_ / DAT_ / Cls_ / GlobalObjectO2 / canon_va / canon VA literals — zero matches. PASS.
- Spec table count in code: 38 entries. PASS.

## Per-row verdicts (exe-derived element sequence vs spec + body)

1. **008b18f0 InterpArrayItem Save — PASS.** Exe: FIRST op is stream vtable+0x30 link call with the item pointer at field +0x00; NO base call anywhere (D1 CONFIRMED). Then backing writes (stream+0x250, write fn +0xc): 4B @+0x04, 4B @+0x08, 1B @+0x0c, 4B @+0x10. Port spec [Link(controller_interpolator), Field weight, Field normalized_weight, Field priority, Field ease_spinner] with no BaseCall, body save_link → write f32, f32, write_u8, f32 — element-for-element match, padding bytes after priority correctly not written.
2. **008b7450 NiColorInterpolator Load — PASS (see D3).** Exe: base call 0x8b6c20 → colour sub-load 0x83faa0 on +0x0c (16B) → call 0x82b5d0 (stream DeserializeObject), result stored @+0x1c with release-old/addref-new smart-pointer assignment. Port: [BaseCall, SubObject(color_value)=[f32;4] read, Link(color_data)] with resolve callback returning the resolved index stored in color_data:u32 — op order, sizes and the resolve step match; refcounting is encapsulated in the caller-supplied resolve, consistent with the port's index representation.
3. **008b74e0 NiColorInterpolator Save — PASS.** Exe: base call 0xaad680 → colour sub-save 0x83fb40 on +0x0c → vtable+0x30 link call with pointer @+0x1c (last op). Port spec/body identical in order and position.
4. **008baaf0 NiBlendFloatInterpolator Save — PASS.** Exe: base call 0x8b1ee0 → one 4B backing write @+0x30. Port: base_save + write_float. Match.
5. **008cb030 NiBSplineCompTransformInterpolator Save — PASS.** Exe: direct call 0x8ca2c0 (NiBSplineTransformInterpolator Save chain) → one 0x18B backing write @+0x48. Port: chains save_bspline_transform_interpolator + write [f32;6] (=0x18). Match.
6. **008cb560 NiBSplineCompFloatInterpolator Save — PASS.** Exe: direct call 0x8cab10 → one 8B backing write @+0x24. Port: chains save_bspline_float_interpolator (the verified 008cab10 body) + write [f32;2]. Match.
7. **008cb7f0 NiBSplineCompColorInterpolator Load — PASS.** Exe: direct call 0x8cbc10 (NiBSplineColorInterpolator Load, Tier-2 row #9, supplied as base callback) → one 8B underlying read @+0x34 (load-side stream at +0x24c, read fn +0x8). Port: base_load callback + read [f32;2]. Match.
8. **008cbb80 NiBSplineColorInterpolator Save — PASS.** Exe: base call 0x8d1d80 (same spline-base save target as 008cab10's base — consistent) → colour sub-save 0x83fb40 @+0x1c (16B) → one 4B backing write @+0x2c. Port: [BaseCall, SubObject(color_value), Field(key_index)] with write_u32(key_index as u32), key_index:i32 signed with -1 = none documented. Match (ledger's "handle" is canon m_iKey).

## Explicit verdicts
- **D1 (008b18f0): CONFIRMED from exe** — no base call; the link-ID call (vtable+0x30) is the first and only stream-level call before the field writes. Port models it exactly.
- **D2 (008cab10): CONFIRMED from exe** — ledger titles the row as a Load-side name (LoadFloatInterpolator, with Load calls in its trace), but the real body is SaveBinary: base save call 0x8d1d80, then backing-stream WRITES of 4B @+0x1c (float value) and 4B @+0x20 (handle). Correct disposition: the implementation lane's approach is right — body implemented as helper `save_bspline_float_interpolator` (base + write f32 + write u32 handle, element-exact vs exe), NO spec entry, row NOT claimed/flipped by this slice. The ledger row's title/trace need coordinator repair (it is a Save row mislabelled as Load); 008cab10 itself must not flip on this commit.
- **D3 (008b7450): stream-level implementation is the correct body for this row.** The ledger's port note points at blocks/particles.rs NiColorInterpolator::read (raw i32 block index) — that is a different representation in the block-parser layer, not this function's body. The canon LoadBinary lives at stream level, and the new stream_load_save.rs body matches it element-for-element. Flip credit for G060 008b7450 belongs to the stream-level implementation; the particles.rs raw-index divergence is a separate block-layer matter, not covered by (and not blocking) this row's flip.
- **StreamOp::Link variant: faithful.** Used in exactly 3 spec rows, each verified against the exe: (a) InterpArrayItem Save — save-side link-ID of the controller-interpolator pointer, first op; (b) NiColorInterpolator Load — load-side resolve (DeserializeObject) whose result is stored, last op; (c) NiColorInterpolator Save — save-side link-ID of the colour-data pointer, last op. Direction (record-on-save / resolve-on-load), operand field, and position all match canon in each row.

## Flip-ready list (grouped by ledger)
- **G060 — flip-ready (8):** 008b18f0, 008b7450, 008b74e0, 008baaf0, 008cb030, 008cb560, 008cb7f0, 008cbb80 — all PASS on every element.
- **Not flip-ready / not claimed:** 008cab10 (mis-titled ledger row; body verified as Save and present only as an unclaimed chaining helper — coordinator to repair the ledger title/trace first).

No ledger edits, no code edits, no PC builds/tests performed by this lane.
