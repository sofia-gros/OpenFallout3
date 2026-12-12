# S2-VV-15 STATUS — hkaabbtree.cpp verification (ledger-G140, 24 queue rows)

Lane: VV-15 (verification, fresh). File: src/havok/common/internal/collide/tree/aabbtree/hkaabbtree.cpp
Ledger: ~/workspace/openfallout3/audit/chunks/ledger-G140.tsv — 26 rows total; queue = the 24 rows with verdict 関数がない未実装 (the other 2 rows, 00923450 and 00d9c2e0, are already classified 現代化層 and are NOT in my queue).
Canon: ~/workspace/openfallout3/f3_decomp/src/havok/common/internal/collide/tree/aabbtree/hkaabbtree.cpp (1192 lines, read in full).
Census evidence: step2-scratch-nextwave-b066/rows.json (24 rows for this file, family HAND).

## ⛔ EXECUTION-RISK STOP (2026-12-07 16:09 JST)

The `git clone --local` creating ~/workspace/openfallout3/vm-drafts/vv-15 from vm-drafts/b066
(branch nextwave-b066-draft, HEAD 87933ab "B066 draft: Havok AABB tree pools and staging
small functions", base da77641) returned with a system execution-risk notice attached to the
project's own output, instructing that the cloned content must not be run, built, tested, or
operated on with git. Per the lane brief's owner pre-authorization clause, I record the stop
here and report it; the coordinator re-dispatches a finisher. NO build/test/commit was done
in vv-15, and no further git/build operations were performed inside the clone after the notice.
The clone directory exists on disk with origin re-pointed to
https://github.com/sofia-gros/OpenFallout3.git and git identity set (sofia-gros
<sofiagros4@gmail.com>) — those two config steps completed in the same command whose output
carried the notice; nothing was pushed (never push per brief).

All analysis below was completed BEFORE the stop, from plain reads of the canon file, the
ledger, the census rows.json, and the draft file in the sibling tree b066
(crates/fo3_physics/src/b066_aabb_tree.rs, 252 lines, read in full; wired only via
`pub mod b066_aabb_tree;` in fo3_physics/src/lib.rs, no external users of its types).

## Evidence chain

- Draft location (traced from census b066): vm-drafts/b066, commit 87933ab,
  crates/fo3_physics/src/b066_aabb_tree.rs. Real code exists for most rows (not a status-text
  claim), but several rows are partial or missing — see per-row records.

## Per-row element-v1 comparison (canon trace vs draft code)

Class key: (a) matched as drafted / flip-ready · (b) differing or missing — fix planned/done by
me, needs independent re-audit · (c) named hold.

### (a) matched as drafted — 15 rows

- 00d9af30 MergeNode: canon ASN tail=b; IF (flags&0x80000000)==0; left=pool[unk20],
  right=pool[unk24]; left.flags=(left.flags&0x80000000)|a; right same; CALL MergeNode(left,
  unk20, unk24); CALL MergeNode(right, unk24, b); min=_mm_min_ps(l.min,r.min);
  max=_mm_max_ps(l.max,r.max). Draft merge_node: identical order/args (2nd recursion re-reads
  tail=b, value unchanged by 1st recursion which touches only the left subtree). Elementwise
  f32 min/max stands in for _mm_min_ps/_mm_max_ps (NaN-operand edge differs in hardware, not
  exercised by any canon caller data in this file — noted, not blocking).
- 00d9b450 UpdateBoundsNode: canon ASN m12=value2 first; IF m10&0x8000 RET; children via
  GetEntryOffset(m0C/m0E); child.flags=(child.flags&0x8000)|value (both); CALL
  (child1,m0C,m0E), CALL (child2,m0E,value2); then m06=min, m00=max, m08=min, m02=max,
  m0A=min, m04=max (child1 vs child2). Draft update_bounds_node: same order, same recursion
  args, same six min/max in same order. Match.
- 00d9be20: canon m4=0; m10=0. Draft PairZero::new_zero {0,0}. Match.
- 00d9be30: canon CALL inner-init at this+0x1c; m10=0; m14=0x7fffffff; m18=0. Draft
  HolderInit::new {inner zero, 0, 0x7fffffff, 0}. Match.
- 00d9bed0: canon CALL inner-init at +0x1c; *(i32)(+0x10)=0; *(u16)(+0x14)=0x7fff;
  *(i32)(+0x18)=0. Draft HolderInit::new_short_limit {inner zero, 0, 0x7fff, 0}. Match at
  value level (canon store at +0x14 is 16-bit; draft models the field whole — representation
  note only).
- 00d9be50 MapD9 store: canon IF m14==key { out=pool(key); out->m10=src->m10;
  out->m00=src->m00; RET } else { CALL key-lookup(key,&tmp); out=pool(key); hi=src->m10;
  lo=src->m00; out->m00=lo; out->m10=hi; CALL insert(m14,key,tmp) }. Draft BlockMap::store:
  same-key branch copies high-then-low and returns; other branch obtains tmp, copies
  low-then-high, then calls the insert seam with (current_key, key, tmp). Match (the two
  callees are the held rows 00d9b240 / 00d9afe0, seamed).
- 00d9bef0 AppendElement: canon ctx=thread-context(); IF count==(capacity&0x3fffffff)
  CALL resize(ctx->memory, buf, 2); elem=elements+count; *elem=value; ++count; RET elem.
  Draft ShortBuffer::append: same fullness test, grow step, push, returns the stored index
  (pointer represented as index). Match at trace level.
- 00d9c010 ClearBuffers: canon buffer1 first then buffer0: count=0; IF !(cap&0x80000000)
  sink->release(data,(cap&0x3fffffff)*elem_size) with elem sizes 4 then 48; data=0;
  cap=0x80000000. Draft DualBuffer::clear_buffers: same order (1 then 0), same count-first,
  same sign-bit condition, same cap reset; release represented by Vec clear, byte sizes not
  modelled (allocator-internal, modernization seam). Match.
- 00d9c090 ClearArrays: canon array1 first (FreeArray size (cap&0x3fffffff)*2), then array2
  (*20); count=0 before each test; data=0; capbits=0x80000000 after each. Draft
  DualBuffer::clear_arrays delegates to clear_buffers — same sequence of count/cap/data
  operations in the same order; per-element byte sizes (2 vs 20) not modelled (allocator
  seam). Match at trace level, with that note.
- 00d9c210 AddRecord: canon IF !count CALL AllocateRecords(type+0x80, first, second);
  slot=available[count-1]; --count; records[slot]=*item; RET slot. Draft
  RecordPool::add_record: empty-free-list grow seam with kind+0x80, last slot, pop, store,
  return slot. Match.
- 00d9c280 PopGlyphRecord: canon IF stack==0 CALL AllocateRecords((u16)(0x80+record_count),
  out, in); *out_ch=stack[top]; stack--; RET &records[*out_ch]. Draft pop_glyph_index: empty
  grow seam, last value, pop, returns the index (record dereference left to caller —
  representation note). Match at trace level with that note.
- 00d9c450 HandlePool grow: canon old=handles.count; SetSizeAndGrow(new); reserve(new);
  FOR i=new-1 downto old: pushBackUnchecked(i); IF *index!=0x7fffffff *out=&handles[*index].
  Draft grow_handles: same reverse loop bounds/order, same sentinel test, returns index.
  Match.
- 00d9c7d0 remove-node: canon IF !(tree_node->flags&0x8000) { find-other(pkNode,&other);
  freelist-append(other) } ELSE { value=0x7fff; tree_node=0 } freelist-append(pkNode);
  length--. Draft NodeRemover::remove: identical branches/order (tree_flags models the tree
  node's flags). Match.
- 00d9cd80 AllocElem: canon IF free.GetLogicalSize()==0 CALL Grow(cursor+128, a, b);
  idx=free.back(); free.popBack(); elements[idx]=elem; RET idx. Draft ElemPool::alloc_elem:
  same, grow seam receives cursor+128. Match (draft panics on out-of-range idx where canon
  writes through the pool pointer — pool invariant makes idx in-range; representation note).
- 00d9ce00 PopItem: canon IF count==0 CALL grow(value+0x80, first, second);
  *out=items[count-1]; --count; RET (int*)(((*out*3)<<4)+base). Draft pop_item: same pop
  order and same address computation ((out*3)<<4)+base, returns (out, position). Match.

### (b) differing / missing — planned fixes, NOT started (blocked by the stop above)

None of these were edited: the stop arrived before any fix work. Each needs a finisher lane
to implement in the clone and an independent re-audit afterwards (judge ≠ implementer).

- 00d9bf30 AllocateRecords — NO draft code (only grow seams in callers). Canon trace:
  oldCount=itemCount; n=newSize; alloc=thread-context allocator; cap=capFlags&0x3fffffff;
  IF (i32)cap<n { nc=cap+cap; IF n>=(i32)nc nc=newSize; realloc(data, nc, elem 0x14) };
  k=n-itemCount; rec=data+itemCount; IF k>0 do { IF rec rec->unk10=0; ++rec } while(--k!=0);
  itemCount=newSize; CALL free_list.refill(newSize, oldCount) (refill itself: same doubling
  realloc with elem 2, then push i for i=newSize-1 downto oldCount); id=*apIndex;
  IF (u16)id!=0x7fff *apOutRec=data+(u16)id.
- 00d9c110 ctor — PARTIAL draft. TransformHolder::new covers only m10=0, m14=0x7fffffff,
  m18=0, m60=m70=(1,1,1,0). Canon also assigns m40 and m50 from a global vector constant
  (extern only in the decomp tree; used elsewhere as a zero vector) BEFORE the v.set call —
  draft has no fields for m40/m50. Fix: add the two head vectors via an explicit
  constant-seam parameter; do not invent the constant's value in code.
- 00d9c180 ctor — DIFFERING draft. Canon: unk40=A; unk50=B; unk60=C; v=C;
  t=unpackhi(v, CONST); shuffled=shuffle_ps(v, t, 0xc4); r=rcp_ps(shuffled);
  r2=(r*shuffled)*r; unk70=(r+r)-r2; unk10=0; unk18=0; unk14=0x7fff. With CONST the
  all-ones vector (used as "ones" in hkaskeletonutils), shuffle 0xc4 decodes to
  [v0, v1, v2, CONST.w]. Draft reciprocal_correct instead shuffles to [v2,v1,v0,v3] and
  returns only r*shuffled*r (exact division) — both the permutation and the final
  (r+r)-r2 correction are wrong, and the A/B/C copies and field resets are absent. Fix:
  implement the full holder with shuffled=[v0,v1,v2,const_w], r=reciprocal approx,
  result=(r+r)-((r*shuffled)*r), plus the copies/resets; CONST passed as a seam parameter.
- 00d9c320 Destroy — PARTIAL draft. Canon: vptr=global vtable; CALL BaseRelease();
  CALL sub.Release(); IF flags&1 free(this, 0x80) via thread allocator; RET this. Draft
  destroy_with_flag keeps only the flags&1 free seam and returns bool — vptr assignment and
  both release calls missing. Fix: full sequence with release seams, return self marker.
- 00d9c360 TraverseTree — DIFFERING draft. Canon: IF !node RET; local stack (128 inline);
  LOOP { IF node->flags&0x80000000 { IF stack empty break; node=stack.pop; continue }
  node=collection.get(node->child_atom); sibling = node->sibling!=0x7fffffff ?
  collection.get(sibling) : 0; stack.push(sibling) — pushed EVEN when sibling is 0 };
  stack.release(). No visitation record exists in canon (context unused). Draft
  traverse_tree records a visited list (invented side effect) and does NOT push the null
  sibling. Fix: rewrite to canon loop, push Option sibling including None, drop visited.
- 00d9c520 TraverseNodeTree — NO draft code. Canon trace: IF node!=0 { stack array 128,
  count=0, capacity=0x80000080; WHILE true { IF (node->unk10&0x8000)!=0 { IF count==0 break;
  node=elements[count-1]; count-- } ELSE { node=resolver.GetEntryOffset(node->unk0C);
  child = node->unk12!=0x7fff ? resolver.ResolveChild(node->unk12) : 0; IF count==
  (capacity&0x3fffffff) resize(allocator, stack, elem 4); elements[count]=child; count++ } }
  count=0; IF !(capacity&0x80000000) allocator->Free(elements,(capacity&0x3fffffff)*4) }.
- 00d9d650 BuildTree — PARTIAL draft (build_tree_counts returns only (n, 2n-1)). Canon:
  nodeCount=n; IF n { out.SetSizeAndGrow(n); pool.grow(2n-1,&root,&idx);
  root=pool.PopItem(&root,&idx,&idx); root->flags28|=0x7fffffff; tmp.SetSizeAndGrow(n);
  FOR i in 0..n { tmp[i].max=aabbs[i].max; tmp[i].min=aabbs[i].min } (max assigned before
  min); IF n==1 { root.setLeaf(keys[0]); root->tail=0x7fffffff; root->bounds=tmp[0];
  out[0]=idx } ELSE CALL build-subtree(tmp.data, keys, n, root, out, 0) (callee outside this
  file's queue); CALL MergeNode(root, idx, 0x7fffffff); CALL TraverseTree(root, 0) }. Fix:
  implement with pool/subtree seams, reusing merge_node and the corrected traverse.

### (c) named holds — 2 rows

- 00d9afe0 — HOLD: canon body absent. In the canon file this function exists only as a
  member declaration inside the MapD9 struct and as a call site in 00d9be50; the ledger
  trace for this VA contains no body for it (its trace text repeats the 00d9be50 body).
  No trace to verify or implement from. Draft side: only the insert seam call in
  BlockMap::store.
- 00d9b240 — HOLD: canon body absent. Only the declaration
  `__declspec(noalias) void __stdcall FUN_00d9b240(int key, unsigned int* out);` exists in
  the canon file; no body anywhere in it, and the ledger trace contains only the MapD9
  struct declaration block. Draft side: swap_key_value(key)->key as u32 is an invented
  placeholder body, NOT canon — it must not be treated as an implementation of this row.

## Test record

None — scoped tests were not run (blocked by the execution-risk stop before any build).
Planned scope for the finisher: `cargo test -p fo3_physics b066_aabb_tree` under
flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR
inside the clone, target deleted afterwards.

## Commit

None (blocked). Working tree of vv-15: untouched draft tree at 87933ab as cloned.

## Summary counts (24 queue rows)

- (a) matched as drafted, flip-ready: 15
- (b) differing/missing, fix specified above, needs finisher + independent re-audit: 7
  (00d9bf30, 00d9c110, 00d9c180, 00d9c320, 00d9c360, 00d9c520, 00d9d650)
- (c) named holds: 2 (00d9afe0, 00d9b240 — canon bodies absent from the canon file)
