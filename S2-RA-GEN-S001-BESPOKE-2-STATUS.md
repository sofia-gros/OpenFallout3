# S2-RA-GEN-S001-BESPOKE-2 — STATUS (independent re-audit) — FINAL

Lane: S2-RA-GEN-S001-BESPOKE-2, VM-side. Target: A:\Project\openfo3-s2-w27 commit 003a1bc (parent 1cf82d9), 2 files +966/−0 (extra_data.rs +161, flag_predicates.rs +805), 25 rows.
Exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓ (matches brief).
Method: own capstone disassembly of the real exe for all 25 VAs (full-length decode, not stop-at-first-ret), plus 0xc24b70, helper 0xc00690, all exclusion bodies/callees, and constants at 0xdb38a8/0xdb38b0 (=1.0 / 0.0 double). Committed code fetched via PC `git show`/`git diff 1cf82d9 003a1bc` (binary-safe); diff scope confirmed = exactly the 25 rows + 25 tests. Evidence: step2-scratch-ra-gen-s001-bespoke-2/{dis.txt,disasm.py,dis2.py,diff.txt}.

## VERDICT: 25 PASS / 0 FAIL

Per row (binary element → port):
- extra L337 0x40b970 PASS — arg≠0 → tail-jmp 0x40a3f0 with type 0x17=23; else 0x16=22. Port branch identical.
- extra L304 0x40aed0 PASS — ruling (2) CONFIRMED: byte at [ecx+0xA] read directly, no chain scan; left: shr7/setne (bit7); other: bit6 tested first, then bit7 (40aee3–40aef9). Port present_flags[2] bit7 / bit6-then-bit7 in same order (type 23=byte2 bit7, 22=bit6).
- extra L386 0x40c530 PASS — lookup(0x37=55); present: arg? `or byte[eax+0x10],1` : `and byte[eax+0x10],0xFE`; absent: nothing. Port identical.
- extra L408 0x40cb10 PASS — lookup(0x53=83); `test byte[eax+0x14],1` → 1 else 0 (incl. absent). Port identical.
- extra L482 0x40e260 PASS — lookup(0x4A=74); byte[eax+0xC], absent → 0xFF (bl preset). Port identical.
- extra L393 0x40c6b0 PASS — lookup(0x3A=58); returns eax+0xC, absent → 0. Port Option<&u32> at 0xC (disclosed seam, below).
- flag L50 0x402180 PASS — [ecx+0x14] → dword [eax+0x64] returned verbatim. Port by-value field.
- flag L124 0x404670 PASS — index dword [ecx+0x98], entry = base 0xF462B0 + idx*16, dword 0. Port entry(idx)[0].
- flag L36 0x401db0 PASS — entry dword 1 (base+4): if 0, write arg2 and return 1; else return 0, no write. Port identical.
- flag L43 0x401f10 PASS — ruling (3) CONFIRMED: linked [ecx+0x14] → idx [eax+0x98]; dword at table+idx*16+8 (entry dword 2) shr 1, test bit → own [ecx+0x10], else −1 (or eax,−1). Port (entry[2]>>1)&1, value/−1.
- flag L6 0x4010e0 PASS — ruling (1) CONFIRMED (see below). Stores in order: [ecx+0xC4]=0.0f (fldz/fstp), [ecx+0xB8]=−1 dword, [ecx+0xBC]=0 **byte only** (mov byte, al=0 — neighbouring bytes untouched), [ecx+0xC0]=0, [ecx+0xC8]=0, jmp stub. Port models +0xBC as an independent byte — exactly the byte-store semantics; ledger trace's `unkbc = 0` is superseded by the binary here and the port follows the binary.
- flag L154 0x405a00 PASS — [ecx+0x9C]=−1 dword, byte [ecx+0xA0]=0, jmp stub. Port identical.
- flag L41 0x401eb0 PASS — this≠0 → &this+4; this=0 → fstp 0.0 into 0x116D104, return its address (write on every such call). Port Option + shared fallback written 0.0 every None call, in that order.
- flag L257 0x40a110 PASS — TLS reach ([0x1179AF4] index into fs:[0x2C] array) then dword [edx+0x27C] shr 2 & 1. Port bit_2 on the held word; TLS is addressing only.
- flag L517 0x40ead0 PASS — node=[ecx]; cmp [node+4] (next) first, then [node+0]; both 0 → 1 else 0. Port same order.
- flag L243 0x409c70 PASS — src[0]→[ecx+0x14], src[1]→[ecx+0x18], bytes [ecx+0xE4]=[ecx+0xE5]=1. Port identical. Note: binary also sets al=1, but the ledger signature is `void` and its trace omits any return — no caller-observable return exists under the canon signature; not a failing element.
- flag L755 0x41df40 PASS — [ecx+0xC]: 0→1; else sub 4 / neg / sbb eax,eax ⇒ 4→0, all other nonzero → −1. Port 0→1, 4→0, else −1.
- flag L57 0x402310 PASS — linked [ecx+0x14] → dword [eax+0x58] shr 9, bit set → 0; else [ecx+0xC]==0 → 0; else [ecx+4]. Port same gate order (bit, then presence).
- flag L199 0x408cc0 PASS — ruling (4) CONFIRMED: three inline `bswap` on dwords +0x34/+0x38/+0x3C, no helper calls. Port swap_bytes ×3.
- flag L14 0x401650 PASS — inline bswap on +0xB8/+0xC0/+0xC4/+0xC8, +0xBC skipped. Port 4 words, +0xBC not held.
- flag L210 0x408ff0 PASS — src null → nothing; else copy dword+0, dword+4, float+8 (fld/fstp = exact f32 copy). Port identical.
- flag L101 0x403840 PASS — this null → 0; walk from head field at this+4: compare counter (u8 dl, wrapping) BEFORE advancing, match → node dword [eax+0]; list end → 0. Port Option + Vec walk, compare-before-advance, wrapping u8 counter.
- flag L671 0x41cb30 PASS — param 20 → word index 1, 21 → index 4, else param as index; word at [ecx+idx*2+0x4C], returned as u16 (mov ax). Port identical remap.
- flag L211 0x409010 PASS — counter [ecx+0]≠0 → false; else x87 fcomp 1.0 vs f32 [ecx+8], returns true only on ordered equality (test ah,0x44 / jp → false on unordered). Port counter==0 && scale==1.0; Rust f32 == gives false for NaN — same observable result.
- flag L44 0x401f30 PASS — ruling (5) CONFIRMED (see below).

## Binary-over-trace rulings — all 5 CONFIRMED from bytes
1. 0x4010e0/0x405a00 tail-jump 0xC24B70: disassembly at 0xC24B70 is a single bare `ret`. No observable effect. ✓
2. 0x40aed0 reads presence byte [ecx+0xA] directly; no 0x40A4C0 lookup, no chain scan. ✓
3. 0x401f10 enabled() = bit 1 of entry dword 2 (table + idx*16 + 8, shr 1, test al,1). ✓
4. 0x408cc0's "helper calls" are three inline `bswap` instructions. ✓
5. 0x401f30 conversion: fld f32; call 0xC00690 = MSVC _ftol-family helper — fast path `cvttsd2si` (truncating), slow path `fistp qword` + sign correction that implements truncation; NaN/out-of-range → indefinite 0x80000000 = i32::MIN. Then fild → fstp f32 (rounded), diff = value − rounded computed on x87, fcomp vs double 0.0 at 0xDB38B0, C0 (diff<0 or unordered) → fsub double 1.0 at 0xDB38A8, fstp f32. The port spells it explicitly (`truncating_float_to_int`: NaN / ≥2^31 / <−2^31 → i32::MIN, in-range `as` = truncating) — a bare Rust `as` would saturate and map NaN→0 and WOULD fail; the port does not do that. Boundary −2^31 exactly converts validly to i32::MIN in both. f32-vs-x87-double intermediate: inputs are f32-exact, the sign of the difference and the final f32 rounding coincide in all cases incl. NaN (diff unordered → subtract → −2147483648.0 after f32 rounding). ✓

## Exclusions — dependencies verified real in the binary
- 0x408B40: `add ecx,0x24; jmp 0x403990` — 0x403990 is a substantial unimplemented list-teardown body. Dependency real. ✓
- 0x40CAC0/0x40CAE0 → 0x41F1E0: real heap node-list walk (next/value chain at +0xC base). ✓
- 0x40DD50 → jmp 0x422080, which calls 0x421010; both real, unimplemented. ✓
- 0x4037F0 → call 0x403750 (real), then tail to 0x402180 on success. ✓
- 0x40CE30/0x40CEA0: entry dword [eax+0xC] loaded as pointer and indexed [ptr + idx*4] — live-pointer-to-external-array class confirmed from bytes. ✓
- Deferred 0x403260: `mov [eax],0xDB3CDC` (vtable install) + three zero dwords at +4/+8/+0xC — exactly as claimed. 0x409C40: triple-copy sibling of 0x409C70 at +8/+0xC/+0x10 with same +0xE4/+0xE5 flags — as claimed. ✓

## R12 dependency note (task-requested)
CONFIRMED with a precision: ledger L44 0x401F30 is exactly the function this slice implemented (`floor_to_float`). The SL-7 R12 trio (ledger lines 13/146/160) reaches the chain-sum 0x4036D0 → per-node 0x402710, and 0x402710's post-process is this same floor computation — in the binary 0x402710 does not CALL 0x401F30; it inlines the identical sequence (call 0xC00690, fcomp vs 0xDB38B0, conditional fsub of 0xDB38A8). Function identity is VA-exact, so the R12 chain loses one of its three blockers (0x401F30 now implemented); 0x4036D0 and 0x402710 remain unimplemented blockers.

## Disclosures — judged per item
- Lookup seam (callee 0x40A4C0 modelled as get_extra_data) inherited by the 6 extra rows: NON-BLOCKING — landed seam across all S001 slices incl. audited BESPOKE-1; these rows' own elements (type constants 55/58/74/83, offsets, branch order) are binary-verified above.
- Remove seam (0x40A3F0 as remove_extra_data) for L337: NON-BLOCKING — same landed seam; this row's element is only the 23-vs-22 selection, verified.
- L393 returns Option<&u32> instead of the raw address integer: NON-BLOCKING — found/not-found distinction and location identity preserved; BESPOKE-1 0x40CC00 precedent.
- By-value pointees (L50/L57/L43): NON-BLOCKING — canon dereferences unconditionally; null link has no defined canon result (owner UB exclusion, RULES.md).
- Unchecked table/array indexing modelled by Vec indexing (L124/L36/L43/L671): NON-BLOCKING — out-of-range is canon UB (excluded); all in-range behaviour element-identical. Negative param for L671 likewise canon UB.
- L41 this-null via Option: NON-BLOCKING — it *is* the canon branch, including the write-0.0-on-every-call side effect and ordering.
- L257 TLS indirection modelled as holding the word: NON-BLOCKING — addressing, not computation; shift/mask verified.
- L517 node held by value: NON-BLOCKING — null node is canon UB; test order (next, then value) preserved.
- L101 this-null via Option + items-as-Vec: NON-BLOCKING — walk order, compare-before-advance and u8 counter wrap all preserved.
- L211 x87 equality vs Rust f32 ==: NON-BLOCKING — verified instruction-level: ordered-equality only, NaN false in both.
- Layout-only owner models (all flag rows): NON-BLOCKING — module's landed convention; every held field is at its binary-verified offset; no class identity claimed.

## Tests, naming, marker gate
- Tests discriminate: all 25 pin canon values/branches with negative controls (adjacent bits 0b01/0b100/0b1111_1101 do not open the L43 gate; bits 8/10 do not gate L57; types 21/24 set neither L304 bit; type 90 does not affect L408; L671 remaps checked against distinct word values 101/104 vs direct indices; L44 test pins NaN and ±1e30 → −2147483648.0, which a saturating `as` implementation would fail). Counts reconcile: lane-reported 223 = 198 baseline + 25 new (batch lane owns the build; not re-run here per brief).
- Naming grep on all 966 added lines: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses in code/comments (only hit is the numeric constant 0x40, the type-22 presence bit mask — a value, not an identifier/address).
- UNPROVEN-MARKER GATE: grep of the evidence set (diff + impl status) for unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named — hits are only the impl lane's "modelled/not modelled" disclosure sentences, every one judged NON-BLOCKING explicitly above with reasons. No unjudged marker remains. No code or ledger edits made by this lane.
