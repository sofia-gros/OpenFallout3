# S2-VV-14 STATUS — src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp

Lane: VV-14 (verification, fresh). Ledger: audit/chunks/ledger-G145.tsv — 58 queue rows (verdict 関数がない未実装), VAs 00e13fa0..00e27df0 (ledger file total 159 rows for this file; the other 101 are 合格97/現代化層4 and are NOT in this queue).
Canon: f3_decomp/src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp (19,185 lines). Canon bodies extracted read-only to vm-drafts/vv-14/scratch/canon_bodies.txt (6,845 lines).

## EXECUTION-RISK STOP (recorded 2026-12-07 ~15:57 JST)
A system execution-risk notice was attached to the project's own git-clone output when setting up ~/workspace/openfallout3/vm-drafts/vv-14/repo (local clone of vm-drafts/b082 @ 708192a, origin re-pointed, git identity set — all before the notice arrived). The notice prohibits running git/build/test inside that cloned content. Per the standing owner instruction for exactly this case, the stop is recorded here and reported to the coordinator for a finisher re-dispatch. This lane continued with READ-ONLY trace verification only (plain text viewing of canon + draft sources). CONSEQUENCES: scoped tests NOT run, no fixes applied, no commit made by this lane. Class (a) rows below are trace-matched but still need the finisher's scoped-test pass before any flip (VERIFICATION.md gate (b)).

## Evidence chain
- Census: step2-scratch-nextwave-b082/rows.json = exactly the 58 missing rows of ledger-G145 for this file, with ledger canon traces (used as the canon-side element record, spot-verified against canon bodies).
- Draft: vm-drafts/b082 commit 708192a "B082 draft: Havok hkgpMesh geometry/containers/ops kernels (58 rows)" — new files crates/fo3_physics/src/b082_mesh_containers.rs (398 lines), b082_mesh_geom.rs (260), b082_mesh_geom2.rs (268), b082_mesh_ops.rs (361), wired in lib.rs lines 10–13. Real code exists (not a status-text claim). The drafts are explicitly "kernels / partial landings" (部分着地): canon steps are abstracted into named seams or omitted; each row below was judged at full trace depth against the canon body, not against the kernel's doc summary.
- No decompiler identifiers (FUN_/DAT_/Cls_) appear in the draft code or comments (checked all 4 files).

## Summary
- (a) matched as drafted (flip-ready pending finisher's scoped tests): 28 rows
- (b) fixed/implemented by me: 0 rows (fixes blocked by the execution-risk stop; differing rows are itemised under (c) with the concrete diff for the finisher)
- (c) named holds: 30 rows

## (a) Matched as drafted — element trace comparison (canon → draft)
All in crates/fo3_physics/src/b082_mesh_containers.rs unless noted. Allocator calls in canon are represented by the draft's FreeLog seam (allocator internals = modernization layer); capacity bit layout 0x80000000 no-own flag / 0x3fffffff mask matches canon throughout.

1. 00e22970 AppendItems — canon: newCount=count+aCount; if (cap&0x3fffffff)<newCount { newCap=cap*2; if newCount>=newCap newCap=newCount; grow(elem 0x30) }; copy aCount items; count=newCount. Draft PodArray::append_items + grown_capacity: identical order/conditions; draft test uses 0x30 elements.
2. 00e229f0 AppendInts — same trace with elem 4 and int copy loop. Draft append_items (generic) identical.
3. 00e234e0 FreeAllItems — canon: for each item Free(item,0xa08); length=0; m_i0c=0; m_i10=0. Draft OwnedItemArray::free_all_items: per-item seam free, clear, counter_a=0, counter_b=0. Identical.
4. 00e23860 FreeAllBlocks — canon: freeBlock each; count=0; ClearAndRelease(). Draft free_all_blocks: per-block seam, clear, release() seam call. Identical order.
5. 00e238e0 — canon: FreeAllItems on sub at +8, then on sub at +0x20. Draft free_all_items_of_two (b082_mesh_ops.rs): first then second, identical.
6. 00e23a10 — canon: ReleaseBlock each block (sizeof block); blockCount=0; firstNode=0; nodeCount=0. Draft release_block_list (ops): identical order/fields.
7. 00e23a60 Assign — canon: if cap<srcCount { if owned ReturnMemory(data, cap*8); reqBytes=srcCount*8; allocate; capBits=reqBytes/8 }; count=srcCount; copyPtrs. Draft PodArray::assign (elem_size=8): identical, including cap_bits=req_bytes/elem_size.
8. 00e23af0 ClearAndFree (deleting dtor) — canon: count=0; if owned FreeSized(data,(cap&mask)*64); data=0; capBits=0x80000000; if flags&1 Free(this,12); ret this. Draft clear_and_free_sized (elem 64, self 12): identical (data=0 is Vec-internal).
9. 00e23c70 ~dtor — canon: Free(item,0x388) per item; length=0. Draft PodArray::free_all_items (item_size 0x388): identical; no buffer free in canon, none in draft.
10. 00e23cf0 ClearAndFreeItems — canon: FreeBlock(item,0x288) per item; length=0; if owned FreeArray(items,(cap&mask)*4); capBits=0x80000000; items=0. Draft clear_and_free_items (0x288, 4): identical; draft's own test uses exactly 0x288/4.
11. 00e24760 ClearAndFreeBuffer — canon: len=0; if owned Free(data,(flags&mask)*4); capBits=0x80000000; data=0. Draft clear_and_free_buffer (elem 4): identical.
12. 00e22ec0 DataBlock copy — canon: 14 i32 fields m_i10..m_i44 assigned in order; ret *this. Draft DataBlock14::copy_from: 14 fields in order.
13. 00e23080 StateBlock copy — canon: 6 i32, mode, flag, itemCount, u16 tail, in order. Draft StateBlock::copy_from: head[6], mode, flag, item_count, tail — same order.
14. 00e24140 PushFront — canon: take free-list head node; manager counter++ before copy; node copy of argument; prev=0; next=head; if head head->prev=node; count++; head=node. Draft push_front_from_pool: same order (pool_count++ before value store). Caveat: canon's manager-selection branch (ready flag / FUN_00e23530 fallback) is caller-side pool selection in the draft.
15. 00e241a0 PushBack — canon: pop free node; counter++; node init from value; prev=0; next=tail; if tail tail->prev=node; count++; tail=node. Draft push_back_from_pool: same (canon's FUN_00e22f20 init call = draft's value store; manager-selection branch caller-side as in row 14).
16. 00e247a0 — canon: m_00=0; barrier; m_04=self+0x10; m_08=0; m_0c=0x80000004; ret self. Draft init_inline_header: {0, self_referential:true, 0, 0x80000004} — all fields match.
17. 00e22500 deleting dtor — canon: call ~dtor; if flags&1 Deallocate(this); ret this. Draft deleting_destructor(body seam, flags, self_size): identical shape/order.
18. 00e24de0 deleting dtor — canon: call ~SpawnedObject; if flags&1 Free(this,m_uSize); ret this. Draft deleting_destructor: identical.
19. 00e24f70 deleting dtor — canon: call FUN_00e18a50 (dtor body); if flags&1 allocator Invoke(this,size); ret this. Draft deleting_destructor: identical.
20. 00e25f00 deleting dtor — canon: m_arrays._clearAndDeallocate(heap); if flags&1 ReleaseBlock(this,sizeof); ret this. Draft deleting_destructor with body seam: identical.
21. 00e23800 deleting dtor — canon: count=0; if owned v4(data,(cap&mask)*4); data=0; capBits=0x80000000; vptr set; if flags&1 Deallocate(this); ret this. Draft clear_and_free_sized (elem 4): identical except the vptr assignment, which is C++ type plumbing with no Rust counterpart.
22. 00e21e00 deleting dtor — canon: vptr set; if flags&1 Free(this,0x30); ret this. Draft deleting_destructor (self 0x30): identical (vptr = plumbing).
23. 00e22d80 deleting dtor — canon: vptr set; if flags&1 Free(this,0x14); ret this. Draft deleting_destructor (self 0x14): identical (vptr = plumbing).
24. 00e22450 deleting dtor — canon: m_p set; if flags&1 Deallocate(this). Draft deleting_destructor: identical shape.
25. 00e22470 — canon: single call m_04->Forward(a). Draft forward_value(value, seam): the one call, argument unchanged.
26. 00e22050 (b082_mesh_geom2.rs support_cast_test) — canon body verified line-by-line: f=-tol; threshold = f<DAT_01017cf8 ? DAT_010959f4 : f; support(n); if !(Dot4<threshold) { support(neg); if !(Dot4B > 1-threshold) { r=cast; if r<tol { hasHit=1; return 0.0 } } } return 1.0. Draft: identical branch polarity, comparisons (dot3 + plane.w*out.w = Dot4), return values and has_hit. DAT constants are seam parameters; neg = sign-flip of all 4 components (canon xor sign-mask).
27. 00e22de0 (geom2 frame_query_value) — canon: counter DAT_0126ec00++; frame built from DAT_01268370..a0 globals; call FUN_00e4c730; if ret==0 return out.w (shuffle 0xff); else return DAT_0104e148. Draft: counter+=1; query seam → Some(out)→out[3]; None→fallback. Identical computation; frame construction is constant setup inside the seam.
28. 00e23d70 — canon: ReleaseBlock(block,0x488) per block; count=0; _clearAndDeallocate(heap). Draft free_all_blocks (block_size 0x488, release seam): identical.

## (b) Fixed/implemented by me
None. The execution-risk stop (above) barred git/build/test in the clone, so no fix was landed or verified by this lane. All differing rows are itemised under (c) for the finisher lane.

## (c) Named holds (30)
Partial-kernel rows (draft covers a fragment; full canon trace differs):
- 00e13fa0 BoundsMesh — bounds_center_and_extents omits canon's reciprocal-approximation block side effects: calls FUN_00e11ca0(a1), FUN_00e11b00(a2) (hull vertex scaling) and ResetNodeVectors() between the saved-extents save and restore; initial values are DAT constants passed as parameters.
- 00e14160 — support_error_accum break scope differs: canon's first loop `break` on total>=limit exits only that loop and the triangle loop still runs; the draft chains both lists into one loop and breaks out entirely. (Centroid computation and per-point p = dir*(dot3*coef)+v otherwise match; coefficient is a DAT parameter.)
- 00e142d0 — grid_refine_search: canon resets best = DAT_0104da48 at the start of EVERY iteration; draft keeps best across all 7 iterations. Also canon Q.w = E142ToReal(1.0-ish DAT minus dot3) vs draft's plain 1.0 - dot3.
- 00e14620 CollectPoints — no full implementation (builder build-check !=3 early return, pending-stack loop, child expansion all absent). Fragment defect: cell_center_radius returns dot3(square, square); canon radiusSquared = Dot3(square) (horizontal sum of delta² components).
- 00e14b30 CheckError — check_error simplifies the report path to a seam: canon builds a 512-byte message, WriteInt(error) chain, Report(3, 0x4c5c2afa, text, path, 0xb29) with __debugbreak on true, destroy; query argument (1) also absent. Return semantics (error==0) match.
- 00e15020 — remove_triangles_by_key collapses canon's transform call FUN_00c7f640(arg2,&centroid) and the FUN_00e13210 query-object call (obj.m_44 == flag) into a single query seam; the transform step is missing.
- 00e150e0 EdgeMeshFlip — flip_edges_by_key matches scale/collect/swap/link-clear, but canon then calls FUN_00e124d0(&arr) (reverse-edge merge over the collected pairs) before m_101=0 and freeing arr; the draft has no such call.
- 00e175b0 — warmup_vertices matches the first (vertex) loop exactly; canon's second loop over triangles/edges (master/bound edge handling) is absent.
- 00e1b750 ctor — mesh_state_defaults covers only the computed field sqrt(angle)*scale_a*scale_b*2 and a subset of zero/cap fields; canon sets ~25 fields, a sub-object ctor call, ptr38, and ResetState().
- 00e1b820 PartMesh — partition_by_part is only the group!=-1 filter fragment of a 300-line function (maps/destinations/edgeMap construction absent).
- 00e1d960 MeshMerge — select_merge_pairs is only the pair-filter fragment; the merge loop, report call and phase-flag logic absent.
- 00e1f360 Factory — factory_decide matches the status core (10 → build result; 2 if no hull; 8 if ratio<high || extent<low; append vs destroy), but canon destroys only non-null pieces (draft marks null pieces destroyed too) and canon additionally cleans the pieces array and calls builder->destroy(1); both absent.
- 00e1f4e0 FillHoles — no implementation of the grid-generation/repair body; collect_group_boundaries belongs to 00e21100's first loop, not this function.
- 00e21100 RebuildMesh — collect_group_boundaries matches the first loop exactly (tags[group]=tag; boundary iff (link&~3)==0 or linked face's group differs); the per-group boundary rebuild that follows is absent.
- 00e21ce0 ReportNotImplemented — report_not_implemented returns 0 with the "Not implemented" text, but canon's message call (3, 0xcfa7dfcc, buf, source path, 0x118), conditional __debugbreak and stream destroy are absent.
- 00e27850 — transformed_point_bounds: canon ends with matrix-apply calls (FUN_00de8da0, FUN_00de8c50) and FUN_00e275d0(1), all absent; canon range base is DAT_01029790 (draft hardcodes 1.0); canon equalize sets size[j]=size[i] directly (draft recomputes fa-mn, equal only if pad_ratio=0.5).
- 00e27b50 — build_2d_transform matches every matrix element and fScale = base - flipped*2, but canon's trailing calls m_kSub.FUN_00de8c50(&transform, 0.0f) and FUN_00e275d0(1) are absent.

No-code rows (no draft code at all for the canon body):
- 00e160f0 CollisionWorld clip/generate (180-line body) — no kernel.
- 00e18a50 — ResetState + three array frees (elem sizes 4/16/…) as one composite — no composite kernel.
- 00e1d900 — builder call + FUN_00e1ce10(kPair, globals, -1) — no kernel.
- 00e1de00 BuildStatus (706-line body) — no kernel.
- 00e22520 — error-message function (ostream, message(3, 0x50cc4da8, …, 0x2c), debugbreak) — no kernel.
- 00e23b50 DestroySpawnedObject — interleaved FreeAllItems/FreeAllBlocks of two sub-objects + vptr + conditional self-free as one sequence — no composite kernel.
- 00e24850 — block-based allocation (addBlock when blockCount==0 or firstFree==0) + node link-in — the pool kernels model a different (manager free-list) mechanism.
- 00e24a80 — two-call composite ProcessEntries(this+8) + FUN_00e23a10(this+0x20) — no kernel.
- 00e275d0 Mesh root-build/teardown (458-line body) — no kernel.
- 00e27c90 — quaternion/matrix compose + FUN_00e27850 call — no kernel.
- 00e27df0 — composite deleting dtor (FUN_00e275d0(1), sub-dtors, array free elem 8, ProcessEntries, ClearAndFreeItems, conditional self-free) — no composite kernel.

Empty-body rows:
- 00e21e30 ~dtor — canon body is empty (`virtual ~FUN_00e21e30() {}`; the adjacent operator delete is a separate function). No computation to port and no draft code; hold until a port-side type exists.
- 00e22db0 ~dtor — same: canon body empty. No draft code.

## Tests / commit
- Scoped tests: NOT RUN (execution-risk stop, see top). The draft files carry their own unit tests (containers 7, geom 5, geom2 6, ops 6) which the finisher should run: cargo test -p fo3_physics b082 under flock/CARGO_BUILD_JOBS=2/private target.
- Commit: NOT MADE (same stop). Clone vv-14/repo @ 708192a exists; working tree untouched by this lane after the notice.
