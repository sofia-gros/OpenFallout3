# S2-VV-15F STATUS — hkaabbtree.cpp verification finisher (ledger-G140, 24 queue rows)

Lane: VV-15F (finisher, succeeding VV-15). File: src/havok/common/internal/collide/tree/aabbtree/hkaabbtree.cpp
Predecessor record: ~/workspace/openfallout3/S2-VV-15-STATUS.md (analysis complete; stopped by an
execution-risk notice on the project's own git output before any clone/build work).
Owner pre-authorization (2026-12-07 14:57 JST + standing rule 2026-11-26): git/edit/build/test
inside this project's own clones proceeds; a flag on the project's own output does not park the
pipeline. This lane proceeded under that authorization.

## Clone state (verified 2026-12-07 16:13 JST)

- ~/workspace/openfallout3/vm-drafts/vv-15 @ 87933ab, branch nextwave-b066-draft, clean tree,
  identity sofia-gros <sofiagros4@gmail.com>. Usable as-is; no re-clone needed. Never pushed.
- Draft: crates/fo3_physics/src/b066_aabb_tree.rs (252 lines at base).
- Canon re-read in full by this lane (1192 lines) and every (b) spec below was checked against
  the canon body itself before editing; the canon body is the authority.

## Work log

- [x] Clone verified.
- [x] Canon bodies for all 7 (b) rows re-verified against VV-15's specs (all specs confirmed;
  shuffle 0xc4 over unpackhi(v, CONST) independently decoded: unpackhi = [v2, C2, v3, C3],
  shuffle selects [v0, v1, t0=v2, t3=CONST.w] — matches the spec's [v0,v1,v2,const_w]).
- [x] Implement 7 (b) fixes.
- [x] Scoped tests (see Test record).
- [x] Local commit e9c2056. Never pushed.

## (b) implementation records (this lane, 2026-12-07)

All in crates/fo3_physics/src/b066_aabb_tree.rs unless noted; each spec re-verified against the
canon body in f3_decomp/.../hkaabbtree.cpp by this lane before editing.

- 00d9bf30 AllocateRecords — IMPLEMENTED (new module b066_aabb_tree_missing.rs, wired in lib.rs):
  RecordStore::allocate_records. Canon trace reproduced: oldCount saved; cap = capFlags &
  0x3fffffff; if cap < n { nc = cap+cap; if n >= nc { nc = newSize } grow }; k = n − itemCount;
  do-while zeroing of the flag field (unk10) for the k new records starting at itemCount;
  itemCount = newSize; free-list refill inlined with its own doubling grow (elem-size 2 seam)
  and pushes newSize−1 downto oldCount; returns the record position iff (u16)index != 0x7fff.
  Realloc itself is represented by Vec growth + cap_flags bookkeeping (allocator-internal seam).
- 00d9c110 ctor — FIXED: TransformHolder gains head_first/head_second, both assigned from a
  global-vector seam parameter (value not invented in code), before the (1,1,1,0) scale vectors
  and the m10=0 / m14=0x7fffffff / m18=0 resets. new() now takes the seam parameter.
- 00d9c180 ctor — FIXED: reciprocal_correct (wrong [v2,v1,v0,v3] shuffle, exact-division only)
  replaced by ReciprocalHolder::new(a, b, c, constant): copies A/B/C to the three head fields;
  shuffled = [v0, v1, v2, constant.w] (shuffle 0xc4 over unpackhi(v, CONST), independently
  re-decoded by this lane); r = reciprocal (scalar stand-in for the hardware approximation);
  result = (r + r) − ((r × shuffled) × r); then field16 = 0, field24 = 0, limit = 0x7fff.
  Constant vector arrives via the seam parameter; its value is not invented in code.
- 00d9c320 Destroy — FIXED: destroy_with_flag replaced by OwnedObject::destroy: vtable marker
  assigned first (global value via seam parameter), then base-release seam, then sub-release
  seam, then iff flags & 1 the free seam; returns &mut Self (canon's return-this).
- 00d9c360 TraverseTree — FIXED: traverse_tree rewritten to the canon loop. No visited list
  (invented side effect removed), returns (). Non-leaf step moves to the child first, then
  pushes that child's sibling — including None when the sibling key is 0x7fffffff, exactly as
  canon pushes the null sibling. Null start returns immediately. A popped null node is treated
  as a leaf for the pop step (canon dereferences it — undefined behaviour, out of target per
  RULES.md; recorded here as the representation choice).
- 00d9c520 TraverseNodeTree — IMPLEMENTED (b066_aabb_tree_missing.rs): traverse_node_tree with
  resolver seams (entry-offset / child resolution), stack capacity state starting at
  0x80000080, resize seam called when count == capacity & 0x3fffffff before the store, the
  resolved child (or None for sibling key 0x7fff) pushed each non-leaf step, and after the loop
  the free seam called with (capacity & 0x3fffffff) × 4 bytes iff the sign bit is clear. Same
  null-node representation choice as 00d9c360.
- 00d9d650 BuildTree — IMPLEMENTED (b066_aabb_tree_missing.rs): TreeBuilder::build_tree with
  pool-grow / root-pop / build-subtree seams. node_count = n recorded first; n == 0 stops.
  Otherwise: out sized to n; pool grow called with 2n−1; root popped via seam; root flags
  |= 0x7fffffff; tmp copies made with max assigned before min; n == 1 finishes the leaf
  (key_first = keys[0], leaf bit set, tail = 0x7fffffff, bounds = tmp[0], out[0] = root_index);
  n > 1 delegates to the subtree seam (callee outside this file's queue) with depth 0; then
  merge_build_nodes (same trace as the verified merge_node, over BuildNode) with
  (root, root_index, 0x7fffffff), then traverse_tree over a read-only node view (child key /
  flags / sibling mapped from the build node fields; traversal mutates nothing in canon).

## (a) 15 rows matched as drafted — flip-ready pending the test leg below

00d9af30, 00d9b450, 00d9be20, 00d9be30, 00d9bed0, 00d9be50, 00d9bef0, 00d9c010, 00d9c090,
00d9c210, 00d9c280, 00d9c450, 00d9c7d0, 00d9cd80, 00d9ce00.
Element records: S2-VV-15-STATUS.md (unchanged by this lane). Test leg: see Test record below.

## (b) 7 rows fixed/implemented by this lane — NOT flip-ready (independent re-audit required)

00d9bf30, 00d9c110, 00d9c180, 00d9c320, 00d9c360, 00d9c520, 00d9d650 — see the implementation
records in the work log above. Per the UNPROVEN-MARKER GATE these rows were implemented by this
lane and therefore cannot be flipped by this lane; they need a separate independent re-audit.

## (c) 2 named holds — unchanged

- 00d9afe0 — HOLD: canon body absent from the canon file (declaration + call site only).
- 00d9b240 — HOLD: canon body absent (declaration only). The draft's swap_key_value placeholder
  is NOT an implementation of this row and is not counted as one.

## Test record

Command: `cargo test -p fo3_physics b066_aabb_tree` in vm-drafts/vv-15, under
flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR=target-vv15f (deleted after the run).
Result: 16 passed / 0 failed (lib unittests; 40 filtered out). Breakdown: 10 in
b066_aabb_tree (6 pre-existing + 4 new for the c110/c180/c320/c360 fixes) and 6 in
b066_aabb_tree_missing (allocate_records_grows_and_refills, traverse_node_tree_walks_and_frees,
traverse_node_tree_none_start, build_tree_single_leaf, build_tree_zero,
build_tree_two_via_subtree). Two integration test binaries matched 0 tests under the filter.
This is the test leg that was missing for the 15 (a) rows.
Note: the first attempt waited ~18 min for the flock and then failed before compiling
(`cargo` not on PATH in the bare shell); the re-run with the rustup toolchain PATH prepended
built in 1m50s once it held the lock and passed in full. No test failures at any point.

## Commit

e9c2056 "VV-15F: hkaabbtree fixes (G140)" on branch nextwave-b066-draft in
~/workspace/openfallout3/vm-drafts/vv-15 (3 files: b066_aabb_tree.rs, new
b066_aabb_tree_missing.rs, lib.rs wiring). Local only — never pushed. Working tree clean.

## Summary counts (24 queue rows)

- (a) matched as drafted, flip-ready: 15 — element records in S2-VV-15-STATUS.md, test leg above.
- (b) fixed/implemented by this lane, NOT flip-ready (independent re-audit required): 7.
- (c) named holds unchanged: 2 (00d9afe0, 00d9b240 — canon bodies absent from the canon file).
