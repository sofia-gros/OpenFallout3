# S2-W2-MOPP-RDATA STATUS

Lane: S2-W2-MOPP-RDATA (VM-side, binary-only, read-only). Resolves the
placeholder constants left by lane S2-W2-MOPP (commit df1ab56, w26) in
`crates/fo3_physics/src/mopp/{assembler,splitter}.rs`, itemized in
S2-W2-MOPP-STATUS.md "Unproven / blocked" item 1.

State: **COMPLETE — every assigned constant resolved from the binary
(2026-12-05).** No port code edited; a fix lane applies the values.
One extra placeholder found wrong in the same cluster
(SEARCH_INITIAL_BEST, item 12 below) — reported as a bonus finding.

## Evidence source

- Binary: `~/workspace/openfallout3/playercam-work/Fallout3.exe`
  (md5 `cca1519163124089e768cfe336c416a5`, PE32, image base 0x400000;
  .rdata VA 0x00d9b000 / file off 0x999a00, raw size 0x1aa800).
- Canon: f3_decomp `hkpmoppdefaultassembler.cpp` /
  `hkpmoppdefaultsplitter.cpp`; ledger traces G308 / G312.
  Real function VAs from `f3_decomp/build/units.json` (the decomp
  extern-name suffixes do NOT match the real operand addresses — the
  units.json symbol table gives the real ones, same lesson as the
  NISTREAM-RDATA lane):
  - direction classifier (canon `ClassifyVec3Region`, @fnv 0x00e06f20)
    @ VA **0x00a866a0**, size 287.
  - first response-curve body (@fnv 0x00e0a750) @ VA **0x00a89d40**,
    size 247.
  - second response-curve body (@fnv 0x00e0a850) @ VA **0x00a89e40**,
    size 247 (ledger G312 row 00a89e40).
  - difference scorer (@fnv 0x00e0a6c0) @ VA **0x00a89cb0**, size 138
    (ledger G312 row 00a89cb0).
  - sequential search (@fnv 0x00e09be0) @ VA **0x00a891a0**, size 942
    (ledger G312 row 00a891a0).
- Body-identity proof (from the search body's own call instructions):
  the search calls 0x00a89d40 for its scorer's base response
  (`call` @0x00a892e3), 0x00a89e40 for the candidate response
  (`call` @0x00a893f5), and 0x00a89cb0 for the distance score
  (`call` @0x00a89405). So the three scorer helpers the port modelled
  from the decomp's in-block reconstructions ARE these three bodies;
  where a decomp reconstruction spells a literal (fourth coefficient
  3.0; difference 0.75 / 6.0), the binary loads the pooled global with
  exactly that value — no conflict.
- Method: objdump disassembly of the five bodies; each constant's
  load/compare instruction gives the absolute address and width
  (`fld/fmul/fcomp QWORD` = f64, `DWORD` = f32); bytes at that address
  decoded from the file image with correct width. Full-binary operand
  scan for writes (see "Runtime state" below).
- Scratch (disassembly excerpts, value dump, xref scan):
  `~/workspace/openfallout3/step2-scratch-mopp-rdata/`
  (`disasm-classify.txt`, `disasm-response1.txt`, `disasm-response2.txt`,
  `disasm-diffscorer-standalone.txt`, `disasm-seqsearch.txt`,
  `values.txt`, `xref_scan.txt`).

## Resolved constants

### Assembler — direction classification (assembler.rs)

| # | Port constant | Canon global (units.json real VA) | Code site VA (instruction) | Data VA / file off / section | Width | Raw bytes | Value |
|---|---|---|---|---|---|---|---|
| 1 | `DIRECTION_THRESHOLD_HIGH` (placeholder 0.5) | `g_thresholdA` @0x00dc0ac8 | 0x00a866a6 `fld QWORD PTR ds:0xdc0ac8` in classifier @0x00a866a0 | 0x00dc0ac8 / 0x9bf4c8 / .rdata | f64 | `00 00 00 a0 99 99 b9 3f` | **0.10000000149011612** (= (f64)0.1f) |
| 2 | `DIRECTION_THRESHOLD_LOW` (placeholder −0.5) | `g_thresholdB` @0x00e00da8 | 0x00a866e7 `fcomp QWORD PTR ds:0xe00da8`; also `fld` @0x00a86705, `fcomp` @0x00a8679c | 0x00e00da8 / 0x9ff7a8 / .rdata | f64 | `00 00 00 a0 99 99 b9 bf` | **−0.10000000149011612** (= −(f64)0.1f) |

The thresholds are ±0.1, not ±0.5. The classifier compares each
component (f32 promoted) `> g_thresholdA` / `< g_thresholdB`, exactly
as the port's `classify_direction` uses HIGH/LOW — only the values
change.

### Splitter — response-curve polynomial + fallback (splitter.rs)

Both response bodies (@0x00a89d40 and @0x00a89e40) load the same five
globals; the candidate-response helper the search uses is the second
body itself (call @0x00a893f5), so one constant set serves all three
port use sites (`ResponseCurve::compute_response`,
`CurveParams::response`, `SearchScorer::response_for_candidate`).

| # | Port constant | Canon global (units.json real VA) | Code site VA (instruction) | Data VA / file off / section | Width | Raw bytes | Value |
|---|---|---|---|---|---|---|---|
| 3 | `RESPONSE_COEFF_SQUARE` (placeholder 0.0) | DAT_010ea600 @0x00e88640 | 0x00a89e04 `fmul QWORD PTR ds:0xe88640` (body 1); 0x00a89f04 (body 2) | 0x00e88640 / 0xa87040 / .rdata | f64 | `00 00 00 40 33 33 07 40` | **2.9000000953674316** (= (f64)2.9f) |
| 4 | `RESPONSE_COEFF_FOURTH` (3.0 from sibling literal) | DAT_01021928 @0x00dc8050 | 0x00a89dfc `fmul QWORD PTR ds:0xdc8050` (body 1); 0x00a89efc (body 2) | 0x00dc8050 / 0x9c6a50 / .rdata | f64 | `00 00 00 00 00 00 08 40` | **3.0 — CONFIRMED exact** |
| 5 | `RESPONSE_COEFF_EIGHTH` (placeholder 0.0) | DAT_010737c8 @0x00e05668 | 0x00a89e16 `fmul QWORD PTR ds:0xe05668` (body 1); 0x00a89f16 (body 2) | 0x00e05668 / 0xa04068 / .rdata | f64 | `00 00 00 00 00 70 97 40` | **1500.0** |
| 6 | `RESPONSE_FALLBACK_FACTOR` (placeholder f32::MAX) | DAT_010ea608 @0x00e88648 | 0x00a89dae `fld DWORD PTR ds:0xe88648` (body 1, denominator ≤ 0 branch); 0x00a89eae (body 2) | 0x00e88648 / 0xa87048 / .rdata | f32 | `bf cc cc 7d` | **3.402820170493728e+37** (f32 bits 0x7dccccbf — NOT f32::MAX) |
| 7 | `RESPONSE_MIDPOINT_FACTOR` (0.5, not a placeholder — verified anyway) | DAT_01011588 @0x00db7de8 | 0x00a89d55 `fmul QWORD PTR ds:0xdb7de8` (body 1); 0x00a89e55 (body 2) | 0x00db7de8 / 0x9b67e8 / .rdata | f64 | `00 00 00 00 00 00 e0 3f` | **0.5 — CONFIRMED exact** |

### Splitter — difference scorer (splitter.rs)

Used by the single binary body @0x00a89cb0, which serves both port
call shapes: `DifferenceScorer::score` (the standalone parameters
form) and `SearchScorer::distance_score` (the search calls this body
directly, @0x00a89405). The lane's inference from the sibling body is
**confirmed exactly** — the binary does not use immediates; it loads
these two f64 globals:

| # | Port constant | Canon global (units.json real VA) | Code site VA (instruction) | Data VA / file off / section | Width | Raw bytes | Value |
|---|---|---|---|---|---|---|---|
| 8 | `SCORE_DIFFERENCE_OFFSET` (inferred 0.75) | DAT_0101de30 @0x00dbe5e0 | 0x00a89cde `fsub QWORD PTR ds:0xdbe5e0` in scorer @0x00a89cb0 | 0x00dbe5e0 / 0x9bcfe0 / .rdata | f64 | `00 00 00 00 00 00 e8 3f` | **0.75 — CONFIRMED exact** |
| 9 | `SCORE_DIFFERENCE_SCALE` (inferred 6.0) | DAT_01034208 @0x00dd27a0 | 0x00a89cec `fmul QWORD PTR ds:0xdd27a0` | 0x00dd27a0 / 0x9d11a0 / .rdata | f64 | `00 00 00 00 00 00 18 40` | **6.0 — CONFIRMED exact** |

Arithmetic-width note (not a constant error): in the binary, the
adjustment runs in f64 on the promoted f32 value with an f32 store
after each step — which is what the port's `DifferenceScorer::score`
already does. The port's `distance_score` instead applies
`OFFSET as f32` / `SCALE as f32` in pure f32 arithmetic; the constant
values are identical (0.75f / 6.0f are exact), but last-bit rounding
can differ from the canon f64 path. Flagged for the verification
lane; no constant change needed for it.

### Splitter — sequential search (splitter.rs)

| # | Port constant | Canon global (units.json real VA) | Code site VA (instruction) | Data VA / file off / section | Width | Raw bytes | Value |
|---|---|---|---|---|---|---|---|
| 10 | `SEARCH_NARROW_SPAN_FACTOR` (placeholder 1.0) | DAT_010ea5f8 @0x00e88638 (decomp types the symbol `unsigned int`, but the binary reads a full qword there) | 0x00a8930d `fmul QWORD PTR ds:0xe88638` in search @0x00a891a0 (other operand = scorer field f18, `fld [ebp+0x18]` @0x00a8930a) | 0x00e88638 / 0xa87038 / .rdata | f64 | `00 00 00 e0 51 b8 9e bf` | **−0.029999999329447746** (= (f64)(−0.03f)) |
| 11 | `SEARCH_RANGE_EPSILON` (placeholder 0.0) | DAT_01017d00 @0x00db7df0 | 0x00a89225 `fld DWORD PTR ds:0xdb7df0`, compared @0x00a8922f (`if (DAT > delta) inv = 1`) | 0x00db7df0 / 0x9b67f0 / .rdata | f32 | `6f 12 83 3a` | **0.0010000000474974513** (= 0.001f, bits 0x3a83126f) |
| 12 | `SEARCH_INITIAL_BEST` (placeholder f32::MAX — BONUS finding, not in the assigned list) | DAT_010d51b0 @0x00e85f90 (read as `*(float*)&` in canon) | 0x00a8934e `fld DWORD PTR ds:0xe85f90` in search @0x00a891a0 | 0x00e85f90 / 0xa84990 / .rdata | f32 | `80 96 18 4b` | **10000000.0** (1e7f, bits 0x4b189680 — NOT f32::MAX) |

Item 10 sign/magnitude: the narrow-span "penalty" factor is
**negative** (−0.03 as an f64-promoted f32). The canon expression is
`penalty = (f64)scorer_f18 * −0.029999999329447746`, stored to the
f32 penalty field. The port currently computes
`scorer.f18 * SEARCH_NARROW_SPAN_FACTOR as f32`; with the resolved
value that cast yields −0.03f and an f32 multiply — the fix lane
should instead compute `(scorer.f18 as f64 * SEARCH_NARROW_SPAN_FACTOR) as f32`
to match the canon width path exactly.

## Runtime state / write scan

All twelve data addresses lie in .rdata (read-only section), so the
file values are the runtime values. Full-.text operand scan
(`xref_scan.txt`):

- MOPP-unique addresses: square coefficient 0x00e88640 — exactly 2
  operand occurrences binary-wide, both the `fmul QWORD` reads above;
  fallback 0x00e88648 — exactly 2, both the `fld DWORD` reads above;
  narrow-span factor 0x00e88638 — exactly 1, the `fmul QWORD` read
  above; eighth coefficient 0x00e05668 — 4 occurrences, the two extra
  ones are also reads (`fcomp QWORD` @0x00649777, `fdiv QWORD`
  @0x00ae6e7e).
- The remaining constants (±0.1, 0.5, 3.0, 0.75, 6.0, 0.001, 1e7) are
  compiler-pooled values shared by many functions binary-wide; every
  MOPP site above is a load/compare, and no store to any of these
  .rdata addresses exists (the section is not writable).
- No computed/immediate surprises: every assigned "constant" is a
  genuine pooled .rdata global in the binary (the difference-scorer
  pair included — the decomp sibling body's 0.75 / 6.0 literals are
  this body's pooled f64 globals with identical values).

## For the fix lane (crates/fo3_physics/src/mopp/, values only)

assembler.rs (lines 18–19):
- `DIRECTION_THRESHOLD_HIGH: f64 = 0.10000000149011612` (or `(0.1f32 as f64)`)
- `DIRECTION_THRESHOLD_LOW: f64 = -0.10000000149011612` (or `(-0.1f32 as f64)`)

splitter.rs (lines 12–26, 1556–1560):
- `RESPONSE_MIDPOINT_FACTOR: f64 = 0.5` — unchanged (confirmed).
- `RESPONSE_COEFF_SQUARE: f64 = 2.9000000953674316` (or `(2.9f32 as f64)`)
- `RESPONSE_COEFF_FOURTH: f64 = 3.0` — unchanged (confirmed exact).
- `RESPONSE_COEFF_EIGHTH: f64 = 1500.0`
- `RESPONSE_FALLBACK_FACTOR: f32 = f32::from_bits(0x7dcc_ccbf)`
  (= 3.402820170493728e+37; do NOT use f32::MAX)
- `SCORE_DIFFERENCE_OFFSET: f64 = 0.75` — unchanged (confirmed exact).
- `SCORE_DIFFERENCE_SCALE: f64 = 6.0` — unchanged (confirmed exact).
- `SEARCH_RANGE_EPSILON: f32 = 0.001`
- `SEARCH_NARROW_SPAN_FACTOR: f64 = -0.029999999329447746`
  (or `(-0.03f32 as f64)`), and change the penalty expression in
  `SequentialSearch::search` to
  `(self.scorer.f18 as f64 * SEARCH_NARROW_SPAN_FACTOR) as f32`.
- Bonus (same search cluster): `SEARCH_INITIAL_BEST: f32 = 10000000.0`.

Replace the placeholder/provenance comments on those constants with
the resolved provenance (binary .rdata addresses above). No logic
changes beyond the penalty-expression width fix noted for item 10.
