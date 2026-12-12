# S2-RA-MOPP-FIX-WRITESIZE — Independent Re-Audit Status

- Lane: S2-RA-MOPP-FIX-WRITESIZE (VM-side, read-only, no code/ledger changes)
- Started: 2026-12-05 21:26 JST; completed same day
- Scope commit: d533961e431eb03e628333d3c8bf66e3aaa03388 on port/s2-w26 (parent 6748c18), worktree A:\Project\openfo3-s2-w26
- Row: 00a87770 (MOPP, ledger G308)
- Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe — MD5 verified cca1519163124089e768cfe336c416a5
- No tool result was flagged during this lane.

## Progress
- [x] Status file created
- [x] Impl record + canon PEND record read
- [x] Diff fetched fresh via git show; blob identity verified (pre 863fa8a2f6df8bfc4b7a31c4481c2273d2dd9455 -> post 3c05c2be3075f3937d3f44fac2daf7564336b083, matches diff header; 1 file, +53/-1)
- [x] Canon WriteSize writer at 0xa864e0 + helpers 0xa85f10/0xa85f60/0xa86100 re-derived from binary
- [x] Element 1: writer fix judged — PASS
- [x] Element 2: edge_range (canon helper 0xa87330) judged — MISMATCH (upgraded from UNPROVEN)
- [x] Element 3: packet judged — MISMATCH (upgraded from UNPROVEN)
- [x] Naming grep over diff — clean
- [x] Tripwire: fo3_physics 8/0 -> 11/0 (+3 tests) confirmed from diff/record (suite not re-run; read-only lane)

## Verdicts

### Element 1 — writer fix: PASS
Canon 0xa864e0 re-derived from the binary: value in eax, UNSIGNED tiers
(`jae`): <0x100 -> pair helper 0xa85f10 with opcode 9; <0x10000 ->
three-byte helper 0xa85f60 with opcode 0xa; else int helper 0xa86100
with opcode 0xb. Helpers re-derived: pair writes [value byte, opcode]
(2 bytes); three-byte writes [v lo, v hi, opcode] (3 bytes); int writes
[v b0..b3, opcode] (5 bytes) — value bytes first, opcode last in every
form. Port's new `write_size_value` uses identical tiers (u32 compares),
opcodes and the pre-existing helpers (write_byte/short/int_value_op),
whose encodings match the canon helpers exactly. Call site re-derived
from canon body 0xa87770: delta = [third+0x34] - [second+0x34], `sub`
then `je` skip when zero; port: `nodes[third].size_field -
nodes[second].size_field` (i32, mod.rs:161), `if difference != 0`,
`write_size_value(difference as u32)` — raw-bit pass to the unsigned
tiers matches canon passing eax. `write_offset_value` is untouched by
the diff and keeps its other call site in `write_property_ops`
(assembler.rs:1002); its tiers (0x30/0x50/0x51/0x52/0x53) match canon
0xa86570's inlined tiers re-read this lane.

### Element 2 — edge_range: MISMATCH (proven divergence; was UNPROVEN)
Canon helper 0xa87330 re-derived: classifies the node's direction
vector (+0x60 floats) for a dominant axis, then computes TWO clamped
quantized integers in [0,0xff] from the assembler's scale fields and
the region node's fields (+0x24 shift, +0x28 per-axis base) — single-
axis path (round/floor helper pair, sar shift, +1 on the upper value)
or the full 3D projection path. In canon 0xa87770 the outputs are
written through out-pointers into the caller's arg slots and fed as
a1/a2 to the branch writer 0xa87130, which EMITS them as bytes
(AppendChar a1, a2 in the compact form) and selects its single-step
form on `a2 - a1 == 1`. The port's `edge_range` is an identity stub
(lo = hi = first), so the branch writer is fed
`nodes[first].code_offset` TWICE: the pair is always equal (the
a2-a1==1 form is unreachable from this call site) and the emitted
bytes are a stale stream position instead of the quantized edge
values. Constructible distinguisher: any internal node whose canon
edge outputs differ (the generic single-axis case) — canon emits the
quantized pair / takes the single-step form, the port emits
(code_offset, code_offset). Exercised on this row's unconditional
path (edge_range is called for every internal node).

### Element 3 — packet: MISMATCH (proven divergence; was UNPROVEN)
Canon 0xa87770: `if (*flag) WritePacket(flag)` — flag = arg4 pointer.
Binary WritePacket 0xa86420 emits the bytes at flag+0x10, +0x0c, +0x08,
+0x04 in that order (exactly the port's BytePacket field order). All
three binary callers of 0xa87770 (0xa87cab optimizer path, 0xa88031
sizing path, 0xa88600 chunk path) pass a pointer to a caller-local
Result struct {ok@0, count@4, q[3]@8..0x10} initialised ok=false; each
caller's pre-step forwards it to Solve when the node's kind is 1.
Binary Solve 0xa86b20 re-derived: ok byte := 0; if counter 0xa86af0
returns n > 0, it fills count/q and sets ok := 1 (0xa86be6). So canon
emits the 4 packet bytes on this row's paths whenever a kind-1
internal node's shift budget is positive. The port computes the exact
analog (`solve_child_scale` returns ScaleSolution {ok, count,
quantized[3]}) inside `assemble_pre_step` but DISCARDS the return
value (assembler.rs:1194 statement call; `assemble_sub_node` even
declares an unused `merge` ScaleSolution), and all four
`assemble_internal_node` call sites (1242, 1547, 2262, 2348) pass
`None`; `BytePacket` is never constructed anywhere in the file.
Distinguisher: any kind-1 internal node with positive shift budget —
canon emits 4 packet bytes after the cut codes, the port emits none.

## Row disposition
NOT flippable to PASS. Element 1 (the original proven MISMATCH) is
fixed and verified. Elements 2 and 3 are now both proven MISMATCH, so
row 00a87770 remains MISMATCH overall. Remaining fixes needed:
1. edge_range: implement the canon 0xa87330 computation and feed its
   two int outputs to write_branch_opcode in place of
   nodes[hi/lo].code_offset.
2. packet: wire the pre-step's ScaleSolution into assemble_internal_node
   as a BytePacket (byte04 = count, byte08/0c/10 = quantized[0..2])
   gated on ok, at the internal call sites, instead of None.

## Naming grep (over the diff)
No FUN_/DAT_/Cls_/GlobalObjectO2 (grep exit 1, zero matches); no canon
VAs in code/comments/tests (only tier constants / test values such as
0x100, 0x10000, 0x12345678). Clean.

## Tripwire
Impl record states fo3_physics (w26 lineage) 8/0 -> 11/0. Diff
contains exactly 3 new #[test] functions with the recorded names
(size_value_byte_tier_below_0x100, size_value_short_tier_from_0x100_to_
0xffff, size_value_int_tier_from_0x10000) pinning the 0xFF/0x100 and
0xFFFF/0x10000 boundaries plus interior (0x40, 0x1234, 0x12345678) and
saturated (0, 0xFFFFFFFF) values; no other test changes; 1 file
+53/-1. Record and diff agree exactly. (Suite not re-run by this
read-only lane.)

Scratch: ~/workspace/openfallout3/step2-scratch-ra-mopp-writesize/
(diff.txt, assembler_new.rs, canon_a87770.txt, canon_a87330.txt,
disx.py, scan_calls.py)
