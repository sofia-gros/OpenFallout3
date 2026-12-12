# S2-RA-GEN-S001-SL4 — Independent element re-audit (SL-4 cast-compare, 17 rows)

Lane: S2-RA-GEN-S001-SL4 | VM-side, read-only | 2026-12-05 17:41 JST
Target commit: 93d81b4520641c250ee3bb93d22d1270db415df1 (parent b90c0b1) on A:\Project\openfo3-s2-w27 — verified via PC `git log`/`git show --stat`: 1 file changed, 391 insertions, crates/fo3_gamebryo_core/src/extra_data.rs. Diff extracted via PC `git show` (429-line output, 391 added lines extracted to scratch `added.rs`).
Binary: Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 ✓ (VM copy, re-hashed this lane).
Method: my own capstone disassembly of every row + both exclusion helpers + BASECMP + the 0x914770 sub-compare (scratch: `step2-scratch-ra-gen-s001-sl4/disasm.py`, `pe.py`, `disasm_full.txt`, `helpers_full.txt`, `analyze_rows.txt`, `rtti_names.txt`, `ctor_trace*.txt`). Ledger traces / PAIRS analysis used only as a cross-check, never as the basis.
Note on brief paths: the analysis file on disk is `S2-GEN-S001-PAIRS-ANALYSIS-STATUS.md` (brief dropped the `GEN-` infix); its SL-4 section agrees with the IMPL status on all parameters.

## Headline verdict

**15 implemented rows: ALL PASS. 2 exclusions: BOTH CONFIRMED CORRECT (rows correctly left unimplemented).**
Helper-choice discipline holds on every row: no G-H row uses the direct helper, no G-L row uses a base-compare helper. Kind bytes 17/17 independently re-derived. Byte-range N values 24/20/16 read directly from the binary. Naming clean. 20 new tests confirmed in the diff and discriminating, with 2 named non-blocking weaknesses (§6).

## 1. Common elements (re-derived once, applied per row)

- Cast: every row calls 0x00c0050a (RTTI dynamic cast) with pushes (0, per-row descriptor, 0x00f46e68, 0, original argument). Descriptor at 0x00f46e68 names `.?AVBSExtraData@@` (read from exe) — the base descriptor, as expected.
- Null-cast path: `test esi,esi / jne` — cast result null (null argument OR wrong dynamic type) → `mov al,1; ret 4` (differs=true). Port: `cast_to_kind` returns None → `return true` in all four helpers ✓.
- BASECMP = call 0x0040a130, disassembled in full: arg null → return 1; else `mov cl,[ecx+4]; cmp cl,[eax+4]; setne al` — i.e. differs ⟺ receiver type byte ≠ argument type byte. In every G-H row the argument pushed to BASECMP is **ebx = the ORIGINAL argument** (`push ebx; mov ecx,edi; call 0x40a130`), not the cast result. Port: landed `base_differs(other)` with the original `other` (None→true, else `self.data_type != entry.data_type`) ✓ — and each new helper calls it with the original argument, exactly like the landed G-H helper.
- Return polarity: all rows end in `setne al` on the payload compare (or the early `mov al,1`), ret 4. Port returns `bool` differs with the same polarity ✓.
- Landed helpers re-read in the parent file (b90c0b1): `differs_from_kind_dword` = cast → base(original) → full-dword `payload_dword != payload_dword`; `differs_from_kind_dword_direct` = cast → full-dword compare only. Both match their binary precedents and are reused unchanged by SL-4.

## 2. Per-row verdict table (15 implemented)

Shape evidence abbreviations: CAST desc = descriptor VA pushed for 0xc0050a; BC = call to BASECMP 0x40a130 present with original arg; payload form read from the instruction after the BC test.

| ledger | VA | kind (verified §3) | binary shape (my disassembly) | port helper called | verdict |
|---|---|---|---|---|---|
| 217 | 0x004091f0 | 7 | CAST desc 0xf46ea4; BC yes; `mov eax,[esi+0xc]; cmp eax,[edi+0xc]; setne` full-dword | differs_from_kind_dword(…,7) | **PASS** |
| 219 | 0x00409260 | 129 | CAST desc 0xf46ec8; BC yes; full-dword cmp [±0xc] setne (identical skeleton) | differs_from_kind_dword(…,129) | **PASS** |
| 221 | 0x004092d0 | 8 | CAST desc 0xf46ef0; BC yes; full-dword setne | differs_from_kind_dword(…,8) | **PASS** |
| 223 | 0x00409340 | 89 | CAST desc 0xf46f10; BC yes; full-dword setne | differs_from_kind_dword(…,89) | **PASS** |
| 227 | 0x00409440 | 3 | CAST desc 0xf46f58; BC yes; full-dword setne | differs_from_kind_dword(…,3) | **PASS** |
| 690 | 0x0041d050 | 14 | CAST desc 0xf47e50; BC yes; `mov al,[edi+0xc]; cmp al,[esi+0xc]; setne` **byte** | differs_from_kind_byte(…,14) (new) | **PASS** |
| 707 | 0x0041d430 | 38 | CAST desc 0xf473d0; BC yes; byte cmp setne | differs_from_kind_byte(…,38) | **PASS** |
| 723 | 0x0041d7b0 | 74 | CAST desc 0xf47458; BC yes; byte cmp setne | differs_from_kind_byte(…,74) | **PASS** |
| 725 | 0x0041d820 | 49 | CAST desc 0xf47f28; BC yes; byte cmp setne | differs_from_kind_byte(…,49) | **PASS** |
| 762 | 0x0041e140 | 68 | CAST desc 0xf480c4; **no BC call** (only call in body is the cast); `mov ecx,[esi+0xc]; cmp ecx,[eax+0xc]; setne` | differs_from_kind_dword_direct(…,68) | **PASS** |
| 764 | 0x0041e1a0 | 103 | CAST desc 0xf480e0; no BC; full-dword setne | differs_from_kind_dword_direct(…,103) | **PASS** |
| 766 | 0x0041e200 | 99 | CAST desc 0xf48104; no BC; full-dword setne | differs_from_kind_dword_direct(…,99) | **PASS** |
| 674 | 0x0041cbb0 | 15 | CAST desc 0xf47da4; BC yes; then `mov eax,0x18`, lea [esi+0xc]/[edi+0xc], memcmp expansion (§4) → setne | differs_from_kind_bytes(…,15,24) (new) | **PASS** |
| 727 | 0x0041d8c0 | 24 | CAST desc 0xf478a4; BC yes; `mov eax,0x14`, same memcmp expansion | differs_from_kind_bytes(…,24,20) | **PASS** |
| 790 | 0x0041e8d0 | 104 | CAST desc 0xf47618; BC yes; `mov eax,0x10`, same memcmp expansion | differs_from_kind_bytes(…,104,16) | **PASS** |

New helper bodies (from the diff, read line by line):
- `differs_from_kind_byte`: cast → None⇒true; `base_differs(other)` (original) ⇒true; else `payload_byte(PAYLOAD_OFFSET) != cast.payload_byte(PAYLOAD_OFFSET)` — byte 0 only ✓ matches the binary byte form exactly.
- `differs_from_kind_bytes`: cast → None⇒true; base(original) ⇒true; else `(0..byte_count).any(|i| payload_byte(OFFSET+i) differs)` ✓ (see §4 for the equivalence argument).

## 3. Kind bytes — independently re-derived (17/17)

Method (mine, not the lane's): descriptor name read at desc+8 from the exe; descriptor → Complete Object Locator (dword at COL+12 == descriptor, COL signature 0/1) → vtable (dword == COL, vtable = that address +4) → construction sites in .text storing that vtable immediate, reading the type-byte store `mov byte ptr [reg+4], imm8` in the same construction sequence.

Descriptor names (all read from exe): L217 ExtraCellMusicType, L219 ExtraCellAcousticSpace, L221 ExtraCellClimate, L223 ExtraCellImageSpace, L227 ExtraCellWaterType, L690 ExtraAction, L707 ExtraUses, L723 ExtraHotKey, L725 ExtraSeed, L762 ExtraXTarget, L764 ExtraEmittanceSource, L766 ExtraMultiBoundRef, L674 ExtraStartingPosition, L727 ExtraPackageStartLocation, L790 ExtraRadioData, L686 ExtraTeleport, L688 ExtraMapMarker — all exactly the classes the port names claim.

Type-byte stores found (construction site → byte): 7 @0x004091d6 (vt 0xdb5778) · 129=0x81 @0x00409246 (vt 0xdb5784) · 8 @0x004092b6 (vt 0xdb5790) · 89=0x59 @0x00409326 (vt 0xdb579c) · 3 @0x00409424 (vt 0xdb57b4) · 14=0x0e @0x0041d034 (vt 0xdb6f84) · 38=0x26 @0x00418cae inline ctor (vt 0xdb5898) · 74=0x4a @0x0041d6f6 ctor and @0x004184d9 inline (vt 0xdb58d4) · 49=0x31 @0x0041d806 (vt 0xdb6fe4) · 68=0x44 @0x0041e124 (vt 0xdb70a4) · 103=0x67 @0x0041e184 (vt 0xdb70b0) · 99=0x63 @0x0041e1e4 (vt 0xdb70bc) · 15=0x0f @0x0041ec7b SEH ctor (vt 0xdb71c8) · 24=0x18 @0x0041d878 (vt 0xdb6ff0) · 104=0x68 @0x0040aa6e inline ctor (vt 0xdb597c) · 43=0x2b @0x00419574 (vt 0xdb5844, excluded row) · 44=0x2c @0x0041cfb6 (vt 0xdb6f78, excluded row).
**All 15 implemented kind arguments in the port (7,129,8,89,3,14,38,74,49,68,103,99,15,24,104) match. No discrepancy.**

## 4. Byte-range rows (R26) — N and memcmp semantics from the binary

After BC, each row loads the count into eax directly: L674 `mov eax,0x18` (24), L727 `mov eax,0x14` (20), L790 `mov eax,0x10` (16) — the port's 24/20/16 ✓.
The expansion (L674 listing, identical in the other two): dword loop `mov esi,[edx]; cmp esi,[ecx]; jne tail; sub eax,4; add ecx,4; add edx,4; cmp eax,4; jae loop` over payload+0xc of this (edx=edi+0xc) vs cast (ecx=esi+0xc); on a dword mismatch or loop exit it falls into a byte tail that walks byte-by-byte (`movzx esi,byte[edx]; movzx edi,byte[ecx]; sub esi,edi; jne done`) bounded by the remaining count; the signed byte difference is normalised (`test esi,esi; mov eax,1; jg +; or eax,-1`) and the row returns `setne` on that value. Observable result: differs ⟺ at least one byte in [payload+0, payload+N) differs; the first differing byte decides the (here unobservable) sign; bytes at/after N are never read (count strictly decreases to 0). The port's `(0..byte_count).any(...)` over payload bytes 0..N has exactly this observable result for these rows, because the only consumer of the memcmp value in the row is `setne` — the sign itself is not observable from the row's return. ✓ PASS for all three rows.

## 5. Exclusion judgement (R56) — BOTH CONFIRMED

Row bodies (mine): L686 0x0041cf50 CAST desc 0xf47308 (ExtraTeleport) → BC → `mov eax,[esi+0xc]` (cast payload dword), `mov ecx,[edi+0xc]` (this payload dword), `push eax; call 0x00423ec0`, return setne(helper result). L688 0x0041cfd0 identical shape with desc 0xf47e30 (ExtraMapMarker) and helper 0x004227d0.

Helper 0x00423ec0 (full disassembly, scratch `helpers_full.txt`): esi=ecx arg (a payload **pointer value**), edi=stack arg (the other payload pointer value). It dereferences both: `cmp [esi], [edi]` (dword at pointed struct +0); if equal, calls 0x00914770 on (ptr+4) of both — 0x00914770 itself compares three floats at +0/+4/+8 of its arguments (fucompp chain, disassembled); if that reports equal, calls 0x00914770 again on (ptr+0x10) of both; finally `mov al,[esi+0x1c]; cmp al,[edi+0x1c]; setne`. The verdict therefore depends on ~0x1d bytes of pointed-to struct contents.
Helper 0x004227d0 (full disassembly): `mov eax,[esi]` (dword at pointed struct +0, itself treated as an object pointer), `mov edx,[eax+0xc]`, calls edx with the other payload pointer as argument; if that returns 0, compares `byte [esi+0xc] vs [edi+0xc]`, then `word [esi+0xe] vs [edi+0xe]`, setne. Again both payload pointers are dereferenced and pointed contents (including a virtual-style call through the pointed object) decide the verdict.

**Judgement: the exclusion evidence is CORRECT.** In the BsExtraData model the payload dword holds only the pointer value as a u32; two distinct pointers to equal contents give canon "no differs" while any payload-dword equality model gives "differs", and equal pointer values are the only case the model could get right. Neither row is implementable in-model without inventing pointed-struct state. No port code for L686/L688 exists in the diff ✓ (grep of added.rs: no teleport/map-marker compare). Both rows correctly stay unimplemented.

## 6. Naming grep + test audit

Naming: grep over all 391 added lines for `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2` and canon-address patterns (`0x00…`, `0041…`, cast/base VAs) — **clean, zero hits**. Doc comments are Japanese prose describing behaviour only.

Tests: exactly **20 new `#[test]`** in the diff (5 per group × 4 groups), matching the claimed +20 (108 → 128 crate total is the IMPL lane's PC run; the in-file delta of +20 is verified here from the diff text itself).
Discrimination check, per group:
- Cell-dword (G-H): equal→false; LSB-diff and **sign-bit-only diff**→true (a byte-0-only implementation fails the sign-bit case ✓); absent + wrong-kind (0x7E)→true (cast-failure paths ✓); **receiver-type differs→true** (a direct/G-L implementation would return false → fails ✓ — G-H shape is discriminated).
- Byte (G-H): payloads differing in every byte except byte 0 (incl. a second dword) → false (a dword implementation fails ✓); byte-0 diff→true; absent/wrong-kind→true; receiver-type differs→true ✓.
- Bytes (G-H): range-exterior dword appended and fully differing → false (an N+4 or unbounded implementation fails ✓); first byte (xor 0x01 on dword 0), **last in-range byte** (xor 0x80000000 on the last dword = byte N−1), and a middle byte → true (an N−1 implementation fails the last-byte case ✓ — N is discriminated from both sides); absent/wrong-kind→true; receiver-type differs→true ✓.
- Direct (G-L): equal dword 0 with differing later dwords → false; dword-0 diff→true; cast failure (None + wrong kind)→true; **receiver-type ignored**: receiver kind 0x7E with equal payload→false and differing payload→true (a G-H implementation fails the equal case ✓ — G-L shape is discriminated).

Named weaknesses (both NON-BLOCKING, with reasons):
- W1 (non-blocking): the cell-dword tests would also pass under a hypothetical float-compare implementation for the chosen values (no NaN / −0.0 payload cases). Reason it does not block: the row verdicts rest on my binary disassembly (full-dword `cmp`+`setne` at [±0xc] in all five rows), not on the tests; the tests still discriminate dword-vs-byte and G-H-vs-G-L, which are the confusable shapes actually present in this codebase.
- W2 (non-blocking): no test constructs a payload shorter than the compared range (byte rows read only payload byte 0; bytes rows read exactly N bytes from payloads of exactly N bytes). Reason it does not block: short-payload behaviour is a property of the pre-existing landed BsExtraData model (indexing into `payload_dwords`), identical in the landed G-H/G-L helpers; canon reads raw memory, so there is no canon short-payload verdict to match — this is a model-domain boundary shared by all landed compares, not an SL-4 regression.

No other modelled/unproven items: every element above (cast callee and descriptor, BC presence/absence and original-argument routing, payload form, N values, null paths, polarity, kind bytes, helper dereference behaviour) was read from the exe by this lane. Nothing in this record is a spot-check only: all 17 row bodies and both helpers were disassembled in full.

## Stage log
- [x] Early status created; binary MD5 verified matches brief.
- [x] Read IMPL status + PAIRS-ANALYSIS SL-4 section (parameters agree).
- [x] Implementation diff fetched from PC commit (git show, 391 added lines).
- [x] Capstone re-derivation per row (cast, BC presence, payload form, null paths, polarity) — §1/§2.
- [x] Kind bytes independently verified via descriptor→COL→vtable→ctor scan — §3 (17/17).
- [x] Byte-range N + memcmp semantics from the binary — §4.
- [x] Exclusion judgement — §5: both exclusions CONFIRMED.
- [x] Naming grep + test audit — §6.
- [x] Verdict table complete. DELIVERABLE COMPLETE. No code changes, no ledger edits, no flips.
