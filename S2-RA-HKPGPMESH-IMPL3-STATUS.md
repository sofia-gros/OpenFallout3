# S2-RA-HKPGPMESH-IMPL3 — independent element re-audit (READ-ONLY) — FINAL

Scope audited: worktree A:\Project\openfo3-s2-w24 @ commit a37a7b1333e2148b93132b2c7bd1e93ebea52e07 (branch port/s2-w24, parent 5252ae3), 5 ledger-G145 rows (00e25ba0, 00e25cd0, 00e27400, 00e17010, 00e26010). Evidence basis per Improvement #8: twin-space — decomp-internal proof only (f3_decomp hkgpmesh.cpp bodies and helper definitions + ledger-G145 traces + literal constant definitions inside f3_decomp). No builds, no tests, no flips, worktree not modified (PC git read-only: log/show). Scratch: ~/workspace/openfallout3/step2-scratch-ra-hkpgpmesh-impl3/ (diff.txt, ledger-*.txt, base_geometry_mesh.rs, extract-26010-helpers.txt).

## Verdicts

| Row | Port item | Verdict |
|---|---|---|
| 00e25ba0 | create_edge_data_table | **PASS** |
| 00e25cd0 | ConstraintMesh::attach_edge_data | **PASS** |
| 00e27400 | release_edge_filter_map | **PASS** |
| 00e17010 | OffsetMesh::emit_offset_points | **PASS** |
| 00e26010 | ConstraintMesh::insert_constraint_segment | **PASS** |

## Structural checks

- Pure append verified: `git show --stat` = 1 file, +956/−0; the diff is a single hunk `@@ -4813,3 +4813,959 @@` appended after the final item of geometry_mesh.rs, with zero deletion lines. No existing (previously flipped) item was modified.
- Prior-flip safety: all 5 rows read 関数がない未実装 in audit/chunks/ledger-G145.tsv — none is already 合格.
- Naming grep over the diff (FUN_/DAT_/Cls_/GlobalObjectO2/param_/undefined, plus VA strings and decomp type names S00e*/EParams/EMesh): 0 hits in code and comments.
- Excluded rows genuinely absent: zero occurrences in the diff of any standing-exclusion VA or the IMPL3 lane's new exclusions (00e160f0, 00e275d0, 00e27850, 00e27b50, 00e24f70, 00e25f00, 00e23b50, 00e23800, 00e1b750, 00e1f360, 00e27c90, 00e1d960, 00e24850 — and likewise the brief's carried exclusions 00e14160…00e18a50). The added fn list contains only the 5 rows' items plus 00e26010's own helper family.

## Per-row element audit

### 00e25ba0 — PASS
Canon body (bodies/00e25ba0.cpp; ledger trace identical): allocate 0x10 table header, slots=0, capacity-state 0x80000000, count 0; masked capacity 0 < 0x407 → doubled to 0 → ≤ 0x407 → target 0x407; grow with 12-byte elements; release loop over slots beyond the new count runs 0 times (old count 0); slots 0..0x407 initialised empty (data 0, flags 0x80000000); bucket count set to 0x407; final loop over 0x3054 bytes (= 0x407 × 12) zeroes each 12-byte slot's second word. Cross-check against the Table definition in the same extract (hkgpmesh.cpp ~11160): the 0x10 allocation is {buckets array header (12 B), m_numItems} — the field canon sets to 0x407 is the buckets array's element count, and m_numItems stays 0. Port: `buckets.resize_with(0x407, Vec::new)`, `item_count: 0` (= m_numItems), empty data arena — exact observable equivalence; every bucket's element count is zero. Constants 0x407 / 12 / 0x3054 are literals in the decomp body itself.

### 00e25cd0 — PASS
Owner body (bodies/00e25cd0.cpp, 9 lines) matches the ledger trace counts (CALL FUN_00e25ba0; the find/insert/allocate/append sequence): if table absent → create (00e25ba0); find box; if missing → insert + pool-allocate data; appendOrReplace. A second, fuller definition of this same member inside the 00e26010 extract (ConstraintMesh::FUN_00e25cd0 with links/attachments fields) agrees element-for-element and was used as the primary check: keyA = (x<<15)+y, keyB likewise; hash = (keyA·0x3442a5) ^ (keyB·0x1958e9); bucket = hash % bucketCount; entry search by endpoint equality; on miss ++size, entry created, data = attachments.allocate(); append loop adds each input word only if not already present, in input order. Port `attach_edge_data` + `edge_data_vertex_key` + `edge_data_hash` reproduce every element, including insert-only `item_count += 1` (canon Table::insert does ++m_numItems; find does not). Hash multipliers verified as body literals: makeHash (hkgpmesh.cpp:11146-11150) `(va*3424933) ^ (vb*1661161)`; 3424933 = 0x3442a5, 1661161 = 0x1958e9. Vertex pack `(m_uiX << 15) + m_uiY` literal at the Vertex::pack definition. appendOrReplace body (hkgpmesh.cpp:11123): indexOf == −1 → AddBack — port's contains-check + push is the same.

### 00e27400 — PASS
Canon body (bodies/00e27400.cpp; ledger trace identical): if unk24c ≠ 0 → unk24c->FUN_00e25f00(0); holder interface virtual slot 2 called with (unk24c, 0x10); unk24c = 0. Port `release_edge_filter_map` preserves the guard, the order (destroy seam first, then release seam with size word 0x10), and the final clear. Exact.

### 00e17010 — PASS
Element-by-element against bodies/00e17010.cpp (identical to the in-file body at hkgpmesh.cpp:7744):
- tolerance = params.tolerance·value; offset scale = params.offset·value ✓.
- Nodes branch: point = scale·normal + position (all 4 SIMD lanes, port included) → query → if r > tolerance, point.w = |r|, append ✓.
- Faces gate: flag16 == 0 → return ✓ (port returns after the nodes branch).
- Per face: vector-is-ok at DAT_010141cc — literal definition verified: `extern const float DAT_010141cc = 0.0001f;` at hkgpmesh.cpp:9516 ✓ port passes 0.0001 to the seam.
- Pick index (9 >> 2i) & 3 ✓; base/pick component loop: first d with base < pick breaks; base > pick + linked edge (edges[i] & ~3) → skip edge ✓ port's skip flag is the goto's equivalent.
- Linked edge: neighbour vector-is-ok check ✓; dot via EVec::dot — definition verified at hkgpmesh.cpp:7709: `add_ss(shuffle(v,0xaa), add_ss(shuffle(v,0x55), v))` = z + (y + x) ✓ port computes other.z·face.z + (other.y·face.y + other.x·face.x); dot > angle → skip ✓; normal += neighbour (4 lanes) ✓.
- Determinant branch (flag14): rows = pick−base, third−base, across−base, where third = (0x12 >> 2i) & 3 vertex and across = linked.prev().start() ✓ port resolves exactly that vertex through the packed link; det < DAT_0104da4c → skip, with the floor verified literally: `extern const float DAT_0104da4c = 1.1920929e-7f;` at hkmatrix3.cpp:1215 (FLT_EPSILON); the port's 1.1920928955078125e-7f32 is exactly that f32 value (2^-23) ✓.
- Normalisation: z = sum3(normal²) — sum3 definition verified at hkgpmesh.cpp:7736: z + (y + x) ✓ port's squared[2] + (squared[1] + squared[0]); length = (float)sqrt((double)z) ✓ port f64 sqrt; inv = 1/length ✓.
- Distance: canon shuffle chain computes sqrt(j.z + (j.y + j.x)) in f32 ✓ port (products[2] + (products[1] + products[0])).sqrt().
- count = (int)(distance/spacing + 0.5) + 3, capped at 64 ✓; k = 0..=count ✓; fraction = flag17 ? 0.5 : (double)k/count ✓ port f64 division cast to f32, with the midpoint break after one iteration ✓.
- Sample point: (ones − t)·base + pick·t + scale·unitNormal — ones vector verified literally: `const __m128 DAT_010ec7f0 = {{1.0f, 1.0f, 1.0f, 1.0f}};` at hkpconstraintutils_gs_ehsc_nogs_noehsc_variant.cpp:248 ✓ port (1.0 − fraction) on all 4 lanes.
- Sample filter: delta = r − value; |delta| < tolerance → point.w = |r|, append ✓.

### 00e26010 — PASS
Full body compared against bodies/00e26010.cpp and the in-file body; helper family verified against its literal definitions in the same extract (hkgpmesh.cpp:16595–17123, saved as extract-26010-helpers.txt):
- orientRaw: shift by a, return −(by·cx − bx·cy) ✓ port wrapping arithmetic; orient/orientPoint/orientInput/orientVertices are the three literal wrappers ✓.
- allowed: vertical x=0 must not run down (ay<by → false), x=32767 must not run up; horizontal y=0 must not run left, y=32767 must not run right ✓ port exact, and the call site passes (x1,y1,x0,y0) as canon does ✓.
- compare (x then y), master (compare ≤ 0 || link invalid), canonical, constrained/set/clear/take on the canonical edge's bit (1 << index) ✓ all literal matches.
- canFlip: link valid + not constrained + orient(before.vertex, vertex, across.vertex) > 0 && orient(across.vertex, opposite.vertex, before.vertex) > 0 ✓ port's two orient_vertices calls in the same argument order.
- flipBase: start := across.start, other.start := back.start, other.bind(back.link), bind(across.link), back.bind(across), return prev() ✓ port (pre-capturing the two start vertices before mutation is order-safe — distinct slots).
- flip: take prev's flag, take link().prev()'s flag, flipBase, set taken flags on result.link().next() / result.next() ✓ exact.
- assign / assignSpecial / assignFailure: all three bodies are literally status + edge copy (assignFailure copies through a temporary — same effect); the final return's FUN_00e22c80 body (in the extract) is likewise status + edge copy. Port returning ConstraintResult{status, edge} directly is indistinguishable ✓. Every status/edge pair in the port was checked against canon: 9/null (identical endpoints), 6/null (location kind ≠ 2), 8/null (invalid inner edge), 1/inner (already constrained), 0/inner (both success paths), 8/null (disallowed border), 4/side, 4/side.next, 3/side (constrained fan crossings), 4/side.prev (apex mismatch), 9/null (source == target), 7/null (side off target line), 4/side (assignFailure, target vertex mismatch), 8/side (border-aligned pair), 4/inner.next (orient == 0), 4/side (orient < 0) — all match.
- Rotation/step loops before the side fan: while orient(inner) < 0 → inner = link().next(); while valid: prev orient > 0 breaks, else inner = prev.link(); invalid → 8 ✓.
- Fan loop: side = inner.next(); constrained checks with orientInput on side.vertex / side.end in order; side = side.link(); sign = orient(source, side.apex) with next/prev/apex-isEqual handling ✓ exact.
- Final walk: invalid/scan bookkeeping reproduced statement-for-statement, including flip → link → (scan ? link(next) with scan−− : prev), the post-scan link(next), and the invalid-branch apex walk (link(prev) chain, then prev, invalid−−); else invalid++ ✓.
- cache: row = ((y0+y1+y2)/3) >> 11, col likewise, cells[(row<<4)+col], visited = 1 ✓ port cache_triangle exact (integer division by 3 before the shift, as canon).
- optimize: canon's optimize() body and the inlined copy in the early success path are the same sequence — capture vertex/end, push next, prev, and (if linked) link.next, link.prev, process flips (FUN_00e25570), recover via FUN_00e24650 ✓ port optimize_edge used for both paths.

## Seams — all NON-BLOCKING

- 00e25ba0 heap allocation/growth absorbed into the owned bucket Vec: allocator substrate, same treatment as slices 1–2; canon's Alloc-failure → null-table path has no Rust-model counterpart (allocation is infallible in the port model). NON-BLOCKING.
- 00e25cd0 data-list pool allocation absorbed into the table arena: the allocate body is literally defined in the extract (PoolAlloc::allocate) and its only observable effect is a fresh empty EdgeData, which the port's fresh EdgeDataList reproduces. NON-BLOCKING.
- 00e27400 destroy seam (00e25f00, the excluded deleting-destructor substrate row) and the holder interface's virtual release slot 2: both are lifetime/allocator substrate outside the geometry scope; the port preserves the guard, call order, and the 0x10 size word exactly. NON-BLOCKING.
- 00e17010 three callback seams: the closest-distance query (implemented 00e16e50, different owner type — same seam slice 2 used for this callee), vector-is-ok (FUN_00c7f520, outside this unit; its tolerance argument 0.0001 is proven above), and the 3×3 determinant apply (FUN_00cd51c0, declared-only in this extract; only its scalar result is consumed, compared against the proven FLT_EPSILON floor). NON-BLOCKING.
- 00e26010 three seams: LocatePoint (the mesh's own member, a different owner from the implemented 00e24200; the port consumes only kind/edge, and kind ≠ 2 → status 6 matches canon), the flip-stack processing (implemented 00e25570, different owner type), and the 00e24650 walk/find (implemented on WalkMesh, threaded as a callback — the slice-1b precedent; walk_edge_to_vertex reproduces its border/naked-edge walk on this mesh's edge model). NON-BLOCKING.

## Notes

- No flagged tool results were encountered during this audit.
- The lane's hash-chain / cargo-check claims were not re-run (read-only audit; no builds or tests per brief).
