# S2-RA-GEN-S001-BESPOKE-3 — STATUS (independent element re-audit)

Scope: 25 rows of BESPOKE-3 at w27 commit da5c94a (parent 003a1bc): extra_data.rs + flag_predicates.rs (+922/−0). Rows: extra_data L345 0x40baf0, L578 0x411ee0, L580 0x411f20, L591 0x412450, L570 0x411b50, L480 0x40e170; flag_predicates L22 0x401830, L244 0x409c90, L789 0x41e8a0, L100 0x403810, L611 0x4138c0, L32 0x401b00, L69 0x402a10, L240 0x409af0, L213 0x4090f0, L255 0x40a060, L680 0x41cda0, L209 0x408fc0, L134 0x405070, L832 0x41f9a0, L833 0x41f9e0, L145 0x405510, L144 0x4054c0, L159 0x405ca0, L158 0x405c50.

Method: own capstone disassembly of the real exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane), every conditional-jump target tail dumped separately (merged tails checked), data-section bytes read directly for constants, committed code fetched via PC `git show da5c94a` (diff scoped: exactly the 2 named files, +922/−0). No code/ledger edits. Scratch: step2-scratch-ra-gen-s001-bespoke-3/ (disasm.py, disasm.txt, tails.txt, sincos-sweep.txt, commit.diff, ledger-rows.txt).

## VERDICT: SPLIT — 24 PASS / 1 FAIL. The batch may flip the 24 PASS rows; L345 must NOT flip.

## FAIL

### L345 0x40baf0 `mask_matches_type_14_payload_byte` — entry-absent branch wrong
Binary (raw bytes verified: `85 c0 74 0e 0f b6 40 0c 85 44 24 04 0f 95 c0 c2 04 00`):
- Entry present: `movzx eax, byte [entry+0xC]; test [esp+4], eax; setne al` → (mask & payload byte) != 0. Port matches (payload_byte(0xc), PAYLOAD_OFFSET=0xC → low byte of payload dword 0). Lane ruling (1) CONFIRMED for this path.
- Entry absent: `je 0x40bb09` → merged tail at 0x40bb09: `mov eax, 1; test dword [esp+4], eax; setne al; ret 4` → canon returns **(mask & 1) != 0**, NOT false. Port returns `false` unconditionally on `None`. Divergence for every odd mask (e.g. empty list, mask=1: canon true, port false; mask=0xFF: canon true, port false).
- The lane's test pins the wrong value: `mask_matches_type_14_payload_byte_tests_the_stored_byte` asserts `!list.mask_matches_type_14_payload_byte(0xFF)` on an empty list — canon gives true. That assertion must change with the fix.
- Fix shape (for the batch lane): absent branch → `(mask & 1) != 0`.

## PASS (24) — per-row binary-verified elements

extra_data:
- L578 0x411ee0: get(123); entry null → 0; linked ptr [entry+0xC] null → 0 (tail 0x411ef6 xor eax,eax); else return ptr+8. Port: None / marker-0 → None, else &payload dword holding linked +8. PASS.
- L580 0x411f20: entry absent → 1 (tail 0x411f43 mov al,1); else order: byte [linked+0x10] != 0 → 1; dword [linked+0xC] != 0 → 0; dword [linked+8] == 0 → 1 else 0. Port checks in exactly this order via linked_dword(2) as u8 / (1) / (0). PASS (null-linked case = UB class, see gate item 4).
- L591 0x412450: entry absent → 0; head [entry+0xC] null → 0 (tail 0x41247b setne on node ptr); walk: key at [node+0], next [node+4], found → 1. Port `any` over encoded keys. PASS.
- L570 0x411b50: entry absent → 0; chain ptr null → 0; per node: item ptr [node+0] null → 0 (stops); [item] == arg → 1 (tail 0x411b7c mov al,1); next [node+4] null → 0. Port matches on the encodable set (null item = end of encoded list). PASS.
- L480 0x40e170: remove-by-type calls in order 0x42=66, 0x3D=61, 0x41=65 via 0x40a3f0; then `test dword [source+0x2C], 0x80000000`; if set, remove 0x12=18. Port: same order, source modelled as the dword value, sign-bit gate. PASS.

flag_predicates:
- L22 0x401830: `[this+8] >> 9 & 1` (shr/and al,1). Port identical. PASS.
- L244 0x409c90: rep movsd 9 dwords source → this+0x1C, then bytes [this+0xE4]=1, [this+0xE5]=1. Port identical order. PASS.
- L789 0x41e8a0: source null → no-op; else fld/fstp f32 [+0], dword [+4], fld/fstp f32 [+8], dword [+0xC], in that order. Port copies the 4 fields in order under Some. PASS (SNaN caveat, gate item 9).
- L100 0x403810: this null → 0; embedded head at this+4; byte counter (add al,1, wraps); match → return counter; exhaustion → xor al,al → 0; match at index 0 → 0. Port: Option chain, u8 wrapping counter, same returns. PASS.
- L611 0x4138c0: walk from this+0xC counting nodes with dword != 0; return (count == 0) via sete. Lane ruling (2) CONFIRMED — boolean, not a count. Port identical. PASS.
- L32 0x401b00: dword [+0]=0, word [+4]=0, word [+6]=0, returns this. Port new_zeroed (0,0,0). PASS.
- L69 0x402a10: zero-init out string object, copy-construct (call 0x4019c0) from text at [this+0x3C], return out. Port: String clone of the +0x3C text. PASS (layout disclosure, gate item 7).
- L240 0x409af0: fld f32 arg; fsincos; first out-pointer receives sine, second cosine (fstp order traced through both temp slots). Port returns (sin, cos). Precision: gate item 8 — PASS.
- L213 0x4090f0: fcom vs f64 [0xDB38A8] and [0xDB38B0] read by me from the exe data section: bytes `000000000000f03f` = 1.0, `0000000000000000` = 0.0. Semantics traced through fnstsw/test ah,0x41 and test ah,5 + jp: >1.0 → 1.0; <0.0 → 0.0; NaN kept (both compares unordered → keep). Port `> 1.0` / `< 0.0` f32 guards, NaN kept, stored at +8. Lane ruling (3, clamp half) CONFIRMED. PASS.
- L255 0x40a060: both linked ptrs [+0xC] null → 0; exactly one null → 1 (tails 0x40a076/0x40a08b); both present → setne on first dwords. Port match arms identical. PASS.
- L680 0x41cda0: i32 thresholds read by me at 0xF47D18/24/30/3C/48 (stride 12): 0, 25, 50, 75, 100. Signed jg chain: ≤0→0, ≤25→1, ≤50→2, ≤75→3, ≤100→4 (setg+4 tail), >100→5. Lane ruling (3, threshold half) CONFIRMED. Port identical. PASS.
- L209 0x408fc0: other null → 1; dword [+0] != → 1; dword [+4] != → 1; fucompp on [+8] floats with `test ah,0x44; jp` → differs unless exactly equal; unordered (NaN) → differs; +0.0/−0.0 equal. Port `!(a == b)` has identical observable results. Lane ruling (4) CONFIRMED. PASS.
- L134 0x405070: this present → &this+4; this null → `mov byte [0x116D104], 0`, return &shared (tail 0x405078). Port: None writes 0 into the shared fallback on every call and returns it. PASS (gate item 6).
- L832 0x41f9a0: chain at [this+0xC]; node entry ptr null → stop/false; key match + signed byte [entry+4] > −1 (cmp 0xFF, jg) → 1 (tail 0x41f9cc); key-only matches do not stop the walk. Port (u32, i8) scan identical. PASS.
- L833 0x41f9e0: same with flag == −1 (je → tail 0x41fa0c mov al,1). Port identical. PASS.
- L145 0x405510: __RTDynamicCast (call 0xC0050A, typeinfos 0xF460A8→0xF467A0); null → no copy; else copy order [+0x38]→[+0x20], [+0x3C]→[+0x24], [+0x34]→[+0x1C], byte [+0x40]→[+0x28]. Port identical order under Some. PASS.
- L144 0x4054c0: cast null → 1 (tail 0x405508); compares in order 0x38/0x20, 0x3C/0x24, 0x34/0x1C, byte 0x40/0x28; any != → 1; all equal → 0. Port identical. PASS.
- L159 0x405ca0: cast (typeinfo 0xF46A7C); null → no copy; [+0x9C]→[+0x6C], byte [+0xA0]→[+0x70]. Port identical. PASS.
- L158 0x405c50: cast null → 1 (tail 0x405c8e); compare [+0x9C] vs [+0x6C], byte [+0xA0] vs [+0x70]. Port identical. PASS.

## Lane binary-over-trace rulings — re-checked from bytes
1. 0x40baf0 payload byte: CONFIRMED for the present-entry path (movzx byte [entry+0xC], not a flags getter) — but the lane missed the merged absent-path tail (constant 1); see FAIL.
2. 0x4138c0 returns (nonzero-count == 0): CONFIRMED (sete after full count).
3. 0x4090f0 constants 1.0/0.0 and 0x41cda0 thresholds 0/25/50/75/100: CONFIRMED from data-section bytes I read myself (above).
4. 0x408fc0 fucompp: CONFIRMED — NaN counts as different, +0.0/−0.0 equal; Rust `!(a == b)` matches observably.
5. 0x409af0 precision: CONFIRMED NON-BLOCKING with evidence — my sweep (scratch sincos-sweep.txt): 598,268 f32 inputs (dense ±20 in 1e-4 steps, 200k random finite bit patterns |x|<2^63, 50k uniform ±1e6) comparing the port formula (f64 sin/cos of the exact f32 input, single rounding to f32) against a 200-bit-precision reference rounded once to f32 (the canon model: x87 extended computation + single rounding on fstp): 0 sine mismatches, 0 cosine mismatches. Both paths round exactly once at the end; no intermediate f32 rounding exists in either. Residual theoretical double-rounding risk (true value within f64 error of an f32 tie) was not observed on any reachable-class input.

## Tests (22 new) — discrimination judgement
21 of 22 pin canon values/branches (verified against the binary semantics above): presence/absence branches, field-check order for L580 (byte → dword C → dword 8), the type-18 sign gate, bit 9, all-nine copy + both dirty bytes, index-0 ambiguity, NaN-kept clamp, all four presence combinations for L255, every threshold boundary (−5/0/25/26/50/75/100/101), NaN-different and +0/−0-equal for L209, shared-fallback reset-on-every-call, signed flag compares continuing past key-only matches (−2 pins the signed compare), and both cast layouts including the None branches. The sine/cosine test pins order and −0.0 sine bits at 0 only; precision beyond that is covered by my sweep, not the test. EXCEPTION: the L345 test's empty-list assertion pins the port's own wrong output (see FAIL) — it does not discriminate canon.

## Naming gate
Grep of all 922 added lines: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses in code/comments. PASS.

## UNPROVEN-MARKER GATE — every modelled/disclosed item, judged by me
Grep terms (unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named) hit the lane's disclosure list; each item judged:
1. get_extra_data seam (callee 0x40A4C0 is itself an unimplemented ledger row): NON-BLOCKING — landed precedent for all S001 slices; I independently disassembled 0x40A4C0's presence-bit logic and the callers' null handling, so the seam's observable contract as used by these 6 rows is binary-verified here.
2. remove-by-type seam (0x40A3F0) in L480: NON-BLOCKING — same precedent; I disassembled 0x40A3F0 (walks the list, removes the node whose type byte matches, clears the presence bit) and verified 0x40E170's call order/constants directly.
3. Type 123/29/27 payload encoding of the live pointee (presence marker + walk-order contents): NON-BLOCKING — for every defined-behaviour input the encoding reproduces each row's observable result exactly (verified per row above); location identity belongs to the seam per landed field-address precedent.
4. 0x411F20 entry-present + null linked pointer: NON-BLOCKING — canon dereferences null unconditionally = the owner's UB class (2026-12-05 decision: UB is outside the 100% target). The model returns true there; no defined canon result is contradicted.
5. Cast rows modelling the RTTI conversion (0xC0050A __RTDynamicCast) as Option<&Source>: NON-BLOCKING — the conversion's only observable outcomes (converted pointer vs null) and every downstream copy/compare element were verified from the bytes; None reproduces canon's null branch exactly in all 4 rows.
6. 0x405070 this-null shared fallback: NON-BLOCKING — BESPOKE-2 shared-fallback precedent; the binary's write-0-on-every-call side effect is reproduced exactly.
7. 0x402A10 string modelled as a String clone: NON-BLOCKING — the row's observable result is a copy of the text stored at +0x3C; the string object's internal layout is not part of any element of this row's trace; ledger trace agrees.
8. 0x409AF0 f64 sine/cosine: NON-BLOCKING — sweep evidence in ruling 5 above.
9. fld/fstp float copies (L789 fields +0/+8; L213's final store) modelled as plain f32 copies: NON-BLOCKING with a named bit-level caveat — the copy is bit-identical for every non-SNaN f32; x87 fld/fstp would quiet an SNaN payload, a bit pattern no canon float producer emits (all canon float results are already quieted by the same x87 path), and plain-copy is the landed module convention for this instruction pair. No other element is affected.
10. Layout-only owner models throughout flag_predicates: NON-BLOCKING — module convention; every field offset used was verified from the bytes in this audit.

No other unproven/modelled items found. The single FAIL (L345) is a code defect, not a disclosure item.

## Final
PASS (24): L578, L580, L591, L570, L480, L22, L244, L789, L100, L611, L32, L69, L240, L213, L255, L680, L209, L134, L832, L833, L145, L144, L159, L158 — the batch may flip these.
FAIL (1): L345 0x40baf0 — entry-absent branch only; do not flip until the absent branch returns (mask & 1) != 0 and the test's empty-list assertion is corrected.
