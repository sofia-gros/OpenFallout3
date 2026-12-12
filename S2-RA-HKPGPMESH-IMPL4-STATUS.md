# S2-RA-HKPGPMESH-IMPL4 — independent element re-audit (READ-ONLY) — FINAL

Scope audited: worktree A:\Project\openfo3-s2-w24 @ commit ae878d02e6396c9317b5dfafbec4865c399b81f6 (branch port/s2-w24, parent a37a7b1), 4 ledger-G145 rows (00e1a7a0, 00e1aec0, 00e1ce10, 00e24b70). Evidence basis per Improvement #8: twin-space — decomp-internal proof only (f3_decomp hkgpmesh.cpp bodies and helper definitions + ledger-G145 traces + literal constant definitions inside f3_decomp). No builds, no tests, no flips, worktree not modified (PC git read-only: log/show/diff --numstat). Scratch: ~/workspace/openfallout3/step2-scratch-ra-hkpgpmesh-impl4/ (append4.rs, geometry_mesh_new.rs, trace-*.txt).

Diff access note: direct scp from this VM is not permitted (connection refused by the sandbox; only the ssh-pc.sh proxy works), so the appended code was audited from the lane's own scratch copy, bound to the commit by two independent checks: (1) PC `git diff --numstat a37a7b1 ae878d0` = `825 0 crates/fo3_physics/src/geometry_mesh.rs` (single file, pure append); (2) the scratch final file geometry_mesh_new.rs hashes to SHA-256 8a9cab8c40dba022c0f6d9347b7a87ac06bf9f74da39bb27bacc5be4e06c77d5 — exactly the lane's claimed committed LF hash — and splits exactly as base_lf.rs (5,771 lines, byte-identical prefix) + append4.rs (825 lines). The audited append is therefore the committed append.

## Verdicts

| Row | Port item | Verdict |
|---|---|---|
| 00e1a7a0 | ButterflyMesh::split_butterfly_vertices | **PASS** |
| 00e1aec0 | SplitHullMesh::split_overlapping_faces | **PASS** |
| 00e1ce10 | WeldMesh::build_from_geometry | **PASS** |
| 00e24b70 | LayerMesh::assign_region_layers | **PASS** |

## Structural checks

- Pure append verified: PC git numstat +825/−0, one file; local split check confirms the first 5,771 lines of the final file are byte-identical to the parent file and the last 825 lines are exactly the audited append. No existing (previously flipped) item was modified.
- Prior-flip safety: all 4 rows read 関数がない未実装 in audit/chunks/ledger-G145.tsv (totals 93 合格 / 62 関数がない未実装 / 4 現代化層) — none is already 合格.
- Naming grep over the append (FUN_/DAT_/Cls_/GlobalObjectO2/param_/undefined, plus any VA string `00e[0-9a-f]{5}`): 0 hits in code and comments.
- Excluded rows genuinely absent: the append contains no VA strings at all, and its fn list contains only the 4 rows' items plus their own helper families (append_vertex/butterfly_edge_link, layer_edge_*, split_plane_dot/split_sum3/split_length/split_area, WeldEdgeHash + weld bind/unbind/release helpers). Zero occurrences of any standing exclusion from the IMPL4 brief (00e24850, 00e14160, 00e142d0, 00e15020, 00e150e0, 00e22050, 00e21e00, 00e22d80, 00e24de0, 00e247a0, 00e23a10, 00e23d70, 00e14620, 00e13fa0, 00e175b0, 00e1d900, 00e22de0, 00e21e30, 00e18a50, 00e160f0, 00e275d0, 00e27850, 00e27b50, 00e24f70, 00e25f00, 00e23b50, 00e23800, 00e1b750, 00e1f360, 00e27c90, 00e1d960) or of the lane's new exclusions (00e1b820, 00e1de00, 00e1f4e0, 00e21100, 00e27df0).

## Constants — literal definition sites independently verified

- Weld bucket count 0x2000: body literal, `edges.setBucketsCount(0x2000)` at hkgpmesh.cpp:13760 ✓ port `set_bucket_count(0x2000)`.
- Edge hash: `((a * 45564901) ^ (b * 95564881)) % 5564887` at hkgpmesh.cpp:13612 (hashOf, with the a>b swap before it) ✓ port `hash_of` identical, including the swap and wrapping arithmetic; bucket index `(unsigned)hash % bucketCount` (hkgpmesh.cpp:13638) ✓ port `(hash as u32 as usize) % len`. Canon hashes vertex *pointers*; the port hashes slot ids — the hash only selects a bucket and find/insert use the same hash plus unordered-pair equality, so the grouping behaviour is identical (same treatment as the slice-1–3 identity hashes).
- Tolerance 0.0001f: `extern const float DAT_010141cc = 0.0001f;` at hkgpmesh.cpp:9516 ✓ port `let tolerance: f32 = 0.0001` in split_overlapping_faces, loaded from this constant in canon (16512).
- Area floor DAT_01032980: hkgpmesh.cpp declares it `extern double` (its 00e1aec0 extract, line 16466) and the **only** literal definition of that address anywhere in f3_decomp/src is `static const double DAT_01032980 = double(1e-4f);` at hkgpconvexhull_gs_ehsc_nogs_noehsc_variant.cpp:8248 (verified by a tree-wide grep for `DAT_01032980 =` — one hit). The globals are address-keyed (0x01032980), so this is the same constant, not a namesake. Port compares `split_area(...) as f64 > f64::from(1e-4f32)` — f64::from(1e-4f32) is exactly double(1e-4f) ✓.
- Ones vector DAT_010ec7f0: `const __m128 DAT_010ec7f0 = {{1.0f, 1.0f, 1.0f, 1.0f}};` at hkpconstraintutils_gs_ehsc_nogs_noehsc_variant.cpp:248 ✓ port `(1.0 - t)` on all 4 components.
- Region sentinel 4095 and initial layer −1: body literals at hkgpmesh.cpp:11051/11057 ✓ port exact.
- Vector-is-ok tolerance in 00e1ce10: `plane.FUN_00c7f520(1e-4f)` is a body literal (13828) ✓ port `vector_is_ok(&plane, 1e-4)`.
- Zero secondary vector DAT_01267e30: port `[0.0; 4]`; the zero value was proven in slices 1–3 and is carried here (its definition site is outside this slice's extracts; not re-derived).

## Per-row element audit

### 00e1a7a0 — PASS
Against the body at hkgpmesh.cpp:13271–13316 (ledger trace identical) and the Edge/VertexList definitions in the same extract (13175–13232):
- Zero all vertices' reference counts in list order; then per triangle ++ each of its 3 vertices' counts ✓ port's two head-walk loops.
- Fan walk: do { AddBack(e); e = e.prev().link() } while (e.isValid() && e.uid() != start.uid()) — Edge prev = (0x12 >> 2i) & 3, link decodes the packed link word ✓ port loop with link(prev()) and the packed-identity comparison (port `packed()` is an injective slot-based packing; only equality/validity are consumed, as canon consumes uid equality).
- If the walk ends invalid: for (e = start.link().next(); e.isValid(); e = e.link().next()) AddBack(e) — next = (9 >> 2i) & 3 ✓ port exact.
- If fan size < reference count: nv = append(copy of data) — VertexList::append inserts at the list head and copies the data ✓ port append_vertex (head insertion, data copy); original count −= fan size, both copies' operation tag = argument, nv count = fan size, each fan edge's start vertex := nv, splits++ ✓ port statement-for-statement.
- Report only if splits ≠ 0, return splits ✓ port.

### 00e1aec0 — PASS
Against the body at hkgpmesh.cpp:16511–16595 and the helper definitions at 16468–16506 in the same extract:
- splitPlaneDot: canon computes (pz·planez + plane.w) + (py·planey + px·planex) via the shuffle chain at 16480–16485 ✓ port `(point[2]*plane[2] + plane[3]) + (point[1]*plane[1] + point[0]*plane[0])` — same order.
- splitSum3 = z + (y + x) ✓; splitLength = sqrt of splitSum3 of the squares (the w square is computed but never enters sum3) ✓ port identical.
- splitArea: canon's shuffle cross at 16500–16502 equals cross(ab, ac) component-for-component; the port computes cross(ac, ab) — the exact negation — but splitArea's only result is splitLength of that cross, so the returned area is identical ✓.
- Pass loop `for (pass=0; pass<1; ++pass)` with pass=−1 assigned after any split case (restart, remaining pairs of the pass still processed) ✓ port while-loop with pass=−1 then +=1.
- Pair handling: swap when b carries firstTag; skip unless a=firstTag ∧ b=secondTag; skip unless splitArea(b) > DAT_01032980 (proven above); skip unless overlap ✓ port in the same order.
- Distances zeroed when |d| ≤ tolerance; intersections (ones − t)·pᵢ + t·pᵢ₊₁ with t = dᵢ/(dᵢ − dᵢ₊₁) broadcast to all lanes ✓ port all 4 components.
- Mask = sign bits of d0·d1 / d1·d2 / d2·d0 (1/2/4); endpoint-distance prune (either endpoint within tolerance clears the bit); on-plane prune (any surviving edge with |planeDot| > tolerance zeroes the whole mask and breaks) ✓ port exact.
- Switch: cases 1, 2, 3, 4, 6, 5 call split-edge on (b,0)/(b,1)/(b,0 then result.prev() with intersection 1)/(b,2)/(b,1 then prev, intersection 2)/(b,2 then prev, intersection 0) ✓ port match arms in the same shapes; case 0 continues; default reports and continues **without** resetting pass ✓ port.
- End: flag101 = 0 ✓ port split_flag = false; the pairs-array free at 16592–16594 is allocator substrate absorbed into the owned Vec.

### 00e1ce10 — PASS
Against the body at hkgpmesh.cpp:13754–13846 and the EdgeHash/Link definitions at 13561–13656 in the same extract:
- Vertex phase: transform apply → collector (vertex, weld tolerance) → AABB via calcAabb (extents = tolerance on all components, min = centre − ext with w:=0, max = centre + ext with w:=0 — definition at 13345–13353) → closest query; closest present → map to it, else allocate a vertex with the transformed position and the zero secondary vector, map to it, and register it in the tree ✓ port, including both w zeroings.
- Triangle phase: degenerate check (any two welded vertices equal → skip); allocate with material = argument, source material = source triangle's own, links zeroed; plane computed before the edge loop ✓ port.
- Edge loop order (2,0), (0,1), (1,2) from `for (i=2, j=0; j<3; i=j++)` ✓ port. find-or-insert (insert: ++item count, entry edge null, count 0 — EdgeHash::insert at 13650–13656 ✓ port); ++count dispatch: 1 → store edge; 2 → reversed pair binds (Link::bind at 13579–13584 sets both link words ✓ port bind_weld_edge) and clears the stored edge, same-direction reports bad orientation; default → non-manifold report; both reports receive the key's two vertex positions in edge order ✓ port exact.
- Validation phase: walk the triangle list; collect triangles where validation fails **or** the written plane is not ok at 1e-4 (short-circuit in the same order) ✓ port. Report only when the invalid list is non-empty ✓. Then **all** unbinds (Link::unbind at 13586–13593: clear the counterpart's word when linked, then its own ✓ port) in one loop, then **all** releases in a second loop ✓ port's two separate loops. Finally the cleanup member, then the subobject release, in canon's order ✓ port.

### 00e24b70 — PASS
Against the body at hkgpmesh.cpp:11049–11086 and the LayerCore/LayerEdge/LayerVertex definitions at 10925–10982 in the same extract:
- All faces' region := 4095 first ✓; seed = LocatePoint(0, 0)'s edge pushed onto `next` before the loop ✓ port (locate called after the reset, before the loop).
- Stack discipline: current starts as the mesh's own pending stack, next as the local stack; each layer swaps them, clears the new next (so the mesh's pending stack is cleared at the first swap), layer++ from −1 ✓ port via take/swap/clear, and the drained stack is written back to pending_edges at the end — at loop exit both canon stacks are logically empty (current drained by the pop loop, next empty), so the write-back is indistinguishable.
- Pop from the back; a face with region 4095 takes the current layer; for each of its 3 edges, the linked neighbour with region 4095 is pushed onto next when the neighbour edge is constrained and onto current when not ✓ port exact.
- constrained(): the mark bit (1 << index) of the canonical edge; canonical = self when master else link; master = ordered(start, end) || unlinked; ordered = compare ≤ 0 with compare by first coordinate (unk08) then second (unk0c) — definitions at 10933–10940 ✓ port layer_edge_constrained/canonical/is_master reproduce each, with end = vertex (9 >> 2i) & 3 ✓.
- Return layer + 1 ✓ port.

## Seams — all NON-BLOCKING

- 00e1a7a0 diagnostic report channel: the message text ("Butterflies found: " + count), file string and line 0xb0d = 2829 are body literals (13311–13312) and are recorded in the port's doc; the seam carries only the count, and nothing is consumed back. Report-callback seam, exactly as in slices 1–3. NON-BLOCKING. Pool allocation absorbed into the owned vertex Vec (allocator substrate).
- 00e1aec0 tree build (00e15e50, implemented on another owner): its only consumed effect is the tree state the pair enumeration then reads; the port threads build and enumeration as a paired callback contract over the same mesh, so the effect chain is preserved. NON-BLOCKING.
- 00e1aec0 pair enumeration (FUN_00d1d5a0, declared-only in this extract): only the pair list is consumed; the id-to-face map lookup (FUN_00d9a4c0) is absorbed — the seam contract returns face ids directly, which is the map's output, not an additional assumption about the enumeration itself. NON-BLOCKING.
- 00e1aec0 triangle overlap (FUN_00deab10, declared-only): canon's own overlapFaces wrapper (16490–16494) shows its full semantics at the call site — build the two faces' point triples and return the test's result; only that boolean is consumed, and the port seam receives exactly those two triples. NON-BLOCKING.
- 00e1aec0 split edge (00e191a0, implemented on another owner): consumed effects are the returned edge (only its prev() is used in the two-edge cases) and the mesh mutation, both threaded by the seam in canon's call order. NON-BLOCKING.
- 00e1aec0 impossible-mask diagnostic: canon reports str_010eb080 + mask through the global channel with file DAT_010eaeb4 at line 3334 (16582–16583); the prefix and file strings are address-only in f3_decomp (no literal definition exists to prove them), so the seam carries the mask only and the port doc states exactly that. No result is consumed; the report is a pure side channel. NON-BLOCKING.
- 00e1ce10 transform apply (FUN_00c7f640, declared-only): only the transformed point is consumed. NON-BLOCKING.
- 00e1ce10 broadphase closest query (FUN_00d1d570, declared-only) + register (FUN_00d9d110, declared-only member): canon's collector contract is visible at the call site (centre vertex + weld tolerance in, m_closest out); the port seam receives the AABB (proven element-for-element from calcAabb) plus the tolerance and yields only the closest vertex, and registration consumes only the AABB and the new vertex — the same closest-query seam family accepted in slices 2–3. NON-BLOCKING.
- 00e1ce10 plane compute (00e11710, implemented on another owner) and triangle validation (00e118e0, implemented on another owner): both are called with their constant trailing argument 1, folded into the seam contracts; compute's only consumed effect is the written plane, validation's are the written plane and the boolean, in canon's order. NON-BLOCKING.
- 00e1ce10 vector-is-ok (FUN_00c7f520, declared-only in this extract): only its boolean is consumed and its tolerance argument 1e-4f is a body literal (13828). NON-BLOCKING.
- 00e1ce10 member reports 00e11520 (bad orientation) / 00e11510 (non-manifold), declared members: pure diagnostic side channels whose arguments (the key's two vertex positions, in order) are proven at the call sites. NON-BLOCKING.
- 00e1ce10 invalid-triangle report: text "Removing " + count + " invalid triangles", file string and line 0x695 = 1685 are body literals (13834–13835) recorded in the port's doc; the seam carries only the count. NON-BLOCKING.
- 00e1ce10 final cleanup members (00e14a90 / ReleaseSubobject, declared members): called last, in canon's order, with no consumed result. NON-BLOCKING.
- 00e24b70 LocatePoint member (a different owner from the implemented 00e24200): only its result edge is consumed as the flood-fill seed — the 00e26010 precedent from slice 3. NON-BLOCKING.

## Notes

- No flagged tool results were encountered during this audit. One tooling note: a direct scp attempt from the VM was refused by the sandbox (the PC is reachable only through the ssh-pc.sh proxy); the audit proceeded on the hash-bound scratch copy described above, and no worktree state was touched.
- The lane's cargo-check claim was not re-run (read-only audit; no builds or tests per brief).
