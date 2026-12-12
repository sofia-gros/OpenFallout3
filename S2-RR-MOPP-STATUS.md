# S2-RR-MOPP status — per-row RE-REVIEW of the MOPP scope after RULE VIOLATION #2

Lane: S2-RR-MOPP (VM, read-only review — no builds, no tests, no code
changes, NO flips; the coordinator applies re-flips from the certified
lists below).

Scope: the 70 MOPP rows flipped wholesale by S2-BATCH-2 (w26 @ 4970aad,
crate fo3_physics) and REVERTED to pending by the coordinator under
RULE VIOLATION #2 (rule-guard 2026-12-05 01:19 JST): 
hkpmoppdefaultassembler.cpp (ledger G308: 49 missing + 1 data row) +
hkpmoppdefaultsplitter.cpp (ledger G312: 19 missing + 1 data row).

Records read in full:
- S2-V-MOPP-STATUS.md (original independent verification; verdict was
  NOT PASS — its element PASS list is explicitly limited to "every
  element actually checked", and it carries the disclosure: helper
  bodies / inferred callee mappings / assemble()'s chunk path are
  "modelled, not element-proven; they are recorded, not claimed").
- S2-RA-MOPP-R-STATUS.md (scoped re-audit of the FIX2 commit 4970aad
  ONLY: the distance_score f64-width fix + the 9 compile fixes).
- S2-BATCH-2-STATUS.md (build/test PASS at w26 @ 4970aad: cargo check
  -p fo3_physics exit 0; cargo test 4 passed / 0 failed — this evidence
  STANDS and is not in question).
- S2-W2-MOPP-STATUS.md (implementation lane's UNPROVEN / INFERRED
  items 1–5, the source of the modelled disclosures).

Gate applied (unproven-marker gate, strict): a row re-flips ONLY if
the verification record proves EVERY element of that row by the
independent re-audit. Any row carrying unproven / modelled / disclosed
/ not-element-proven / spot-check-only items — or whose proof rests
only on the scoped FIX2 re-audit without full-body coverage — STAYS
PENDING. When in doubt, the row stays pending.

## Verdict summary

- **RE-FLIP: 5 rows** (all G312/G308 function rows whose complete body
  was element-audited by S2-V-MOPP, with the one divergence on
  00a89cb0 closed by FIX2 + S2-RA-MOPP-R PASS; build/test PASS at the
  same HEAD stands via S2-BATCH-2).
- **STAY PENDING: 65 rows** (of the 70 reverted).
- Enumeration note: ledger-G312.tsv carries 21 rows for
  hkpmoppdefaultsplitter.cpp (20 missing + 1 data), while every flip
  record (S2-W2-MOPP reconciliation, S2-BATCH-2, STEP2-STATUS) counts
  the flipped splitter scope as 19 missing + 1 data = 20. Exactly one
  G312 missing row was therefore never in the flipped set, but NO
  record identifies which one. The STAY-PENDING list below enumerates
  all 17 non-certified G312 ledger rows; one of them was never flipped
  (and so was never reverted). The coordinator should reconcile this
  one-row discrepancy when applying the lists. All 5 RE-FLIP rows are
  in the certainly-flipped set (named in S2-V-MOPP under their flipped
  addresses), so the discrepancy does not affect the re-flip list.

## (a) RE-FLIP list — 5 rows, every element proven

1. **G308 · 00a866a0** — ClassifyVec3Region (port: classify_direction).
   Proof: S2-V-MOPP — "element-exact vs decomp ClassifyVec3Region:
   f64-promoted comparisons, branch order and all 13 result codes
   (0,5,9,11,6,10,12,7,8 / 1,3,4 / 2) match"; its only inputs beyond
   the body, the direction thresholds ±0.10000000149011612, were
   verified by the verifier's OWN decode of Fallout3.exe .rdata
   (0xdc0ac8/0xe00da8). No modelled item in S2-W2-MOPP items 2–4 maps
   onto this leaf body (item 1 constants were resolved by the RDATA
   lane and independently re-decoded by S2-V-MOPP).
2. **G312 · 00a89d40** — FNVResponse::ComputeResponse (port:
   ResponseCurve::compute_response). Proof: S2-V-MOPP —
   "element-exact vs decomp FNVResponse::ComputeResponse: f64 midpoint
   displacement, denominator = difference + min(limit, difference) in
   f64, fallback on denominator ≤ 0, negative-amount → 0,
   square/fourth/eighth polynomial in f64, × magnitude"; all of its
   constants (square 2.9000000953674316, fourth 3.0, eighth 1500.0,
   fallback f32 bits 0x7dccccbf, midpoint 0.5) independently decoded
   from the binary by S2-V-MOPP. (The S2-W2-MOPP modelled note "scorer
   base response (mapped onto the response-curve row)" concerns a
   caller-side mapping in OTHER rows, not this body, which was audited
   directly against the decomp.)
3. **G312 · 00a89cb0** — scorer body FUN_00e0a6c0 (port:
   DifferenceScorer::score standalone form + SearchScorer::
   distance_score search-context form — one canon body, both forms in
   this row). Proof: S2-V-MOPP found the standalone form
   "element-exact" (f64 fabs of the integer difference, f64
   subtract/multiply with f32 store after each step, negative → 0,
   fourth power, × weight; constants 0.75 / 6.0 independently decoded)
   and named exactly ONE divergence in the whole body — the
   search-context form's pure-f32 adjustment. FIX2 (4970aad) fixed
   precisely that element, and S2-RA-MOPP-R re-audited it PASS,
   element-exact: `d = ((d as f64) − 0.75) as f32`,
   `d = ((d as f64) × 6.0) as f32`, negative clamp preserved inside
   the tag branch, surrounding elements (abs, × count_fraction,
   fourth power, × f10) confirmed present and untouched. Every element
   of the row is therefore covered by S2-V-MOPP + S2-RA-MOPP-R.
4. **G312 · 00a891a0** — sequential search FUN_00e09be0 (port:
   SequentialSearch::search + score_one). Proof: S2-V-MOPP —
   "element-exact vs decomp FUN_00e09be0: epsilon gate (EPSILON >
   delta → inv = 1), window cap, expired-entry removal,
   trim-to-window loop, span < 16 penalty with the FIX1 f64 widening,
   initial best, computeEnd window, score block (term order
   s6c0 + s850 + termA + termB, cost = sum + base, best/cursor/out
   updates with low clamp), final list clear"; its constants (epsilon
   0.0010000000474974513, initial best 10000000.0, narrow-span factor
   −0.029999999329447746) independently decoded by S2-V-MOPP. The
   expired-entry removal element is inside this audited body (the
   modelled "candidate-list expire/add" note in S2-W2-MOPP item 2
   concerns helper bodies as separate units, not this body's audited
   elements).
5. **G312 · 00a8a160** — QuickSortElements (port: quick_sort_elements).
   Proof: S2-V-MOPP — "Hoare partition, middle pivot, recurse-left /
   loop-right: exact vs decomp QuickSortElements." Leaf body; no
   modelled item maps onto it; no constants outstanding.

Build/test evidence for all 5: S2-BATCH-2 at w26 @ 4970aad — cargo
check -p fo3_physics exit 0, cargo test -p fo3_physics 4 passed /
0 failed (stands, per the guard's correction entry).

## (b) STAY-PENDING list — 65 of the 70 reverted rows

Reason codes:
- **[N]** Never individually element-audited: S2-V-MOPP records PASS
  only for the elements it actually checked (the 5 functions in
  section (a) + 12 constants + naming); this row is not among them,
  and S2-RA-MOPP-R covers only the FIX2-changed elements. Spot checks
  "found no contradiction" (S2-V-MOPP) — that is not element proof.
- **[M:name]** A named modelled / not-element-proven item from
  S2-W2-MOPP items 2–4 (carried into S2-V-MOPP's disclosure:
  "modelled, not element-proven; recorded, not claimed") maps onto
  this row.
- **[D]** File-scope data row: no element-level struct/union layout
  proof anywhere in the verification record (S2-V-MOPP audited
  functions and constants only).
- **[T]** Canon-VA twin row: the same canon body was proven under its
  sibling 00a8-series row address (section (a)); no record audits this
  row under its own address or establishes the twin mapping, so under
  the when-in-doubt rule it stays pending for the coordinator to
  confirm separately.
- **[F]** Proof rests only on the scoped FIX2 re-audit (changed
  elements) without full-body coverage — the gate's named case.

### G308 — hkpmoppdefaultassembler.cpp: 49 stay pending (of 50)

- 00a85e30 CopyOffsets — [N]
- 00a85e80 AlignRanges — [N]
- 00a85ee0 AppendChar — [N] + [M: stream grow/resize helper body
  (doubling, tail-anchored) absent from the canon units, composed]
- 00a85f10 PutBytePair — [N] + [M: stream grow/resize helper body]
- 00a85f60 FUN_00e06800 — [N] + [M: opcode-encoder byte/short/int
  forms mapped to the 2/3/5-byte value writers by tier order —
  inferred callee mapping]
- 00a85fe0 FUN_00e06880 — [N] + [M: opcode-encoder tier mapping
  inferred]
- 00a86080 WriteInt24 — [N] + [M: opcode-encoder tier mapping
  inferred]
- 00a86100 FUN_00e069a0 — [N] + [M: opcode-encoder tier mapping
  inferred]
- 00a861c0 FillWithPattern — [N] + [M: stream grow/resize helper body]
- 00a86210 FUN_00e06aa0 — [N]
- 00a86260 FUN_00e06af0 — [N] + [M: stream grow/resize helper body]
- 00a86290 FUN_00e06b20 — [N]
- 00a862c0 AdjustLimits — [N]
- 00a86330 WriteOp — [N] + [M: inferred callee mapping — property
  WriteOp mapped to encoder write_op with the item's assembled
  address]
- 00a863b0 FUN_00e06c40 — [N]
- 00a86420 WritePacket — [N]
- 00a86520 FUN_00e06db0 — [N]
- 00a86570 FUN_00e06e00 — [N]
- 00a86650 WriteOffsetDelta — [N] + [M: inferred callee mapping —
  size-delta write mapped to the tiered offset-value writer;
  terminal-reference flag passed as true (inferred)]
- 00a86af0 FUN_00e07040 — [N]
- 00a86b20 FUN_00e07070 — [N]
- 00a86c10 Recurse (MyTree) — [N] + [M: assembler callee families
  (indexing walk) composed from in-unit stand-in families]
- 00a86eb0 ComputeNodeBounds — [N] + [M: edge-range computation
  helper body modelled (identity)]
- 00a86fc0 FUN_00e07510 — [N]
- 00a87000 FUN_00e07550 — [N]
- 00a87130 FUN_00e07680 — [N] + [M: preCalcScale callee composed from
  the kd-scale-recursion stand-in family]
- 00a87650 FUN_00e07b90 — [N]
- 00a87710 FUN_00e07c50 — [N] + [M: calcChunkPoints callee composed
  from the chunk-sizing-walk stand-in family]
- 00a87770 FUN_00e07ca0 (Handler) — [N] + [M: assembleSubNodeIntoChunks
  callee composed from the chunked-assembly-walk stand-in family;
  assemble() chunk path — see 00a882d0]
- 00a87830 BuildRegion — [N]
- 00a882d0 FUN_00e08380 (code copy) — [N] + [M: assemble()'s chunk
  path merges into a fresh destination stream instead of the
  assembler's pre-existing live stream (S2-W2-MOPP item 4);
  calcTerminalIdsForChunks callee composed from stand-in family]
- 00a88610 FUN_00e08cc0 (Tree) — [N] + [M: chunked-assembly-walk
  callee family composed from stand-ins]
- 00a88a60 BuildScaledRanges — [N] + [M: preCalcScale callee composed
  from the kd-scale-recursion stand-in family]
- 00a88b00 FUN_00e09540 — [N] + [M: preCalcScale family composed]
- 00a88b90 FUN_00e095d0 — [N]
- (data row, no VA) file-scope data: struct/union layouts — [D]
- 00e06b50 AdjustLimits — [N] (canon-VA row; its 00a862c0 sibling is
  likewise unaudited)
- 00e06c20 E06C20Object::FUN_00e06c20 — [N]
- 00e06f20 ClassifyVec3Region — [T] (body proven under 00a866a0,
  section (a) item 1)
- 00e07040 S_00e07040_Min — [N]
- 00e07d60 S_00e07d60::FUN_00e07d60 — [N]
- 00e08040 TreeOptimizer::OptimizeTree — [N] (the interleaved
  optimizer; never element-audited)
- 00e08240 FUN_00e08240 — [N]
- 00e08320 __declspec row — [N]
- 00e08470 S_00e08470_Class::FUN_00e08470 — [N]
- 00e084f0 P154Tree::FUN_00e084f0 — [N]
- 00e08a60 BvBuilder::FUN_00e08a60 — [N]
- 00e09450 FUN_00e09450_cls::DestroyAudioBuffer — [N]
- 00e09640 FUN_00e09640_class::FUN_00e09640 — [N]

### G312 — hkpmoppdefaultsplitter.cpp: 16 stay pending of the 20 flipped (17 ledger rows listed; see the enumeration note in the summary)

- 00451790 FUN_00e09bd0 (vtable-slot write body) — [N] (also one of
  the candidates for the never-flipped 21st ledger row — unidentified
  in the records)
- 00a88e70 FUN_00e098b0 (MatchOwner) — [N] + [M: SplitBuilder
  compute-ranges helper bodies modelled]
- 00a88f30 FUN_00e09970 (order_axes_by_extent) — [F]: S2-RA-MOPP-R
  audited only the 6 FIX2 `as usize` index-cast sites in this body
  (type-level, element selection identical); the body's remaining
  elements (axes[]/weights[] assignments and arithmetic) were never
  element-audited by S2-V-MOPP. Scoped-FIX2-only proof without full
  coverage.
- 00a89160 FUN_00e09ba0 (sequential-search ctor) — [N] + [M:
  candidate-list expire/add helper bodies modelled]
- 00a89550 AllocateNode — [N] + [M: SplitBuilder allocate helper body
  absent from the canon units, structural, following in-unit
  analogues]
- 00a895f0 PopNode — [N] + [M: node-pool helper bodies structural /
  modelled]
- 00a89640 VisitNode — [N] + [M: SplitBuilder split-list helper
  bodies modelled]
- 00a89670 FUN_00e0a0a0 — [N]
- 00a89680 FUN_00e0a0b0 (QuadSplitter) — [N] + [M: SplitBuilder
  evaluate / split-list helper bodies modelled]
- 00a89840 FUN_00e0a270 (SplitBuilder) — [N] + [M: SplitBuilder
  allocate/evaluate/compute-ranges/split-list helpers modelled]
- 00a89b30 FUN_00e0a550 (hkProcessor) — [N] + [M: processor's
  tree-build entry is an injected callback — modelled, no canon body]
- 00a89e40 FUN_00e0a850 (FnvCurve) — [N] + [M: scorer base response
  mapped onto the response-curve row — inferred mapping]
- 00a89f40 FUN_00e0a950 — [N]
- 00a8a2c0 FUN_00e0acb0 — [N]
- (data row, no VA) file-scope data: struct/union layouts — [D]
- 00e0ab60 QuickSortElements — [T] (body proven under 00a8a160,
  section (a) item 5; also a candidate for the never-flipped 21st
  ledger row)
- 00e0ac80 FUN_00e0ac80_class::Construct — [N]

## (c) Counts

- Flipped by S2-BATCH-2 and reverted under RULE VIOLATION #2: **70**
  (G308 50 = 49 function + 1 data; G312 20 = 19 function + 1 data, per
  the flip records; ledger-G312 itself carries 21 rows for the file —
  one-row discrepancy flagged above).
- **RE-FLIP: 5** (00a866a0; 00a89d40; 00a89cb0; 00a891a0; 00a8a160).
- **STAY PENDING: 65** (G308 49 + G312 16 of the flipped set).
- No rows flipped by this lane; totals in STEP2-STATUS.md unchanged
  by this lane. The build/test PASS evidence at w26 @ 4970aad
  (S2-BATCH-2) stands for the re-flip rows.
