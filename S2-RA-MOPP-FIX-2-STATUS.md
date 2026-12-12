# S2-RA-MOPP-FIX-2 — Independent Re-Audit Status

- Lane: S2-RA-MOPP-FIX-2 (VM-side, read-only, no code/ledger changes)
- Scope commit: e64b457d44397f978903674b4050b9bdc1454dc0 on port/s2-w26 (parent d533961, the RA-PASSed writer fix)
- Row: 00a87770 (ledger G308)
- Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe — MD5 verified cca1519163124089e768cfe336c416a5
- Diff fetched fresh via git show on the PC worktree; blob identity verified:
  assembler.rs 3c05c2b -> 2d21ac4 (pre-blob = the writer fix's post-blob, so the
  writer is the unaltered base; the diff contains no write_size_value changes),
  mod.rs 1d15401 -> 6dd37cd. 2 files, +375/-31.
- No tool result was flagged during this lane.
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-mopp-fix2/
  (diff_raw.txt, my_a87330.txt, my_helpers.txt, my_a86420.txt, my_a86b20.txt,
  my_a87770.txt, my_mopp_range.txt, sim_mine.py)

## Verdict: PASS (row 00a87770 flippable) — with one other-rows follow-up named under Element 2

### Element 1 — edge_range (canon 0xa87330): PASS
Re-derived from the binary with my own objdump trace of 0xa87330:
- Classification: direction pointer at node+0x60; per-axis nonzero test,
  axis register overwritten per nonzero component (last nonzero wins),
  negative counter incremented per negative component. Port loop matches.
- Dist inputs: flds node+0x64 / node+0x68 at 0xa873db/de, before the path split.
- Single-axis path: (dist - origin[axis]) and * scale each rounded to f32
  (fstps after fsubs/fmuls), then helper A (0x954ba0) then helper B (0x954d20);
  raw values minus base[axis] (region+0x28), sar by shift (region+0x24,
  arithmetic), hi + 1 after the shift, both clamped (<=0 -> 0, >=0xff -> 0xff,
  via jg/jl structure). Port: float_to_int_floor of the f32 product,
  (raw - bases[axis]) >> shift (Rust i32 >> is arithmetic), clamp_edge_value,
  +1 on hi before clamp. Match on every element.
- 3D path: origin'[i] = (f32)base[i] * (1/scale) + origin[i], all f32 ops
  (fildl -> fstps, fmuls, fadds, fstps); projection accumulated as
  ((dir[1]*o'[1] + dir[0]*o'[0]) + dir[2]*o'[2]) with a single final f32
  store — port's f64 accumulation in the same operand order with one cast
  matches the spec's prescribed semantics; cell = (f64)(1 << shift) via
  shl + fildl = port's wrapping_shl -> f64; lo_f/hi_f = (dist - d) * scale /
  cell in f64; constants read from the binary's read-only data and
  BIT-EXACT vs the port literals (0xdc0ac0 = 1.4142135381698608,
  0xdb7de8 = 0.5, 0xe88620 = 1.7320507764816284,
  0xe01ae8 = 0.3333333432674408); numNegative * 255 (imul + fildl) added
  in f64 AFTER the stretch multiply and BEFORE the norm multiply, as in
  the port; outputs = clamp(helper C((f32)(value * norm))), hi + 1 after
  conversion, before clamp. Stretch/norm multiplication order for count 3
  was tested for observability: 0 differences over the 39,768-value sweep
  after the f32 cast + helper C, so the port's order is observably exact.
- Converter identity claim INDEPENDENTLY VERIFIED by bit-level simulation
  (sim_mine.py: my own transcriptions of helpers A/B/C from the
  disassembly, swept over 39,768 values — structured grid + defect-band
  shapes + 60k random bit patterns):
  * Helper A == exact floor-to-float: 0 mismatches.
  * A then B == floor: 0 mismatches -> the single-axis composition is
    exactly the port's float_to_int_floor.
  * Helper C == the port's float_to_int_floor_carry_defect: 0 mismatches.
  * C != floor in exactly 11,280 sweep cases, ALL negative and ALL inside
    the defect bands (magnitude in (2^k - 1, 2^k) or < 1), 0 outside —
    so A+B and C differ ONLY on the negative defect-band cases, exactly
    as the impl lane claimed (spot checks: C(-1.5) = -1 vs floor -2;
    C(-7.5) = -4 vs floor -8; C(-2.5) = -3 = floor).

### Element 2 — corner-distance fields: carrier CONFIRMED; writers belong to OTHER rows
- Canon: 0xa87330's dist inputs are the node's +0x64 (min) / +0x68 (max)
  fields — confirmed in my trace. The port's new MoppNode fields
  min_corner_distance / max_corner_distance are the right carrier.
- Canon writers are DIFFERENT functions from this row's: the node
  splitter (~0xa894ab-0xa894bc stores +0x64/+0x68 floats together with
  the +0x60 direction pointer when a node is split) and a node-init
  function (~0xa89621-0xa8962d stores a constant to +0x64 while zeroing
  node fields). Neither is 0xa87770 or its helper.
- Port writers: NONE in production code. git grep at e64b457 finds the
  fields only at the mod.rs declaration, the edge_range reads
  (assembler.rs:1191-1192), and test constructors (assembler.rs:2889-90,
  2980-81). Production nodes therefore carry the 0.0 defaults today.
- Judgement: this does NOT make this row's implementation incomplete —
  edge_range is a faithful implementation of the canon helper over the
  fields, and populating them is the splitter / node-init rows' scope
  (the port's splitter predates these fields existing on MoppNode).
  Named follow-up for the parent: the port's splitter and node-init
  rows need a revisit to write min/max_corner_distance, otherwise
  production edge_range operates on 0.0 distances end-to-end. That gap
  is owned by those rows, not by this commit.

### Element 3 — packet wiring: PASS
- Canon re-derived by me: Solve 0xa86b20 zeroes the result ok byte
  unconditionally, calls the counter 0xa86af0, and only when n > 0 fills
  count (result+4) / quantized (result+8..0x10) and sets ok := 1 at
  0xa86be6; n <= 0 inherits parent shift/origins with ok left 0. The
  port's pre-existing solve_child_scale mirrors this (ok = initial
  budget > 0, count capped at 4 as in canon at 0xa86b47-51).
- Row body 0xa87770: cmpb $0,(flag); je skip; call WritePacket
  (0xa877fa-0xa87802) — emits iff the result ok byte is set. All three
  binary callers (0xa87cab, 0xa88031, 0xa88600) push a pointer to a
  caller-local result struct (verified in the call windows).
- WritePacket 0xa86420 (my disassembly): emits the bytes at flag+0x10,
  +0x0c, +0x08, +0x04 in that order. Port BytePacket::write_packet calls
  add_code in the order byte10, byte0c, byte08, byte04 — match.
- Port wiring in the diff: assemble_pre_step now returns the
  ScaleSolution (ScaleSolution::default(), not ok, for non-kind-1
  nodes; solve only runs for node_kind == 1 — same gate as canon's
  callers); all four internal-node call sites (assemble_sub_node,
  size_subtree_for_chunks, assemble_sub_node_into_chunks,
  calc_chunk_points) build packet_from_solution(&solution) and pass
  packet.as_ref(); no production call site still passes None.
  packet_from_solution: Some(BytePacket { byte04: count as u8,
  byte08/0c/10: quantized[0..2] as u8 }) iff solution.ok — matches the
  canon Result struct layout {ok@0, count@4, q[3]@8..0x10}.

### Element 4 — unreachable-clamp note: claim VERIFIED
Single-axis path: lo passes through the clamp block (0xa8745a-0xa8746f)
into [0, 0xff] BEFORE the store at 0xa87489, so the post-store
`if (*lo_out < 0) *lo_out = 0` at 0xa8748d-0xa87496 can never fire.
The port's clamp-only reproduction is result-identical.

### Naming grep (over the diff)
No FUN_/DAT_/Cls_/GlobalObjectO2 (zero matches); no canon VAs in
code/comments/tests (pattern grep for 0x00a8xxxx-style addresses: zero
matches; only tier/test constants such as 0xff, 0x100 appear). Clean.

### Tripwire
Impl record states fo3_physics 11/0 -> 20/0 (+9). The diff contains
exactly 9 new #[test] functions with the recorded names (5 edge_range,
2 branch-form, 2 packet-wiring) and no other test changes; 11 + 9 = 20
matches the record's PC run result (19 lib + 1 integration). Confirmed
from diff + record (suite not re-run by this read-only lane).
