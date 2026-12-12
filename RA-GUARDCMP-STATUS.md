# RA-GUARDCMP — independent re-audit STATUS (COMPLETE)

Lane RA-GUARDCMP, READ-ONLY, VM-only (PC untouched). No code, ledger,
SPEC or draft files were modified by this lane.
Canon exe: `p12-3-scratch/Fallout3.exe`, MD5
`cca1519163124089e768cfe336c416a5` — independently verified by this lane.
Target: branch `guardcmp-draft`, commits 0264418, fa1ad9f, 249b9a2,
b9a2611, 32f7ba3, 56c9214 (base da77641).

Method: this lane wrote its own capstone CFG disassembler
(`step2-scratch-ra-guardcmp/ra_cfg.py`, output `dis.txt`/`dis.json`) and
re-read every body from the canon exe at its VA: 77/77 bodies close,
4,042 insns total, **zero branch targets escape their own span**
(independently confirms SPEC §1). Entry skeleton verified
programmatically for 77/77 rows (push esi/edi; edi=[esp+0xc]; push edi;
esi=ecx; call GUARD; test al,al; jne tail; false exit; `ret 4` on every
path), first call = the SPEC guard target for 77/77 rows, and
`xor al,al` present in exactly the 25 GUARDCMP25 rows and none of the
52. Every tail was element-diffed against the committed implementation
(guard identity, offsets, widths, polarity, strides, call order,
discarded vs returned results); tests were inspected for discrimination
and the draft's own compiled test binaries were re-run by this lane:
**fo3_gamebryo_core 1276 passed / 0 failed; fo3_nif 284 passed /
0 failed** — exactly the draft's claimed counts (cargo is not on this
shell's PATH, so the draft-built test executables in its target dir
were run directly).

## Result: 76 PASS / 1 FAIL

### GC-1 VFWD54 (25) — all PASS
0xa9f140, 0x8b6740, 0x8b74b0, 0x8d1a70, 0x8b7db0, 0x8c34e0, 0x8c3c10,
0x8c67a0, 0x8d1680, 0x8b2770, 0x8b9ac0, 0x8bfac0, 0x84a770, 0x863550,
0x862cd0, 0x846690, 0x862370, 0x860980, 0x837cd0, 0x85e7e0, 0xacd560,
0xad0dd0, 0xad1ee0, 0xae9bd0, 0xaaa230.
Offsets, per-member null-guards (test ecx,ecx or cmp [esi+off],0 —
0x8c67a0 and 0x84a770 use the cmp form) and discarded vcall results all
match the binary row for row; x2 rows forward both members in order,
each independently guarded.

### GC-2 small compares (19) — all PASS
0x8c8f30 (dword 0x40), 0x8ccac0 (dword +8, sete cl form), 0x8d0210
(byte 0x30), 0x8c54e0 (mask-7 byte 0x38: xor, test al,7, sete),
0x8c7120 (FLAGBYTE 0x38), 0x8c92b0 (dword 0x4c), 0x8d16d0 (VCMP5C
0x38), 0x8483f0 (mask-7 byte 0xac), 0x862d20 (VCMP5C 0x70), 0x860730
(FLAGBYTE 0x18), 0x8557e0 (word 0x40), 0x860500 (dword 0xac — distinct
from 0x8483f0's mask row at the same offset), 0xacd590 (VCMP5C 0x18),
0xad0e00 (VCMP5C 0x7c), 0xacdb70 (word 0x18, fo3_nif in place),
0xabf8f0 (FCMP 0x58), 0x8ba7f0 (FCMP 0x30), 0x8ca9d0 (FCMP 0x1c then
dword 0x20 sete), 0xac7830 (FCMP 0x30).
VCMP5C rows deref the member unconditionally (no null test in binary)
and return setne of the vcall — the draft does the same. FCMP
`test ah,0x44 / jp` semantics (unordered or unequal → false; only
ordered-equal falls through to true) are exactly reproduced by
`float_equal_original` (NaN → false, −0.0 == 0.0 in both). FLAGBYTE
binary form is `al = ~other[off] ^ this[off]; al & 1` — draft matches.

### GC-3 DCALL (8) — all PASS
0x8b2ef0, 0x8cf1c0, 0x8cfad0, 0x8d00c0, 0x865520, 0xaca240, 0xacb140,
0xacff60. Helpers, offsets, arg-order variants and polarity all
verified from the binary per row (see adjudication 4).

### GC-4 forwards/presence (6) — all PASS
0x8d0d80 (VFWD20 +0x38), 0xac5dd0 (VFWD20 +8), 0x82f250 (COMPFWD, see
adjudication 1), 0x8b0fb0 (LOOPFWD: flag byte +0xc bit 0 skip, count
byte +0xd, base [esi+0x14], stride 24 via lea i*3 then *8, null items
skipped, always true), 0x84a7c0 (PTRPAIR this+8 vs the arg pointer
itself), 0xac6280 (PTRPAIR +0x54). No member IsEqual is called by the
PTRPAIR rows in the binary, and none is in the draft.

### GC-5 COMP-EQ (13) — all PASS
0x8b79a0, 0x8ca7a0, 0x8cbbd0, 0x8cd0d0, 0x8b6770, 0x8c39d0, 0x8c67d0,
0x8b27c0, 0x8b9b20, 0x8c29d0, 0x850590, 0xac6610 (fo3_nif), 0xac7f50
(fo3_nif). Step order, helper polarity (verified from the jcc target
after each helper call: jne→false-exit for 0x46c400/0x914770/0x585ab0
rows, je→false-exit for the 0x8b2930 row 0x8b9b20), member
presence+equal steps, and field steps all match. 0x850590's special
second-member shape (this null → other must be null with NO call;
this non-null → unconditional member call) is reproduced exactly.

### GC-6 BIG (6) — 5 PASS, 1 FAIL
- 0x845ee0 PASS — count dword +0x44, memcmp of count*2 bytes at +0x48.
- 0x8b1000 PASS — byte +0xd, per-element helper 0x8b0f40 loop at
  stride 24 (receiver = this item, arg = other item), byte +0xc, float
  +0x1c, bytes +0xe/+0xf, member +0x18 (call only if this non-null)
  followed by the +0x18 pointer-identity compare, float +0x20, bytes
  +0x10/+0x11 — draft reproduces every step in order.
- 0x8bf1d0 PASS — field chain dwords 8/0x10/0x14/0x1c/0x20/0x28/0x2c/
  0x34 + bytes 0x48–0x4b, then 4 key groups
  (count, type, stride byte, array) = (8, 0x10, 0x48, 0xc),
  (0x14, 0x1c, 0x49, 0x18), (0x20, 0x28, 0x4a, 0x24),
  (0x2c, 0x34, 0x4b, 0x30); compare fn selected by type from a table,
  called (this_elem, other_elem) — draft's groups and arg order match.
- 0x855d50 PASS — byte +8, count dword +0xc, memcmp count*4 at +0x14.
- 0x8466c0 PASS — helper 0x840ba0 at +8 (negated), member +0x4c (call
  only if this non-null, other presence NOT checked), dwords
  +0x60/+0x64, 3-array loop (+0x54/+0x58/+0x5c) for i<count, extra
  element third[count], dword +0x6c, then memcmp of the pixel bytes at
  +0x50 with byte count = this third[count] — draft matches in order.
- **0x8c8150 FAIL** — see adjudication 3. Two elements not reproduced:
  (a) the binary field chain compares the three key-stride bytes
  +0x1c/+0x1d/+0x1e as fields (positions 7–9 of the chain, after
  word+8, dword+0x10, word+0xa, dword+0x14, word+0xc, dword+0x18) and
  steps both arrays by THIS side's stride byte; the port has no stride
  field and no such compares; (b) the binary rotation group is ONE
  loop — count = word[+8], compare fn selected by type dword[+0x10]
  from table 0x1092358, array +0x20 — with no type-conditional split;
  the port instead runs a quaternion loop plus, only when
  rotation_type == XyzRotation, three extra per-axis count compares
  and per-axis key loops that have no counterpart in the binary body.
  For an XyzRotation input the port can therefore call the key seam
  (and fail) where the binary compares a single rotation array, and
  vice versa. All other elements of the row (guard 0x8258d0, counts
  word +8/+0xa/+0xc, types dword +0x10/+0x14/+0x18, group order
  rot→pos→scale, per-group tables 0x1092358/0x1092340/0x1092328,
  arrays +0x20/+0x24/+0x28, (this, other) arg order) do match.

## Adjudications

1. **COMPFWD 0x82f250 — the DRAFT is right, SPEC §3.8's summary is
   wrong.** My disassembly: after the VFWD20 call (arg's vtable+0x20,
   data = esi+0x30), if [esi+0x38] ≠ 0 the body calls that member's
   vtable+0x54 and returns at 0x82f285 with NO `mov al,1` on that path
   — al is the member forward's own return value. If [esi+0x38] = 0
   and [esi+0x3c] ≠ 0 it loops back to the same call/return. Only the
   both-null path executes `mov al,1` (0x82f290). The draft's
   `attach_listener_forward` returns the member forward's result in
   exactly these cases and true only when both are null; its test pins
   this. Binary governs: PASS for the row.

2. **fo3_nif rows.** The traced methods reproduce the binary traces
   element-for-element for 0xacdb70 (guard = NiPSysModifier is_equal,
   then word compare of update_skip at +0x18 — u16 field in the port),
   0xac6610 (guard seam, member presence+equal step on the interpolator
   link (+0x3c), then dword compare of modifier_name_index (+0x38) —
   in that order, as in the binary), and 0xac7f50 (guard =
   NiPSysCollider is_equal, which by its own traced body excludes the
   collider-object link; then the +0x2c link presence+equal step; then
   the +0x30 float compare with NaN → false). 0x8c8150 does NOT fully
   reproduce its trace (see the FAIL above).
   **PartialEq derive bypass: YES, latent and reachable.** The
   `NifBlock` enum (blocks/mod.rs:105) and all four structs still
   derive PartialEq, so `==` on a `NifBlock` or on any of the four
   structs performs plain structural field equality — no guard call,
   no link presence semantics, no seam — a behaviour path that
   bypasses the guarded compare. The draft STATUS's explanation is
   accurate (the enum derive requires every variant type to implement
   PartialEq, and the traced methods need seam arguments PartialEq
   cannot take). This lane found **no production call site** that uses
   `==` on these blocks for IsEqual semantics (only parsing /
   construction / tests reference them), so the bypass is reachable
   but not currently exercised; if any future code compares blocks
   with `==` expecting canon IsEqual, it will silently get the
   unguarded structural result instead.

3. **0x8c8150 key-stride.** What the binary actually compares: the
   stride bytes at +0x1c (rotation), +0x1d (position), +0x1e (scale)
   are compared as ordinary fields in the chain
   (`mov dl, byte [esi+0x1c]; cmp dl, byte [edi+0x1c]; jne false`, ×3),
   and each group loop then steps BOTH arrays by this side's stride
   byte (`movzx eax, byte [esi+0x1c]; imul eax, ebx`). Equivalence in
   the port model: the parsed model stores no stride — key byte size
   is fixed by (group, KeyType) in the readers — so for every input
   representable in the parsed model, equal key types imply the
   canonical strides the binary would have loaded, and the stride
   field compares are **exactly subsumed by type equality on
   representable inputs**. The subsumption itself is sound; the row
   still FAILs, but on the XYZ-rotation loop structure (element (b)
   above), which is representable in the parsed model and diverges.

4. **DCALL polarity — draft confirmed on all 8.** From my
   disassembly: setne only in 0x8b2ef0 (helper 0x8b2930, this+0x30
   receiver / other+0x30 arg) and 0xaca240 (helper 0xabaf00, receiver
   = other object as a whole, arg = this+0x38, `test eax,eax` /
   setne — the draft models this as a u32-returning helper compared
   != 0, which is the same trace). Sete in the other six: 0x8cf1c0
   (0x585ab0), 0x8cfad0 (0x914770), 0x8d00c0 (0x46c400), 0x865520
   (0x46c400, +0xac) — all this-receiver — and 0xacb140 / 0xacff60
   (0x914770, other+0x30 / other+0x40 receiver, this-side sub-object
   pushed as arg) — the draft's reversed arg order for those two
   matches the binary.

5. **Unguarded VFWD54 rows — confirmed, exactly 6 singles.** In
   0xa9f140 (+0xc), 0x8d1680 (+0x38), 0x862cd0 (+0x70), 0x860980
   (+0x14), 0xad0dd0 (+0x7c) and 0xaaa230 (+0xac) the tail is
   `mov ecx, [esi+off]; mov eax, [ecx]; call [eax+0x54]` with no null
   test of any form (a null member would fault in the binary; in the
   port model the member is a separate object passed in, and the
   draft calls it unconditionally, which is the traced shape). The
   other 16 singles are guarded (test ecx,ecx, or cmp [esi+off],0 for
   0x8c67a0/0x84a770), and all 3 x2 rows guard each member
   independently. SPEC §3.1's "unguarded in 5/25" is a miscount; the
   draft's 6 is correct.

## Test discrimination

Tests use independent literals throughout (field offsets, expected
helper/member call argument tuples such as (0x100c, 0x800c), call
counts and order are written as literals in the tests, never derived
from the implementations — the core implementations contain no
parameter tables to derive from; each function hardcodes its row's
constants). Guard doubles are scripted true/false per row and the
guard-false tests assert zero tail calls; DCALL tests pin polarity
both ways per row; mask rows pin inside/outside-mask pairs; FCMP pins
NaN → false; FLAGBYTE pins the truth table; LOOPFWD pins stride-24
order and the flag-bit skip. The fo3_nif tests likewise pin guard,
step-failure isolation and seam call sequences with literals.

## Notes

- Model-seam caveat (not a FAIL): the BIG memcmp rows (0x845ee0,
  0x855d50, 0x8466c0) take the pointed-to arrays as slices and return
  false when a slice is shorter than the compared count, where the
  binary would read out of bounds; that input is unrepresentable in
  the port model, same class as the stride subsumption.
- No execution-risk flags were encountered. No PC use. Scratch:
  `~/workspace/openfallout3/step2-scratch-ra-guardcmp/`.
