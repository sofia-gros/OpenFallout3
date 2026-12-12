# S2-RA-NISKIN-FULL STATUS — FULL per-item element re-audit of the 43 pending NISKIN rows (VM lane, read-only)

Lane: S2-RA-NISKIN-FULL. No builds, no tests, no code changes, NO flips
made in this lane — the coordinator applies flips from the certified
PASS list below.

Scope: all 43 rows left pending by S2-RR-NISKIN (S2-RR-NISKIN-STATUS.md
§(b)): the 36 existence-mapped-only rows (B3) audited in full here, plus
the 7 rows carrying named modelled items (B1: 0084b7b0; B2: 00840280,
0084b220, 0084b2b0, 0084afd0, 0084b010, 0084b710), each settled from
canon evidence or kept UNPROVEN with the reason named.

## Evidence base

- Port code: PC worktree A:\Project\openfo3-s2-w29 @ **7d2e099**
  (verified via SSH helper: `git rev-parse HEAD` =
  7d2e09983b5a91dc4ce944dee882cc7dbec1b711, tree clean). Audited files
  SHA-256-verified against the PC: fo3_gamebryo_core/src/skin_partition.rs
  = 5e59203f…b647 (identical), fo3_nif/src/blocks/geometry.rs =
  db973c2c…8f1 (identical), fo3_nif/src/blocks/skin.rs = 18d83759…fe3
  (identical), fo3_gamebryo_core/src/geometry.rs PC hash ed76d44d…7969 =
  the S2-W2-NISKIN-FIX1 record's hash; the VM scratch copy audited is
  the d240a12 copy with exactly the FIX1 2-line dereference change
  (geometry.rs:794/805 `transform_point_from_left(*normal)`) applied —
  semantics unchanged per S2-W2-NISKIN-FIX1-STATUS.md. Scratch copies +
  per-row ledger traces: ~/workspace/openfallout3/step2-scratch-ra-niskin-full/.
- Canon: f3_decomp C++ — nimain/niskinpartition.cpp (2599 lines, read in
  full), nimain/nigeometry.cpp (1723 lines, read in full),
  nimain/nibound.inl (NiBound::Update), nimain/nigeometry_decls.h
  (PreviousBound inline), nimain/console/nimatrix3.cpp
  (FUN_00a588a0), nimain/niobjectnet.cpp (checked for FUN_00a5c6a0 —
  see 006ce510). Ledger traces G069 (niskinpartition) / G067
  (nigeometry) cross-checked per row.
- Binary arbitration (VM copy playercam-work/Fallout3.exe, objdump):
  - 0x0082bf90 = NiStream::ReadFixedString (callee of the <0x14010001
    branch in NiGeometry::LoadBinary at 0x84b8f1; the >= branch calls
    ReadStringTableEntry 0x0082bee0 at 0x84b8ff): reads a **u32 length**,
    then reads exactly `length` bytes (component size 1), writes a NUL
    into its LOCAL buffer at [length] (not consumed from the stream),
    assigns via NiFixedString-from-char* (0x8242a0). Length >= 0x400
    takes a heap-buffer path with identical stream consumption.
  - 0x00840280: `mov eax, 0x0108f468; ret` — the shared-data global is
    at binary VA 0x0108f468, in the zero-initialized (BSS) tail of
    .data (RVA 0xC8F468 > .data raw size end 0xC6C800): no file-image
    contents, no initializer located.
  - 0x0083a420: `mov eax, 0x0108f40c; ret` — returns the address of a
    runtime-initialized object at 0x0108f40c (also BSS tail).
  - 0x0084aa40 = NiBound::TransformPoint (called from UpdateWorldBound
    0x84b35a): tail at 0x84aaed–0x84aaf3 computes
    `radius = transform_scale (transform+0x30) * radius (bound+0xc)`
    and stores it back — **the radius IS multiplied by the world
    transform's scale**.
  - ReduceGroupWeights (0x84e9f0): least-weight initializer loaded by
    `flds 0x00db9568` at 0x84eb2f; the constant at 0x00db9568 is
    0x7f7fffff = **f32::MAX** (3.4028234663852886e+38) — the port's
    `least = f32::MAX` is exact; likewise PopulateSkinData's
    extraction marker −3.4028234663852886e+38f matches canon verbatim.
- Build/test evidence stands and is not re-litigated: S2-BATCH-3 PASS
  at w29 @ 7d2e099 (cargo check fo3_gamebryo_core + fo3_nif exit 0;
  tests 4 + 3 passed / 0 failed) + VM check PASS S2-CK-BATCH-B2 at the
  same HEAD (per S2-RR-NISKIN-STATUS.md). Every PASS row below is
  flip-eligible on that evidence at that HEAD.
- Naming grep: `FUN_|DAT_|Cls_|param_|unk_|GlobalObject` over all 4
  audited files (skin_partition.rs, geometry.rs gamebryo, port
  geometry.rs/skin.rs fo3_nif): **ZERO matches**.

## Seam judgements (StreamState / SaveStreamState / recording collaborators)

- **0084b220 ReplaceModelData — seam PRESERVES this row's behaviour.**
  Canon (nigeometry.cpp FUN_00a80680 body, read verbatim): `if (data) {
  if (collision) { Unk25(); State{value=0.0f, flag0..flag4=0} (9 bytes,
  zeroed); Unk24(&state); } m_spGeometryData = data; }`. Port:
  data-gate → collision-gate → reset_simple() (= Unk25, no args) →
  reset_with_state(&CollisionResetState::zeroed()) where the port state
  is {f32 0.0, [u8;5] zeroed} = the same 9 bytes → swap, in the same
  order. The port's CollisionObjectState is the port's collision-object
  type everywhere in this crate; the two calls, their order and the
  bit-exact zeroed argument are all present. The callees' internal
  effects are the collision object's own TU scope, not this row. PASS.
- **0084b970 SaveBinary — seam PRESERVES this row's behaviour.**
  Canon: base SaveBinary → stream.vfn_30(geometryData) →
  stream.vfn_30(skinInstance) → u32, u32, u8 value writes (material
  count / active material / data-dirty; binary at 0x84b981/0x84b991
  confirms the two vfn_30 calls on +0xb8/+0xbc in order). Port:
  av.save_binary records the base call (base_save_count), then
  save_link_id(data), save_link_id(skin), write_u32(materials.len()),
  write_u32(active_material), write_u8(data_dirty) — same sequence,
  same widths. SaveStreamState records link IDs and bytes in call
  order, which is exactly this row's observable output. PASS.
- **0084b710 LinkObject — seam does NOT preserve this row.** Canon
  (nigeometry.cpp FUN_00a80b50 body): base LinkObject, then
  `m_spGeometryData = (NiGeometryData*)stream.GetLoadedObject();
  m_spSkinningInstance = stream.GetLoadedObject();` — both assignments
  UNCONDITIONAL (a null pop clears the field; any popped object is
  assigned, cast). Port link_object assigns only when the pop returns
  Some AND the LoadedObject variant matches (GeometryData for the
  first, SkinInstance for the second): an empty queue leaves the old
  value in place where canon writes null, and a mismatched-type pop is
  consumed but dropped where canon assigns it. Genuine divergence —
  MISMATCH (see table).
- **0084afd0 RegisterStreamables — the seam is not the problem; the
  data guard is.** StreamState.register records IDs in call order
  (base → data → skin), matching canon's call sequence; but canon
  dereferences the geometry-data pointer at +0xb8 UNCONDITIONALLY
  (`(*(RegObj**)((char*)this + 0xb8))->vReg(kStream)`, decomp body
  read verbatim) while the port guards it with `if let Some(data)`.
  Identical when data is present; differs on the null path — MISMATCH
  (same adjudication as the coordinator's TESOBJREFR 008f9cf0
  overrule). The skin-instance guard matches canon (canon checks
  pSecondRegObj != 0).

## Verdict counts

- **PASS: 25** (flip-eligible, list below)
- **MISMATCH: 10**
- **UNPROVEN: 8**
- Total audited: 43. No row was sampled; every row below was compared
  element by element (names, every if/while condition, assignment/call
  order, constants) against the decomp body and the ledger trace, with
  binary arbitration where noted.

## (a) PASS — 25 rows, flip-eligible on S2-BATCH-3 PASS @ 7d2e099

### niskinpartition.cpp / skin_partition.rs (17, incl. the nigeometry divergent row 0084b7b0 as item 1)

1. **0084b7b0** — NiGeometry::LoadBinary material part (divergent,
   fo3_nif MaterialData::read_with_version). All RA-proven elements
   stand (interleaved name/extra-data per material at >= 0x14020005,
   active material after the loop, legacy branch >= 0x05000015,
   data-dirty as a separate IF at >= 0x14020007); the one modelled
   element is now SETTLED by the binary: ReadFixedString (0x82bf90)
   consumes u32 length + exactly length bytes, no terminator from the
   stream — the port's `read_u32` + `read_exact(len)` is byte-exact.
   (Port-internal note: the name is stored via from_utf8_lossy; canon
   stores the raw bytes as a fixed string — stream consumption and
   all valid-text values are identical.)
2. **0084d630** — WeightMap insert-or-update (canon FUN_00a82050).
   GetIndex bucket walk, Compare gate updates weight and returns;
   else GetNode + Initialize (weight stored at +8 before key at +4 —
   canon FUN_00a82600 order, port initialize_node same order), head
   insertion, ++count. Port matches element for element (37 buckets,
   hash = key % 37 as in the WeightMap Initialize body in the same
   TU).
3. **0084d7f0** — ContainsAllValues. Canon: for each of the argument
   records (8-byte records, key u16 at +0, count at arg+8) binary-search
   the key in m_pusData[0..m_uCount] (element size 2, u16 comparator
   FUN_00a81b80); any miss returns 0, else 1. Port: binary_search of
   record.bone over elements() per record, false on any miss. Exact.
4. **0084d8e0** — BuildVertexRemapTable. 0xffff fill over pkData
   vertex count; per triangle (geometry.triangle_vertex_indices in
   partition triangle order) first-seen old index gets (u16)(lNew++);
   source-index array allocated at lNew, num_vertices = lNew, inverse
   fill for used vertices only, returns old→new table. Port matches
   verbatim (decomp FUN_00a822d0 body).
5. **0084da00** — BuildTriangleList. Allocate triangles×3; per
   triangle fetch source indices, write remap[idx0..2] at i*3. Port
   matches verbatim (decomp FUN_00a82400 body).
6. **0084dad0** — RendererRegisteredObject::destroy (canon
   FUN_00a824d0). Elements in order: renderer-unregister call
   (vtable[64]) iff the renderer exists — port takes the renderer as
   a parameter (the canon global ms_pRenderer) and records the
   object_id in the registry's unregistered list; held block: iff
   present and its refcount word != 0, the release function is invoked
   with argument 3 — port records release_argument = Some(3); iff
   refcount == 0 the block base is deallocated — port sets
   deallocated; base destruction last — port sets base_destroyed
   last. (The vtable-pointer reset itself has no Rust counterpart and
   no observable state in the port model.)
7. **0084db30** — merge_group_weights. 3 group indices in order; per
   entry, bucket-chain walk; on KeysEqual, skip iff
   !(previousWeight < newWeight), else fall through to
   insert-or-update(key, newWeight) (canon calls FUN_00a82050 = row
   0084d630). Port reproduces the goto-nextItem control flow exactly
   (skip flag + break + conditional insert).
8. **0084dc20** — WeightNodePool::free_node (canon PoolFreeUIntNode).
   Order preserved: weight(+8) = 0.0 first, then key(+4) = 0,
   active-count decrement, node becomes the free-list head (port: Vec
   tail is the LIFO head; no consumer in the TU observes list order).
   The global spinlock Lock / InterlockedCompareExchange unlock pair
   is synchronization only and is elided; the decrement is saturating
   in the port, differing from canon's wrapping `--` only in the
   count==0 underflow (double-free) state.
9. **0084dd80** — merge_count (canon GetMergeCount). Construct merge
   iterator over (this, other), count GetNext() calls until AtEnd.
   Port identical. (Iterator-seed note under 0084de00 applies.)
10. **0084de00** — SortedIndexList::merge (canon ListMerge::Merge).
    Iterator seeded with both lists' first values; total =
    countA + countB allocated; while either current != 0xffff append
    Next(); old buffer freed; capacity field = total, data = new
    buffer, count = written. Port identical, with one confined
    difference: canon reads m_pusData[0] directly for the seed while
    the port's get(0) yields the 0xffff sentinel for an empty list —
    the two agree whenever the canon buffer exists (canon lists are
    sentinel-terminated); they differ only if canon's pointer is null,
    where canon dereferences null.
11. **0084dea0** — triangle_groups_contained (canon FUN_00a82890).
    For i in 0..3: ContainsAllValues on the group at
    (char*)base + triangle[i]*12 (12-byte group stride: items ptr,
    unk04, count — port VertexBoneWeights entries + len); any failure
    returns 0, else 1. Port matches (and composes row 0084d7f0).
12. **0084dee0** — populate_skin_data. Verified against the decomp
    body (FUN_00a828d0) in full: bone count = max(source count,
    bonesPerVertex) via `n <= uc → n = uc`; num_triangles :=
    geometry VERTEX count (canon quirk, port replicates); palette
    fill with 0 padding; SplitTriangles → ExpandTriangles → free
    remap call order via the PartitionSplitter trait seam (callees are
    other rows; this row's call sequence/arguments preserved);
    weights branch: palette-index table (table[palette[i]] = i over
    source count), per-vertex group copy into wpv-sized temporaries,
    zero fill, wpv extraction rounds taking the strict-> maximum
    (first wins ties) and stamping −FLT_MAX (constant verbatim);
    non-weights branch: per-source-entry weight lookup by key with
    0.0 default, zero padding to bone count; zero-palette branch:
    bone indices = (u8)j per vertex. Two confined notes: (i) the port
    bounds the group-copy loop at wpv where canon copies g->count
    entries into wpv-sized heap buffers — divergence only where canon
    overflows its own buffers (undefined state); (ii) the port's
    palette-index table is zero-initialized where canon's is
    uninitialized — read only through group keys, whose out-of-palette
    values are undefined in canon.
13. **0084e350** — append_matching_indices. Scan first `count`
    values; on equality, iff count==capacity grow via the set-size
    function with n = capacity>0 ? capacity*2 : 1, then store (u16)i
    at [count++]. Port matches verbatim (growth path only; the
    set-size row's shrink behaviour is judged at 0084dd20).
14. **0084e9e0** — PartitionKeyTriple::new (canon FUN_00a833a0 ctor):
    three i32 words zeroed. Port identical.
15. **0084e9f0** — reduce_group_weights. Verified against the decomp
    body (SkinWeights Processor::ReduceGroupWeights) in full:
    BuildIndexMappings(order, reverse, true) via the geometry trait
    seam; non-degenerate gate (all three pairwise !=); MergeGroupWeights;
    count > maxTriangle loop: least scan over map Begin/Next with
    least init = f32::MAX (binary-proven, above) and remove = argmin
    bone (strict <, first wins); per corner, linked-vertices walk —
    port's `compare_vertices(...) == 0` matches canon's
    `!CompareVertices(...)` because canon's CompareVertices returns
    an int comparison (0 = equal), and the walk continues while equal,
    adding SameBones neighbours (port's bone-list comparison =
    Group::SameBones verbatim); removal: group->Remove (ordered
    shift-remove = port entries.remove), empty group → cleanup +
    return false (port drops the Vec tables = canon's three
    NiFreeAlias calls), else NormalizeWeights; --count == maxTriangle
    breaks, else map remove-all (FUN_00b601a0, the map's clear — its
    two call sites and Cleanup's double-call pattern in this TU fix
    its semantics) and re-merge; remove-all after every processed
    triangle; final per-vertex pass: count > maxVertex → descending
    float sort (FUN_00ec6f20 + CompareFloatDescending; port sort_by
    descending weight — tie order is unspecified by canon's qsort),
    count = maxVertex, NormalizeWeights; cleanup, return true. The
    map's Begin/Next in the port reproduce the decomp Next body
    (chain advance, else next non-empty bucket from hash(bone)+1).
16. **0084f3e0** — build_bone_lod_controller_sets. Verified against
    the decomp body (FUN_00a83d40) in full. Remap branch: keys =
    remap[verts]; per corner, EVERY set with key == keys[corner]
    (no break) gains the union of the 3 vertices' bones (Find-gated)
    and is re-sorted (FUN_00ec6f20 u16 ascending = port sort_unstable);
    if none found, a new keyed set is built the same way, sorted, and
    Add()ed (BoneArray growth 2×/1 = port list add). Non-remap branch:
    degenerate triangles skipped; new set built corner by corner with
    the FUN_00a82710 growth formula (capacity>0 ? 2*capacity : 1 —
    port push); sorted; containment sweep: other.Contains(set) →
    discard new set and break; set.Contains(other) → delete other,
    move last into its slot, re-examine same index; append iff the
    sweep ran off the end (with Realloc growth). Contains =
    ContainsSortedSubset (Holder body in this TU). Port matches
    element for element.
17. **0084fdb0** — SkinPartitionSet::get_viewer_strings (canon
    FUN_00a846e0). Base strings first (canon SkinObjectBase::
    GetViewerStrings — port takes them as the base_strings parameter),
    then the RTTI name string "NiSkinPartition", then per partition
    SkinSprintf(acTemp, 32, "Partition %d = %d bones", i, boneCount)
    — the format string is in the ledger trace verbatim and the port's
    format! reproduces it exactly, with num_bones as the count.

### nigeometry.cpp / geometry.rs (8)

18. **00827410** — AvObjectState::copy_to (canon NiAVObject
    FUN_00a5ac90). Base CopyMemberData first (port copy_member_data_to:
    name, name handle, extra data); dest flags = source flags |
    0x80000 (canon: *(dest+0x30) = *(this+0x30) | 0x80000); dest local
    transform = source transform (+0x34 block); iff the property list
    is non-empty (canon: *(this+0x2c) != 0) copy the property list;
    iff a collision object exists, dest gets its clone via the cloning
    process (canon Clone(process), which consults the clone map — port
    clone_collision_object does the same map-first clone; the
    AssignCollisionObject store is the port assignment). Order and
    gates match the decomp body verbatim.
19. **0084b080** — NiGeometry::new (canon FUN_00a804e0 ctor). Store
    the model-data pointer; iff non-null increment its refcount
    (canon InterlockedIncrement on m_uiRefCount — port ref_count += 1);
    skin instance = None, shader = None. All of this row's elements
    present (base-class construction is the base row's scope).
20. **0084b1b0** — on_pre_display (canon FUN_00a80610). Renderer
    receives a pointer to this+0x9c (the property state) — port stores
    the property state's address as the renderer token; iff a head
    controller exists, OnPreDisplayIterate walks the chain at +0x30
    calling vtable+0xa8 on each — port iterates its controller list
    calling each controller's on_pre_display callback in order. Same
    observable call sequence.
21. **0084b1f0** — on_pre_display_walk (canon FUN_00a80650). Same
    renderer token store; then a direct while-walk of the +0x0C chain
    calling vtable+0xa8 per node, advancing via +0x30 — port's indexed
    while loop over the controller list is the same walk.
22. **0084b220** — ReplaceModelData: PASS per the seam judgement
    above (decomp body read verbatim; gate, call order, zeroed
    9-byte state argument and swap all element-identical).
23. **0084b3c0** — update_properties_downward_pass. Base call first;
    this property state := *state (canon copies into +0x9c under the
    spinlock — the lock/unlock pair is synchronization only, elided);
    walk the property list (canon NiPropertyNode::GetNext advances
    the node cursor), each property with GetType() <= 7 is stored
    into slot [type] of the copied state; FinalUpdate(true) last
    (port records it in final_update_calls). Port order matches the
    decomp body (state copy BEFORE the walk, slots written into the
    copy). (The base NiAVObject downward pass is the base class's own
    row; the port's base stub is that row's scope, not this one's.)
24. **0084b4a0** — update_selective_update_flags. Base call; iff skin
    instance present (canon: *(this+0xbc) != 0): flags |= 4,
    *selectiveUpdate = true, flags |= 2, *rigid = false — in that
    exact order. Port matches verbatim (decomp FUN_00a808f0 body).
25. **0084b970** — SaveBinary: PASS per the seam judgement above
    (base record, two link IDs in data→skin order, then u32/u32/u8
    writes = material count / active material / data-dirty).

## (b) MISMATCH — 10 rows, differing elements named (stay pending; fix-lane material)

1. **0084d5c0** — SkinPartitionSet::equals / partition_equals (canon
   FUN_00a81ff0_cls::Equals + FUN_00a81c90). The field-by-field
   comparison itself matches canon exactly (IsSameAs gate → kind_id;
   item count; per-element FUN_00a81c90 field order: vertices,
   triangles, bones, strips, weights-per-vertex, palette, source
   indices, weights, strips branch, bone-index presence + bytes).
   DIFFERING ELEMENT: the port's buffers_equal_* helpers treat a
   missing buffer as comparable — (None, None) returns true and
   (None, Some) returns false — where canon's EqualBuffers
   dereferences both raw pointers unconditionally for
   palette/source-indices/weights (only the bone-index buffer has a
   canon presence check). Identical when both buffers are present.
2. **0084dd20** — SortedIndexList::set_size (canon FUN_00a82710).
   Canon: iff n != capacity, allocate n, copy m_uiItemCount (the
   COUNT) u16 elements unconditionally, free old, capacity = n; the
   count field is NOT adjusted. Port: copies min(count, new) and,
   when shrinking below the count, TRUNCATES count to the new
   capacity — canon leaves the count field unchanged (its buffer
   state past n is a heap overflow, but the count value itself is
   well-defined and observable). Growth-path behaviour (the
   AppendMatchingIndices / LOD-set uses) is identical.
3. **0084f9e0** — build_triangle_set_mapping (canon
   SkinBuilder::BuildTriangleSetMapping). The main computation
   matches the decomp body (FUN_00a84310) element for element in both
   branches (LOD-set build, FUN_00a839d0 finalize via callback seam,
   group-ID map with the all-equal get_at path, the low/high
   selection with `high > 100 → low = high`, the all-distinct →
   return false test, the degenerate → −1 path, FindMatchingItem
   key 1 then key 0, and the unused-set compaction sweep with
   mapping renumbering). DIFFERING ELEMENTS: (i) on the all-distinct
   early `return false`, canon assigns NOTHING further (its count
   member keeps its prior value and pUsedFlags is leaked), while the
   port returns sets.count() as the third tuple element; (ii) in
   group-ID mode, triangles whose lookup fails keep canon's
   NiMalloc-UNINITIALIZED mapping entries, while the port
   pre-initializes the whole mapping to −1 (the port comment itself
   discloses this).
4. **0084ab00** — NiGeometry::calculate_normals (canon FUN_00a7ff60).
   Canon dereferences the geometry-data pointer at +0xb8
   UNCONDITIONALLY and calls its vtable slot 0xa0 CalculateNormals.
   Port guards with `if let Some(data)`. Identical when data is
   present; differs on the null path (canon dereferences null).
5. **0084ab10** — NiGeometry::apply_transform (canon FUN_00a7ff70).
   DIFFERING ELEMENTS: (i) the on-left composed rotation — canon
   kRot = LocalOrientation.FUN_00a588a0(kMat.FUN_0043f8d0(
   LocalOrientation)), and FUN_00a588a0 (nimatrix3.cpp body, read
   verbatim) is the TRANSPOSED-first-operand product
   result[i][j] = Σ_k this[k][i]·arg[k][j] (i.e. local^T · (kMat ·
   local)); the port's multiply_compose is explicitly "the standard
   matrix product" (local · (kMat · local)) — different matrix for
   any non-symmetric local rotation, and it feeds both the vertex
   transform and the normal inverse; (ii) the port returns early
   when geometry_data is None, where canon dereferences
   m_spGeometryData on its first line. All other elements match
   (kTrans = ((kTrn + kMat·localTrans − localTrans) ·
   localOrientation) / scale via transform_point_from_left +
   point_divide's reciprocal multiply; TransformLeftVertex including
   its WideProduct double-precision placement — port reproduces the
   wide products in rows 1 and 2 exactly; right-branch vertex/normal
   transforms; inverse via FUN_00475380-equivalent adjugate; final
   ComputeBoundingSphere(activeVertexQuantity) call).
6. **0084afd0** — register_streamables: geometry-data presence guard
   vs canon's unconditional dereference (see seam judgements).
   Identical when data is present.
7. **0084b010** — is_equal_to (canon FUN_00a80470). The skin-instance
   part matches the decomp body exactly (base gate, presence-mismatch
   → false, skin IsEqualTo when both present). DIFFERING ELEMENT:
   the final geometry-data comparison — canon calls
   pThisB8->FUN_00a805c0(other) UNCONDITIONALLY on both objects'
   +0xb8 pointers; the port returns true for (None, None) and false
   for mixed presence. Identical when both data pointers are present.
8. **0084b2b0** — update_world_bound. The flag19/flag13 early-out
   shape, the allocate-and-zero branch, the skin vs data branch
   structure and the flag-22 set/clear block all match the decomp
   body, but THREE elements differ: (i) PREVIOUS BOUND — canon copies
   the CURRENT world bound at entry (PreviousBound(world) =
   world ? *world : DAT_011f4288, nigeometry_decls.h inline, read
   verbatim) and uses that copy for both the radius early-out test
   and the flag-22 comparison; the port reads a previous_world_bound
   FIELD that nothing in the audited file ever assigns after
   construction (grep: only the declaration, the Default init and
   this read) — so the port's early-out never fires on a bound that
   was updated in place, and its flag-22 test compares against the
   construction-time bound; (ii) SKIN-BRANCH RADIUS — canon
   bound.TransformPoint(worldTransform) multiplies the radius by the
   transform scale (binary-proven at 0x84aa40, above); the port
   computes the center as rotation*(center*scale)+translation but
   leaves the radius UNCHANGED; (iii) the flag-22 bound-changed test
   (canon FUN_00a92660) is modelled as full NiBound equality — that
   callee's body is not in the decomp, so this sub-element is
   unproven in addition.
9. **0084b4e0** — update_data_consistency (canon FUN_00a80930). All
   value elements match the decomp body (0x4000 default; target-
   controller scan with break; skin/tool/renderer-flag branches —
   port's renderer_flags Option models the ms_pRenderer global,
   None ≡ no renderer). DIFFERING ELEMENT: the final
   SetDataConsistency call — canon dereferences the geometry-data
   pointer at +0xb8 UNCONDITIONALLY; the port calls it only
   `if let Some(data)`. Identical when data is present.
10. **0084b710** — link_object: unconditional-assignment vs
    Some+variant-gated assignment (see seam judgements).

## (c) UNPROVEN — 8 rows, missing evidence named (stay pending)

1. **00840280** — skin_partition_shared_data. Binary settles the
   mechanism (0x840280: `mov eax, 0x0108f468; ret`) but not the
   contents: the global at 0x0108f468 lies in .data's
   zero-initialized tail (no bytes in the file image) and no static
   initializer writing it was located, so its runtime size/contents
   cannot be verified. The port's zero-sized static matches only the
   stable-address aspect. Missing evidence: the global's runtime
   contents/initializer (needs a runtime dump or an initializer xref
   analysis beyond this lane's read-only scope).
2. **00851500** — TransformHolderObject::init_from_data (canon
   MyCls::InitFromData). The body's own stores match exactly and in
   order (cleared field _08 = 0, 13-word payload copy, _40 = second
   arg, _44 = first arg, post-init call with the 4th arg recorded).
   UNPROVEN element: the FIRST call, _Call_a5d3a0() (base
   construction), whose effect on the +4 word (the one field
   InitFromData itself never writes) has no counterpart in the port
   struct — TransformHolderObject has no +4 field at all. The callee
   body is not in this TU.
3. **0084dcb0** — WeightedPairArray::set_size (canon FUN_00a826b0).
   Canon's shell has TWO size fields: it early-outs/assigns on
   m_uiItemCount but copies m_uiBufferCapacity entry-pairs. No other
   body in the TU establishes how m_uiBufferCapacity relates to
   m_uiItemCount, and the port has a single buffer length serving
   both roles (early-out on item_count ✓, copy count =
   min(old buffer length, new)). Whether the fields coincide in all
   reachable states — the fact that would settle the copy count — is
   not proven by canon evidence in the TU.
4. **0084f370** — SkinPartitionSet::save_binary (canon
   SaverA83C::FUN_00a83ce0). Canon's first element is the base-class
   call FUN_00a89af0(kStream), then the count write, then per-element
   WriteToStream. The port performs the count write and the
   per-element writes (via SkinPartitionData::write_to_stream, itself
   already certified) but has NO base-call element at all — not even
   a recording (contrast geometry's SaveStreamState.base_save_count).
   FUN_00a89af0's body is not in this TU (the same-named body in
   niobjectnet.cpp is a different overload), so whether the base call
   writes anything cannot be proven from canon evidence available
   here.
5. **006ce510** — ObjectNetState::forward_name_handle (canon
   NiObjectNET_stub::FUN_00a7fdc0). Canon's whole body is the forward
   `FUN_00a5c6a0(a1)`; that callee's body is NOT present in f3_decomp
   for the int-taking overload (the FUN_00a5c6a0 defined in
   niobjectnet.cpp takes NiStream& and is a different function — an
   FNV-name collision). The port models the forward as storing the
   int into name_handle; what the canon callee does with the int is
   unproven.
6. **0083a420** — NiGeometry::rtti_name (canon FUN_00a80530). Binary:
   `mov eax, 0x0108f40c; ret` — canon returns the ADDRESS of a
   runtime-initialized object (the RTTI record, in BSS; its contents,
   including the name field, are not in the file image). The port
   returns the bare string "NiGeometry". Two gaps: the returned
   value's KIND differs (pointer to an RTTI record vs the name
   string itself), and the record's name field cannot be read from
   the image to confirm it is "NiGeometry".
7. **0084b5c0** — process_clone. The base call, the clone-map GetAt
   for this, and the skin-instance branch (map hit → assign; miss →
   Clone(process) + ProcessClone on the original, in canon's order)
   all match the decomp body, as does the non-exact shader branch
   (share shader, Attach(geometryClone), ApplyPropertyState with
   this object's property state). UNPROVEN element: the exact-type
   shader branch's fresh object — canon creates a new
   NiD3DShaderInterface and makes exactly two setter calls
   (SetName(GetFilename()), SetSelectedMagicItem(GetName())); the
   port's fresh ShaderState additionally carries over the original's
   file_name and object_id (and sets name := file_name ✓,
   selected_magic_item := name ✓). The setter bodies and the fresh
   object's constructor defaults are outside this TU, so whether the
   port's extra carried fields match canon's fresh-object state is
   unproven.
8. **0084ba30** — get_viewer_strings (canon ViewerGeometry
   FUN_00a80e70). The call STRUCTURE matches (base strings, then the
   DAT_011f4acc string, then the "GeomData" entry, then shader and
   skin-partition entries under the same presence gates — skin gate
   includes partition presence ✓). UNPROVEN: every concrete string —
   all four entries are produced by formatting callees
   (FUN_00a7d330 / FUN_00a7d5a0 / FUN_00a7d5e0 / FUN_00a7d510) whose
   bodies are outside this TU, and the port's renderings
   ("NiGeometry", format!("GeomData: {:?}", id), "shader: {rtti}",
   "skin partitions: {count}", plus a base that appends the object
   NAME where canon's base is NiAVObject::GetViewerStrings) are not
   canon-proven. (Contrast 0084fdb0, which PASSES because its format
   string is verbatim in the ledger trace.)

## Exact PASS list (flip-eligible on the standing S2-BATCH-3 build/test PASS at w29 @ 7d2e099)

niskinpartition.cpp (17 rows incl. the divergent 0084b7b0, which is
filed under nigeometry.cpp in the ledger but listed here per the
RR scope grouping — see note):
0084b7b0, 0084d630, 0084d7f0, 0084d8e0, 0084da00, 0084dad0, 0084db30,
0084dc20, 0084dd80, 0084de00, 0084dea0, 0084dee0, 0084e350, 0084e9e0,
0084e9f0, 0084f3e0, 0084fdb0

nigeometry.cpp (8 rows):
00827410, 0084b080, 0084b1b0, 0084b1f0, 0084b220, 0084b3c0, 0084b4a0,
0084b970

Total: **25 rows**.

Note on grouping: 0084b7b0 is the nigeometry.cpp divergent row
(ledger G067); the remaining 24 are missing rows (16 niskinpartition
G069 + 8 nigeometry G067). The 43-row scope reconciles:
25 PASS + 10 MISMATCH (0084d5c0, 0084dd20, 0084f9e0, 0084ab00,
0084ab10, 0084afd0, 0084b010, 0084b2b0, 0084b4e0, 0084b710) +
8 UNPROVEN (00840280, 00851500, 0084dcb0, 0084f370, 006ce510,
0083a420, 0084b5c0, 0084ba30) = 43.

No totals in STEP2-STATUS.md were changed by this lane; only the
one-line summary entry was appended at the top of Per-file state.
