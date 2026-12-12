# S2-RA-HKPGPMESH-PEND-A — independent element re-audit, FIRST THIRD of HKPGPMESH pending rows (READ-ONLY) — FINAL

Lane S2-RA-HKPGPMESH-PEND-A, 2026-12-05. VM only. Read-only: no commits, no ledger edits, no builds/tests run by this lane. Verdicts only.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-hkpgpmesh-pend-a/ (ledger-rows.json, body-*.txt extracts).

## Scope state (from STEP2-STATUS.md + lane records, ledger recounted this lane)
- HKPGPMESH = ledger **G145** (`audit/chunks/ledger-G145.tsv`, canon `src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp`), 159 rows; w24 @ ae878d0 lineage.
- Ledger recount this lane: **97 合格 / 58 関数がない未実装 / 4 現代化層**.
- Of the 58: **22 are the substrate/modernization-confirmed set** from S2-W2-HKPGPMESH-STATUS.md (00e22970, 00e229f0, 00e234e0, 00e23860, 00e23a60, 00e23af0, 00e23cf0, 00e24760, 00e24140, 00e241a0, 00e22450, 00e22500, 00e22db0, 00e23c70, 00e238e0, 00e24a80, 00e22470, 00e22ec0, 00e23080, 00e22520, 00e21ce0, 00e14b30) — not pending-evidence rows.
- The evidence-blocked pending rows are enumerated **in the record's order** by S2-W3-HKPGPMESH-IMPL4-STATUS.md / S2-RA-HKPGPMESH-IMPL4-STATUS.md: 31 carried exclusions + 5 IMPL4-new exclusions = **36 named rows**. The coordinator rollup (STEP2-STATUS Window 11) and W3-IMPL4 state the pending total as **35** (39 − 4) — the named lists sum to 36, an off-by-one inside the records themselves, flagged here and NOT silently resolved. My first-third set (12 rows) is identical under either count. Siblings PEND-B / PEND-C take the second / third thirds.

## MY SCOPE — first 12 rows in the IMPL4 record's order (stated before auditing)
| # | Ledger line | VA | Canon symbol |
|---|---|---|---|
| 1 | 139 | 00e24850 | E24850List::FUN_00e24850 |
| 2 | 37 | 00e14160 | S_00e14160::FUN_00e14160 |
| 3 | 38 | 00e142d0 | E142Obj::FUN_00e142d0 |
| 4 | 47 | 00e15020 | LocalOwner::FUN_00e15020 |
| 5 | 48 | 00e150e0 | EdgeMeshFlip::FUN_00e150e0 |
| 6 | 86 | 00e22050 | S_00e22050::FUN_00e22050 |
| 7 | 81 | 00e21e00 | FUN_00e21e00_cls::FUN_00e21e00 |
| 8 | 105 | 00e22d80 | FUN_00e22d80_cls::FUN_00e22d80 |
| 9 | 144 | 00e24de0 | SpawnedObject::FUN_00e24de0 |
| 10 | 137 | 00e247a0 | FUN_00e247a0_cls::FUN_00e247a0 |
| 11 | 123 | 00e23a10 | E23A10List::FUN_00e23a10 |
| 12 | 130 | 00e23d70 | S_00e23d70_Array::FUN_00e23d70 |

## Evidence basis (Improvement #8) — explicit, per scope and per row
**TWIN-SPACE scope.** The evidence basis is **decomp-internal proof**: f3_decomp `hkgpmesh.cpp` bodies, helper definitions and literal constant definitions inside f3_decomp (address-keyed globals; a literal definition in another f3_decomp file is the same constant — the RA-IMPL4 DAT_01032980 precedent), cross-checked against ledger-G145 canon traces. **All 12 rows' addresses are twin-space fnv VAs (00e1xxxx/00e2xxxx), NOT real-exe VAs — the Fallout3.exe binary arbitrates none of these 12 rows.** Port side: the landed w24 file @ ae878d0, audited via the hash-bound scratch copy `step2-scratch-ra-hkpgpmesh-impl4/geometry_mesh_new.rs` (SHA-256 8a9cab8c… per RA-IMPL4), whole-file inventory checked for later-landed dependencies.

## Result: 0 PASS / 12 PENDING — no row in this third can flip
Only 00e24850 has a port item at all; the other 11 have no counterpart anywhere in the landed port file.

## Per-row verdicts

### 1. 00e24850 (L139) — PENDING, one unproven element (confirms RA-IMPL2 UNPROVEN)
Port `TrianglePool::append_triangle` (geometry_mesh_new.rs:3926) reproduces every body element: new block when block count == 0 or first block's free head is none (block->allocate() at hkgpmesh.cpp:3186-extract: pop free head, allocated count++), node prev = none, next = head, old head's prev := node, count++, head = node, return node. **Unproven element: the payload copy.** Canon constructs the node via `new (block->allocate()) E24850Node(data)`; the `E24850Node(void* data)` constructor is **declared-only** in the extract (8 mentions of E24850Node in hkgpmesh.cpp, no definition; tree-wide grep for `E24850Node::` = 0 hits). Which fields it copies from `data` is not proven on the basis, so the port's whole-payload copy (vertices/links/flags) is unproven — not contradicted, unproven.

### 2. 00e14160 (L37) — PENDING, undefined constants (blocker confirmed)
No port counterpart. Body elements: S_dot3 defined in the extract; callee FUN_00e13660 is a 合格 row. **Unproven elements: `DAT_0104a494`** (multiplies both dot products; 3 mentions in hkgpmesh.cpp, no literal definition anywhere in f3_decomp/src) **and `DAT_0106c2e0`** (centroid scale 1/3 candidate; 3 mentions, no literal definition). Both loops' scaling is therefore unprovable on the basis.

### 3. 00e142d0 (L38) — PENDING, blocked callees (blocker confirmed, widened)
No port counterpart. Proven elements: `best = DAT_0104da48` = FLT_MAX (literal definitions at hkpconvexlistagent3.cpp:795 etc.), DAT_010c7160 zero (slices 1–3), E142ToReal/dot3 defined in the extract, grid arithmetic all body literals. **Unproven elements: (a) its per-sample call to 00e14160, itself blocked (row 2); (b) `FUN_00d75600()` — declared-only in the extract, no body found in the f3_decomp havok tree; (c) `FUN_00de9650(&P,&Q)` — declared-only (hkgpmesh.cpp:5903; the 17458 mention is a different signature, also declaration-only).**

### 4. 00e15020 (L47) — PENDING, but the recorded blocker is REFUTED; real blocker named
No port counterpart (KeyedTriangleList::remove_triangles_with_key in the port belongs to flipped rows 00e14fa0/00e14fe0 per RA-HKPGPMESH-IMPL, not this row — different per-match computation). **The brief-carried blocker "LocalVec::set unproven" is wrong**: `LocalVec` is fully defined in this row's own extract at hkgpmesh.cpp:9896–9903 — `set(a,b){value=a+b}`, `add(a){value+=a}`, `mul(a){value*=a}` — and the centroid trace (set of two vertex vectors, add third, mul by broadcast 0.3333333432674408f) is element-proven. Callees FUN_00e22ca0 and FUN_00e13210 are 合格 rows (seams to implemented owners); FUN_00c7f640 is the accepted declared-only transform-apply seam. **Remaining unproven element: `LocalOwner::RemoveTriangle(Ex_Node*)`** — declared in the extract's LocalOwner struct, **no definition anywhere in hkgpmesh.cpp** (the only `::RemoveTriangle` definition in the file is HullImplAN::RemoveTriangle, a different owner). The conditional removal (obj.m_44 == flag) cannot be proven without it.

### 5. 00e150e0 (L48) — PENDING, but NO LONGER evidence-blocked (blocker superseded)
No port counterpart — that is now the only missing piece. The recorded blocker is **superseded**: **`DAT_01012054 = -1.0f` is literally defined at f3_decomp/src/f3staging/f3blk_00be0000_o2.cpp:39547** (`extern const float DAT_01012054 = -1.0f;`), an address-keyed global definition of exactly the kind RA-IMPL4 accepted for DAT_01032980. Every other element is proven on the basis: SwapVertices defined at hkgpmesh.cpp:6048; PairItem (= S_00e13910_Edge) constructors including the packed-link unpack defined at :1669–1674; FUN_00e124d0 is a 合格 row; ResizeAudioStream (array grow) and the closing freeBlock are allocator-substrate seams of the family accepted in slices 1–3, consuming only capacity/memory effects. **Disposition: evidence complete; this row needs an implementation slice, not more evidence.**

### 6. 00e22050 (L86) — PENDING, undefined constant (blocker confirmed)
No port counterpart. **Unproven element: `DAT_01017cf8`** — the threshold select `f < DAT_01017cf8 ? DAT_010959f4 : f` cannot be evaluated: 2 mentions in hkgpmesh.cpp, no literal definition in f3_decomp/src. (DAT_010959f4 = 1e-6f IS proven — nibillboardnode_o2_variant.cpp:756 / hkpconstraintutils variant:249 — and DAT_010c7160 zero is proven; DAT_010c44d0, the xor sign mask, is extern-only in the extract, a secondary unproven value.) Support v2 calls and the m_cast->v1 call are virtual seams whose arguments are otherwise literal.

### 7. 00e21e00 (L81) — PENDING, deleting-destructor substrate (no port item)
No port counterpart. Body is two elements: vtable-word store `m_vptr = (int)&DAT_010eacf4` — **DAT_010eacf4 is address-only** (`extern int`, 2 mentions, no value definition on the basis; a vtable address has no port analogue) — and, if flags&1, allocator `Free(this, 0x30)` (substrate). Nothing else to prove; disposition is the substrate/modernization call, and this row is NOT in the coordinator's 22-row substrate set.

### 8. 00e22d80 (L105) — PENDING, deleting-destructor substrate (no port item)
Identical shape to row 7: vtable word `&DAT_010cd664` (extern-only, 6 mentions, no value definition), conditional `Free(this, 0x14)`. No port counterpart; not in the 22-row substrate set.

### 9. 00e24de0 (L144) — PENDING, deleting-destructor substrate + declared-only dtor members
No port counterpart. The row calls the SpawnedObject destructor (defined in the extract: m_subB.Release1/Release2 then m_subA.Release1/Release2) then conditional `Free(this, m_uSize)`. **Unproven elements: SpawnedSubA/SpawnedSubB `Release1`/`Release2` bodies are declared-only in the extract** (no definitions in the extract), plus the allocator free is substrate. Not in the 22-row substrate set.

### 10. 00e247a0 (L137) — PENDING, evidence complete; substrate disposition only
No port counterpart. **Every canon element is a body literal and proven**: m_00 = 0, _ReadWriteBarrier(), m_04 = (char*)self + 0x10, m_08 = 0, m_0c = 0x80000004u, return self (extract at hkgpmesh.cpp:3130). There is no evidence gap; the row stays pending solely because (a) no port item exists and (b) prior lanes classified it "array-header init (substrate)" while it is NOT in the coordinator's 22-row substrate set — its disposition is a coordinator call, not an evidence problem.

### 11. 00e23a10 (L123) — PENDING, evidence complete; allocator substrate
No port counterpart as a standalone row. Body fully proven from the extract (hkgpmesh.cpp:15415): for each block, heap().ReleaseBlock(block, sizeof(E23A10Block)); then m_iBlockCount = 0, m_pFirstNode = 0, m_iNodeCount = 0. No evidence gap; the body is an allocator-release loop (substrate category) and is NOT in the coordinator's 22-row substrate set.

### 12. 00e23d70 (L130) — PENDING, evidence complete; allocator substrate
No port counterpart as a standalone row. Body and its helper are both defined in the extract (hkgpmesh.cpp:987–996): ReleaseBlock(block, 0x488) per element, count = 0, then _clearAndDeallocate (count = 0; if capacity-state high bit clear, ReturnMemory(data, (state & 0x3fffffff) * sizeof(void*)); data = 0; state = 0x80000000). No evidence gap; allocator substrate, NOT in the 22-row substrate set.

## Summary for the coordinator
- **0 PASS / 12 PENDING.** No flips supported from this third.
- **Two recorded blockers are wrong/superseded** (fresh findings): 00e15020's "LocalVec::set unproven" is refuted by the definition in its own extract (real blocker: LocalOwner::RemoveTriangle, definition absent); 00e150e0's "DAT_01012054 undefined" is superseded by the literal definition at f3blk_00be0000_o2.cpp:39547 — **00e150e0 is evidence-complete and implementable**.
- **Three rows (00e247a0, 00e23a10, 00e23d70) have complete body-literal evidence** and wait only on a substrate disposition / port item; three more (00e21e00, 00e22d80, 00e24de0) are deleting-dtor substrate outside the 22-row arbitrated set.
- Genuinely evidence-blocked in this third: 00e24850 (E24850Node ctor), 00e14160 (DAT_0104a494 / DAT_0106c2e0), 00e142d0 (00e14160 + FUN_00d75600 / FUN_00de9650), 00e15020 (RemoveTriangle), 00e22050 (DAT_01017cf8).
- Records discrepancy flagged: pending set is 35 by coordinator count, 36 by the named IMPL4 lists (31 carried + 5 new); ledger arithmetic (58 unimplemented − 22 substrate = 36) sides with 36.
- No flagged tool results were encountered during this audit. No builds/tests were run (read-only audit brief); no worktree state was touched.
