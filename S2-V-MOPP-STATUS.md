# S2-V-MOPP verification status

Lane: S2-V-MOPP (verification, read-only). Target: stack df1ab56 +
0b97247 (FIX1) on A:\Project\openfo3-s2-w26, branch port/s2-w26.
Scope actually present in that stack: hkpmoppdefaultassembler.cpp
(ledger G308: 49 missing + 1 data row) and hkpmoppdefaultsplitter.cpp
(ledger G312: 19 missing + 1 data row) — new module
crates/fo3_physics/src/mopp/{mod,assembler,splitter}.rs.
PC copies SHA-256 verified identical to the audited files
(assembler e542d633…, splitter 44c51412…, matching the FIX1 record).

State: **DONE 2026-12-05 — NOT flipped (verdict: NOT PASS).**

## ⚠ Brief mismatch (flagged for the coordinator)

The dispatch brief named canon files hkpmoppbvtreequeryaabb.cpp
(29 rows) and hkpmoppbvtreeaabbcollector.cpp (39 rows), ledgers
"G295/G296", and re-audit items for segmentQuery (00e47c30),
checkConsistentWithParent (00e472b0), queryAabbImpl (00e48570),
an f32::ln site, hit fraction 0.95 / shrink 0.99, and missing rows
00e47220 / 00e5ff70. **None of these exist in this project**: the two
filenames appear nowhere in audit/canon-index.tsv,
FUNCTION-INVENTORY*.tsv, f3_decomp sources, or units.json; the five
addresses are not function addresses in units.json (00e47c30 occurs
only as a decompiler class-name suffix in an unrelated file);
ledgers G295/G296 are actually hkpdefaultworldmaintenancemgr.cpp
and hkpcontinuoussimulation.cpp. No port code for those names exists
in w26 or any lane record, and there is no `ln`/log call and no
0.95/0.99 constant anywhere in the w26 diff. Those brief items were
therefore unauditable and are NOT claimed either way. The brief's
verdict scope (68 function rows + 2 data rows) and its item-2
constants do match the real w26 stack exactly, so verification
proceeded on the real scope (G308/G312 builder files).

## Independent element re-audit (vs ledgers G308/G312 + f3_decomp)

PASS on every element actually checked:
- classify_direction (00a866a0) — element-exact vs decomp
  ClassifyVec3Region: f64-promoted comparisons, branch order and all
  13 result codes (0,5,9,11,6,10,12,7,8 / 1,3,4 / 2) match.
- ResponseCurve::compute_response (00a89d40) — element-exact vs
  decomp FNVResponse::ComputeResponse: f64 midpoint displacement,
  denominator = difference + min(limit, difference) in f64, fallback
  on denominator ≤ 0, negative-amount → 0, square/fourth/eighth
  polynomial in f64, × magnitude.
- DifferenceScorer::score (00a89cb0 standalone form) — element-exact
  vs decomp FUN_00e0a6c0: f64 fabs of the integer difference, f64
  subtract/multiply with f32 store after each step, negative → 0,
  fourth power, × weight.
- SequentialSearch::search + score_one (00a891a0) — element-exact vs
  decomp FUN_00e09be0: epsilon gate (EPSILON > delta → inv = 1),
  window cap, expired-entry removal, trim-to-window loop, span < 16
  penalty with the FIX1 f64 widening `(f18 as f64 * FACTOR) as f32`
  (canon: `scorer->f18 * *(double*)&DAT_010ea5f8`), initial best,
  computeEnd window, score block (pos = rem + j, termA = j·countF·5·f08,
  termB = diffNorm·f0c, sum order s6c0 + s850 + termA + termB, cost =
  sum + base, best/cursor/out updates with low clamp), final list clear.
- quick_sort_elements (00a8a160) — Hoare partition, middle pivot,
  recurse-left / loop-right: exact vs decomp QuickSortElements.
- Constants — **all 12 verified by my own decode of Fallout3.exe**
  (.rdata, playercam-work copy): thresholds ±0.10000000149011612
  (0xdc0ac8/0xe00da8), square 2.9000000953674316 (0xe88640), fourth
  3.0 (0xdc8050), eighth 1500.0 (0xe05668), fallback f32 bits
  0x7dccccbf (0xe88648 — NOT FLT_MAX), midpoint 0.5 (0xdb7de8),
  difference 0.75 / 6.0 (0xdbe5e0 / 0xdd27a0), narrow-span factor
  −0.029999999329447746 (0xe88638), epsilon 0.0010000000474974513
  (0xdb7df0), initial best 10000000.0 (0xe85f90). All match the port.
- Naming: `grep -E 'FUN_|DAT_|Cls_|unk[0-9]'` over the three new
  files = zero matches (code and comments).

ONE element divergence found:
- SearchScorer::distance_score (the search-context form of the same
  canon body 00a89cb0) computes the adjustment in pure f32
  (`d -= OFFSET as f32; d *= SCALE as f32`, splitter.rs ~1518),
  where canon runs it in f64 with an f32 store after each step (the
  port's own standalone DifferenceScorer::score does it correctly).
  Constant values are identical and exact (0.75 / 6.0), so results
  can differ only in the last bit(s), amplified by the fourth power.
  This is the width note the RDATA lane flagged and FIX1 explicitly
  left unchanged. Under the 100% rule it is a named divergence on
  that row, not a PASS element.

Disclosed modelled items (lane status items 2–4) remain as the lane
stated — helper bodies absent from the canon units composed from
in-unit analogues, inferred callee mappings, and assemble()'s chunk
path merging into a fresh destination stream instead of the live
stream. Spot checks above found no contradiction, but these parts
are modelled, not element-proven; they are recorded, not claimed.

## Scoped build+test (PC, windowless)

Disk first: A: 109.96 GB / C: 32.65 GB free (floor 30 GB — OK).
CARGO_TARGET_DIR=A:\tmp\s2t-w26 (private), CARGO_BUILD_JOBS=6,
cargo = C:\Users\metal\.cargo\bin\cargo.exe.

- `cargo check -p fo3_physics` — **FAIL, exit 101, 9 errors**:
  - assembler.rs:1821 E0425 `assembler` not found in scope
  - assembler.rs:1177 E0308 expected u32, found i32
  - assembler.rs:1445 E0308 expected u32, found i32
  - splitter.rs:453 (×2), 455, 460, 466, 471 E0277 `[f32]` indexed
    by i32 (6 occurrences)
- `cargo test -p fo3_physics` — **FAIL, exit 101**, same 9 compile
  errors; **0 tests ran**.

## Verdict

**NOT PASS — rows NOT flipped.** The 68 function rows + 2 data rows
for hkpmoppdefaultassembler.cpp / hkpmoppdefaultsplitter.cpp stay
関数がない未実装 / データ差異 pending:
1. a fix lane for the 9 compile errors (itemized above), and
2. the distance_score f64-width fix (splitter.rs search-context
   scorer: apply OFFSET/SCALE in f64 with f32 stores, mirroring
   DifferenceScorer::score),
then an S2-V-MOPP re-run (build re-run + scoped re-audit of the
changed lines; the rest of this re-audit stands).
S2-V-MOPP done; verification slot released.
