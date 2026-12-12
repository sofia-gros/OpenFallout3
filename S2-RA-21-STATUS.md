# S2-RA-21 STATUS — independent re-audit of the 7 VV-15F rows in hkaabbtree.cpp (ledger-G140)

Lane: RA-21 (independent re-audit; judge ≠ implementer — this lane implemented none of the code judged).
File: src/havok/common/internal/collide/tree/aabbtree/hkaabbtree.cpp
Final form judged: commit e9c2056 in ~/workspace/openfallout3/vm-drafts/vv-15 (branch nextwave-b066-draft);
port code in crates/fo3_physics/src/b066_aabb_tree.rs and crates/fo3_physics/src/b066_aabb_tree_missing.rs.
Canon read in full by this lane (1,192 lines); ledger-G140 traces for all 7 rows read; element-v1 traces
below were built by this lane from the canon bodies themselves, then compared element by element.

## ⚠ Execution-risk flag (recorded, not parked)

The `git clone --local` creating the test clone (vm-drafts/ra-21) returned with a system
execution-risk notice attached to the project's own git output. Per the owner's explicit
pre-authorization (2026-12-07 14:57 JST, restated in this lane's brief), the flag is recorded
here and the work continued. No content outside this project's own worktrees was touched.

## Per-row verdicts

### 00d9bf30 AllocateRecords — PASS

Canon trace (mine): oldCount=itemCount; n=newSize; cap=capFlags&0x3fffffff; IF (i32)cap<n
{ nc=cap+cap; IF n>=(i32)nc nc=newSize; realloc(data,nc,elem 0x14) }; k=n−itemCount;
rec=data+itemCount; IF k>0 do { IF rec rec->unk10=0; ++rec } while(--k!=0); itemCount=newSize;
CALL free.refill(newSize,oldCount) — refill: capF=freeCap&0x3fffffff; IF capF<newSize
{ nc=capF+capF; IF newSize>=nc nc=newSize; realloc(freeData,nc,elem 2) }; FOR i=newSize−1 downto
oldCount push(i); id=*apIndex; IF (u16)id!=0x7fff *apOutRec=data+(u16)id.
Port (RecordStore::allocate_records): old_count saved first; same masked-cap test; same doubling
with n>=nc→nc=n; zeroing loop runs exactly k times over records[itemCount..] clearing only the
flag field, guarded by k>0, do-while form (body, decrement, stop at 0); item_count=new_size
assigned after zeroing and before refill; refill doubling on free_cap_flags in the same form,
then pushes n−1 downto old_count in that order; returns Some((u16)index) iff (u16)index!=0x7fff,
else None. Every condition, constant (0x3fffffff, 0x7fff), order and iteration count matches.
Representation notes (not deviations): realloc itself is Vec growth + cap_flags bookkeeping
(allocator-internal seam, elem sizes 0x14/2 live inside the seam); canon's per-iteration
`rec != 0` test has no counterpart because the port indexes owned storage (a null data pointer
is not a representable state); the return is a record position (index) where canon writes a
pointer data+(u16)id — same offset semantics; an extra `records.resize(n)` guards the case
cap>=n but storage shorter than n, a state canon's capacity invariant excludes.

### 00d9c520 TraverseNodeTree — PASS

Canon trace (mine): IF node!=0 { stack: elements=inline[128], count=0, capacity=0x80000080;
WHILE true { IF (node->unk10&0x8000)!=0 { IF count==0 break; node=elements[count−1]; count-- }
ELSE { node=resolver.GetEntryOffset(node->unk0C); child = node->unk12!=0x7fff ?
resolver.ResolveChild(node->unk12) : 0; IF count==(capacity&0x3fffffff) resize(alloc,stack,4);
elements[count]=child; count++ } }; capacity=nodeStack.capacity; count=0;
IF !(capacity&0x80000000) Free(elements,(capacity&0x3fffffff)*4) }.
Port (traverse_node_tree): None start returns before any stack work (canon's node!=0 guard —
including no free call, matching canon, which skips the whole body); capacity_flags starts at
0x80000080; leaf test flags&0x8000; leaf: empty stack breaks, else pop; non-leaf: resolve_entry
on the current node's child_key first, then the child is read from the NEW node's sibling_key
(Some(resolve_child) iff sibling_key!=0x7fff, else None); resize seam invoked iff
stack.len == capacity&0x3fffffff, BEFORE the push; push every step. After the loop the free seam
is called with (capacity&0x3fffffff)*4 iff the sign bit is clear. All elements match, including
the resize-before-store position VV-15's spec called out.
Representation notes: canon's post-loop count=0 store is unobservable (local stack discarded)
and not modelled; elem size 4 is inside the resize seam. Null-node treatment: see the UB section
below — I agree with VV-15F's choice.

### 00d9d650 BuildTree — PASS

Canon trace (mine): nodeCount=n; IF n { out.SetSizeAndGrow(n); pool.grow(2n−1,&root,&idx);
root=pool.PopItem(&root,&idx,&idx); root->m_28 |= 0x7fffffff; tmp.SetSizeAndGrow(n);
FOR i in 0..n { tmp[i].max=aabbs[i].max; tmp[i].min=aabbs[i].min } (max BEFORE min);
IF n==1 { root.setLeaf(keys[0]) i.e. m_20=keys[0], m_28|=0x80000000; root->m_2c=0x7fffffff;
root->bounds=tmp[0]; out[0]=idx } ELSE build-subtree(tmp.data,keys,n,root,out,0);
MergeNode(root,idx,0x7fffffff); TraverseTree(root,0) }.
Port (TreeBuilder::build_tree): node_count=n recorded first; n==0 returns (canon's IF(n)
guard); out resized to n; grow_pool seam called with 2n−1; pop_root seam supplies the root
(the seam also sets root_index, modelling PopItem's &idx out-param); flags |= 0x7fffffff;
tmp copies assign max_corner before min_corner per element, in index order; n==1: key_first=
keys[0] then flags|=0x80000000 (setLeaf's two stores, same order), tail=0x7fffffff,
bounds=tmp[0], out[0]=root_index; n>1: build_subtree seam with (tmp, keys, n, nodes, root, out,
depth 0); then merge_build_nodes(root, root_index, 0x7fffffff) — whose own trace I verified
against canon MergeNode 00d9af30 element by element (tail first; child flags
(f&0x80000000)|a; recurse left (unk20,unk24), right (unk24,tail); min then max) — then
traverse_tree over a read view mapping key_first→child (offset 0x20), flags→flags (0x28),
tail→sibling (0x2c), matching the canon node layout. All elements match.
Representation notes: n is derived from the aabbs slice length (canon takes n as a parameter;
the seam contract makes them the same value); out is cleared before resize where canon's
SetSizeAndGrow default-constructs only grown slots — prior contents of `out` are not part of
the canon trace (every slot is written by the leaf/subtree paths); the traversal runs on a
copied view because canon's TraverseTree mutates nothing but its local stack.

### 00d9c110 TransformHolder — PASS

Canon trace (mine): m40 = globalVec; m50 = globalVec; v.set(1,1,1,0); m10=0; m18=0;
m14=0x7fffffff; m60=v; m70=v. (Both head fields assigned BEFORE the set call and the resets.)
Port (TransformHolder::new(global_vector)): head_first=global_vector, head_second=
global_vector — both from the seam parameter, the global's value not invented in code — then
field16(m10)=0, field20(m14)=0x7fffffff, field24(m18)=0, scale(m60)=scale2(m70)=[1,1,1,0].
All values and the head-before-rest grouping match.
Note (not a deviation): in the struct literal the m14 store is written before the m18 store,
where canon's body orders m18 before m14. These are constant stores to two disjoint fields
with no intervening call or read; their relative order is unobservable in the defined trace.
Named here for completeness.

### 00d9c180 ReciprocalHolder — PASS

Canon trace (mine): unk40=A; unk50=B; unk60=C; v=C; t=unpackhi(v,CONST)=[v2,CONST2,v3,CONST3];
shuffled=shuffle_ps(v,t,0xc4)=[v0,v1,t0,t3]=[v0,v1,v2,CONST.w] (imm 0xc4 decoded independently
by this lane: lanes 0,1 from v; lane 2 = t lane 0; lane 3 = t lane 3); r=rcp_ps(shuffled);
r2=(r*shuffled)*r; unk70=(r+r)−r2; unk10=0; unk18=0; unk14=0x7fff.
Port (ReciprocalHolder::new(a,b,c,constant)): first/second/third copies in order; shuffled=
[v0,v1,v2,constant[3]]; per element r=1/shuffled; corrected=(r+r)−((r*shuffled)*r) — same
operand grouping ((r·s) first, then ·r), same add-then-subtract order; then field16(unk10)=0,
limit(unk14)=0x7fff, field24(unk18)=0. All elements match.
Representation notes: _mm_rcp_ps (hardware approximation) is represented by the exact scalar
reciprocal; the correction formula's operation sequence is element-identical, so the residual
difference is only the approximation instruction's low-bit behaviour — the same standing
precedent as _mm_min_ps/_mm_max_ps represented elementwise in this file's flip-ready
MergeNode row. The constant vector arrives via the seam; its value is not invented in code.
The m14/m18 store-order note from 00d9c110 applies identically here (disjoint constant stores,
unobservable).

### 00d9c320 OwnedObject::destroy — PASS

Canon trace (mine): m_vptr = &globalVtable; CALL BaseRelease(); CALL sub.Release();
IF flags&1 { Free(this, 0x80) via thread allocator }; RET this.
Port (OwnedObject::destroy): vtable field assigned from the seam marker first; base_release
seam; sub_release seam; free seam iff flags&1 != 0; returns &mut Self (canon's return-this).
Order, condition and return all match. Representation note: the 0x80 byte size lives inside
the free seam (allocator-internal).

### 00d9c360 traverse_tree — PASS

Canon trace (mine): IF !node RET; stack (128 inline, capacity state 0x80000080); LOOP {
IF node->flags&0x80000000 { IF stack empty break; node=stack.pop; continue };
node=collection.get(node->child_atom); sibling = node->sibling!=0x7fffffff ?
collection.get(node->sibling) : 0; stack.push(sibling) }; stack.release().
Port (traverse_tree): None start returns immediately; loop tests the current node's
flags&0x80000000 at the top; leaf: empty stack breaks, else pop and continue; non-leaf: move
to child first, then push that child's sibling — None when the sibling key is 0x7fffffff,
pushed exactly as canon pushes the null sibling; no visitation record (VV-15's invented side
effect is gone). All trace elements match.
Representation notes: the stack's spill/resize inside AddBack and the release() ReturnMemory
are the inline array's allocator internals, represented by Vec growth/drop (no seam); they do
not touch the traversal trace (node sequence, push/pop order). Canon resolves nodes through
the collection by key; the port indexes the node slice directly — same resolution semantics
under the seam contract.

## Undefined-behaviour treatment — explicit agreement

VV-15F's choice: a popped null node (a null sibling pushed by the parent step, then popped)
is treated as a leaf for the pop step in both traverse_tree (00d9c360) and traverse_node_tree
(00d9c520). Canon dereferences the null node on the next iteration (node->flags /
node->unk10), which is undefined behaviour with no defined result. Per RULES.md, behaviour
for which the original has no defined result is outside the 100% target. I AGREE with the
treatment: on every execution where canon's behaviour is defined (no null is ever popped),
the port's trace is element-identical; the port's continuation after a null pop governs only
post-UB behaviour, which is not a target. Recorded here as required, not counted as a
mismatch for either row.

## Test record

Run by this lane in a fresh local clone: `git clone --local` from vm-drafts/vv-15 into
vm-drafts/ra-21, checkout e9c2056. Command: `cargo test -p fo3_physics b066_aabb_tree` under
flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR=target-ra21 inside the clone (deleted after the run), toolchain
/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin.
Result: EXIT=0 — **16 passed / 0 failed** (lib unittests; 40 filtered out): 10 in
b066_aabb_tree (incl. transform_holder_heads, reciprocal_holder_shuffle_and_correction,
destroy_order_and_flag, traverse_tree_terminates) and 6 in b066_aabb_tree_missing
(allocate_records_grows_and_refills, traverse_node_tree_walks_and_frees,
traverse_node_tree_none_start, build_tree_single_leaf, build_tree_zero,
build_tree_two_via_subtree). Two integration test binaries matched 0 tests under the filter.
This independently reproduces VV-15F's reported 16/16.
Note: the first attempt was SIGTERM-killed by the runtime after ~7 min while waiting on the
flock (another lane held the lock; ~0 CPU used, no output, no compile started); the re-run
acquired the lock, built, and passed in full. No test failure occurred at any point.

## Summary (7 rows judged)

- PASS: 7 (00d9bf30, 00d9c110, 00d9c180, 00d9c320, 00d9c360, 00d9c520, 00d9d650)
- MISMATCH: 0
- Scope note: this re-audit covers only the 7 VV-15F rows. The file's other 15 rows were
  flip-ready from VV-15/VV-15F and were not re-judged here; the 2 named holds (00d9afe0,
  00d9b240 — canon bodies absent from the canon file) are unchanged, so this file does NOT
  complete on these PASSes alone. No ledger edits, no flips, no push by this lane.
