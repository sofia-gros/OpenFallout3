# S2-MOPP-FIX-2 — Status

- Lane: S2-MOPP-FIX-2 (implementation, PC builds)
- Started: 2026-12-05 21:32 JST
- Worktree: A:\Project\openfo3-s2-w26, branch port/s2-w26, tip d533961 (writer fix, RA-PASSed — writer logic NOT altered)
- Row: 00a87770 (ledger G308)
- Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe — MD5 verified cca1519163124089e768cfe336c416a5
- Spec: ~/workspace/openfallout3/S2-RA-MOPP-FIX-WRITESIZE-STATUS.md (elements 2 edge_range + 3 packet)
- Baseline: fo3_physics 11/0 at d533961
- Scratch: ~/workspace/openfallout3/step2-scratch-mopp-fix2/ (disasm: canon_a87330_tail.txt, branch.txt, solve.txt, counter.txt, caller1-3.txt, h1-h3.txt, sim_helpers.py)
- No tool result was flagged during this lane.

## Progress
- [x] Status file created (early)
- [x] RA record read; binary MD5 verified
- [x] Own disassembly: edge helper (full, both paths + tail), main row body, packet writer, Solve + its counter, branch writer, all three callers of the row body
- [x] Port current shapes recorded (below)
- [x] Conversion-helper identities proven by bit-level simulation (below)
- [x] Fix 1 edge_range implemented (both paths; MoppNode gained the two corner-distance fields in mod.rs)
- [x] Fix 2 packet wiring implemented (assemble_pre_step returns the solution; all four call sites wire it)
- [x] Tests added (9 new; expected values cross-checked against the bit-level helper simulation)
- [x] PC build/test — DONE 2026-12-05: cargo test -p fo3_physics, CARGO_BUILD_JOBS=2, private target A:\tmp\s2t-w26-moppfix2 (deleted after the run, W50). Result: 20 passed / 0 failed total (19 lib incl. all 9 new tests + 1 integration; doc-tests 0) — matches the pre-stated expectation (20/0). Telemetry: RAM free ~23.3 GB before and mid; A: 123.5 GB free, C: 34.9 GB free (30 GB floor ok). 5 pre-existing `unused mut` warnings, all in untouched code.
- [x] Commit: **e64b457d44397f978903674b4050b9bdc1454dc0** on port/s2-w26 (local only, NO push). Row: 00a87770. Tree clean after commit. Naming grep over the diff: no decompiler identifiers, no canon addresses in code/comments/tests.
- [x] Report (to parent agent)
- [ ] Report

## Port current shapes (at d533961, fetched fresh from PC; identical to RA scratch copy)
- `edge_range` (assembler.rs): identity stub — *lo = *hi = node index (usize in/out).
  `assemble_internal_node` feeds `write_branch_opcode(nodes[hi].code_offset,
  nodes[lo].code_offset, ...)` = the node's own code_offset twice.
- `edge_range_values` (region walk): separate stub returning (0,0) — a DIFFERENT
  row's function; out of this lane's scope, untouched.
- `assemble_pre_step`: calls `solve_child_scale(parent, child)` when
  `node.node_kind == 1`, discards the returned ScaleSolution; returns ().
- All four `assemble_internal_node` call sites (assemble_sub_node,
  size_subtree_for_chunks, assemble_sub_node_into_chunks, calc_chunk_points)
  pass `None` as packet; each already ran `assemble_pre_step` first and
  declared an unused `merge` ScaleSolution. `BytePacket` never constructed.

## Canon traces (own re-derivation from the binary)

### Edge helper (node, region, hiOut, loOut; this = assembler)
- Classification over the node's direction vector (node+0x60 target, 3 f32):
  for each axis i: if c != 0.0 { axis = i (last nonzero wins); numNonZero++;
  if c < 0.0 { numNegative++ } }. (Binary x-block uses lea edx,[edi+1],
  equivalent because both counters start at 0.)
- Node also carries two f32 corner distances at +0x64 (min) / +0x68 (max).
  PORT GAP: MoppNode has NO fields for these — this lane adds
  `min_corner_distance` / `max_corner_distance` (f32) to MoppNode (mod.rs).
- Region arg: +0x24 = shift (port: region node's bits_shift), +0x28.. = three
  i32 bases (port: range_bases). Assembler: +0x30.. = origin xyz f32,
  +0x3c = scale f32 (port: code_info.offset[0..4]).
- Single-axis path (numNonZero == 1):
  raw_lo = Quantize(min) , raw_hi = Quantize(max), where
  Quantize(dist) = float->int( float_round( (dist - origin[axis]) * scale ) )
  with float_round = helper A (float->float) and float->int = helper B.
  lo = clamp((raw_lo - base[axis]) >> shift); hi = clamp(((raw_hi - base[axis])
  >> shift) + 1); sar is arithmetic. Extra post-store `if lo < 0 { lo = 0 }`
  is unreachable after the clamp (noted, not reproduced as separate code —
  the clamp produces the same result).
- 3D path (numNonZero != 1, i.e. 0, 2 or 3):
  translated[i] = (f32) region base[i]; inv = f32(1.0 / scale);
  origin'[i] = translated[i] * inv + origin[i] (f32 ops);
  d = (f32)((dir[1]*origin'[1] + dir[0]*origin'[0]) + dir[2]*origin'[2]);
  cell = (f64)(1 << shift);
  lo_f = (min - d) * scale / cell; hi_f = (max - d) * scale / cell (x87/f64);
  stretch/norm: count==2 -> (1.4142135381698608, 0.5); count==3 ->
  (1.7320507764816284, 0.3333333432674408); else (1.0, 1.0) (f64 constants
  read from the binary's read-only data);
  lo_s = lo_f * stretch; hi_s = hi_f * stretch;
  if numNegative != 0 { lo_s += numNegative*255; hi_s += numNegative*255 }
  (f64 addition, after stretch, before norm);
  lo = clamp(helper C((f32)(lo_s * norm))); hi = clamp(helper C((f32)(hi_s
  * norm)) + 1).
- Clamp (both paths, both outputs): value <= 0 -> 0; value >= 0xff -> 0xff;
  else value. Outputs: *loOut = lo, *hiOut = hi (arg4 = lo, arg3 = hi).
- Row body feeds branch writer a1 = lo, a2 = hi (ledger ASN + binary push
  order agree), then size delta, terminal reference, cut codes, packet.

### Conversion helpers (proven by bit-level simulation, sim_helpers.py)
- Helper C (3D path, float->int): IDENTICAL to the port's existing
  `float_to_int_floor_carry_defect` — 0 mismatches over 20,029 values
  (incl. the negative defect bands -1.5 -> -1, -7.5 -> -4).
- Helper A (float->float): exact floor to float — 0 mismatches vs
  math.floor over 30,012 values.
- Helper B (float->int): trunc-style conversion; on the integral outputs
  of helper A it is the identity in range. Composition A+B therefore
  equals the port's existing `float_to_int_floor` (verified: A+B differs
  from helper C ONLY in the 9 negative defect-band cases of the sweep,
  exactly as the floor-vs-defect distinction predicts).

### Packet (row body + Solve + callers)
- Row body: `if (*flag) WritePacket(flag)`; packet writer emits the bytes
  at flag+0x10, +0x0c, +0x08, +0x04 in that order (= port BytePacket /
  write_packet exactly).
- Result struct: {ok@0, count@4, q[3]@8..0x10}. All three callers of the
  row body (optimizer / sizing / chunk paths — re-read at their call
  sites) pass a caller-local result initialised ok=false; each caller's
  pre-step forwards it to Solve when the node's kind is 1.
- Solve: ok := 0; counter returns budget n; if n > 0 it fills count/q and
  sets ok := 1 after the retry loop; if n <= 0 the child inherits the
  parent shift/origins and ok stays 0. Port `solve_child_scale` mirrors
  this: ok=true exactly when the initial budget > 0.
- Port wiring (this lane): `assemble_pre_step` now RETURNS the
  ScaleSolution; each of the four internal-node call sites builds
  BytePacket { byte04: count as u8, byte08/0c/10: quantized[0..2] as u8 }
  when solution.ok, else passes None — same gate as canon (kind-1 +
  positive budget, via the pre-step's existing conditions).

## Expectation (pre-stated BEFORE the test run)
Baseline fo3_physics 11/0 at d533961. New tests added by this lane: 9
(edge single-axis x2, edge projection x3, branch compact + single-step
bytes, packet wiring ok / not-ok via assemble_sub_node). Expected
post-run: 20 passed / 0 failed for `cargo test -p fo3_physics`.
