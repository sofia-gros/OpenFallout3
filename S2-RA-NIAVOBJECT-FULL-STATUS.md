# S2-RA-NIAVOBJECT-FULL status — full per-item re-audit of the remaining NIAVOBJECT rows

- Lane: S2-RA-NIAVOBJECT-FULL (VM re-audit only, NO builds/tests, no PC builds).
- Target: A:\Project\openfo3-s2-w16 @ **f6a33150653800a25f900bc6b466ae401fbf7e0e**
  (HEAD + clean tree re-verified read-only via PC git). Port files obtained by
  PC `git archive` of that exact HEAD (tar SHA-256
  cc6d8d6e1d33fe38af6f6847e3f4013a5354503848303e82c57c07804c8e14a2, verified
  both sides): crates/fo3_gamebryo_core/src/scene_graph.rs, .../lib.rs,
  crates/fo3_nif/src/blocks/node.rs.
- Scope (per S2-BATCH-5-STATUS.md): the **55 remaining implemented missing
  rows** of niavobject.cpp (ledger-G067, 31 rows) + ninode.cpp (ledger-G068,
  24 rows). The 15 already-flipped rows and the 3 modernization rows
  (00827200, 0082eae0, 00854c00) are OUT of scope.
- Method: every row traced element-by-element against (a) its ledger canon
  trace (audit/chunks/ledger-G067.tsv / ledger-G068.tsv) and (b) the
  f3_decomp C++ body at its FNV twin address in
  src/gamebryo2.2/corelibs/nimain/niavobject.cpp / ninode.cpp (read-only
  text). No row was rubber-stamped: rows whose port form substitutes an
  unverified mechanism are MODELLED-UNPROVEN, rows with a named differing
  element are MISMATCH.
- **Totals: PASS 41 / MISMATCH 2 / MODELLED-UNPROVEN 12 (of 55).**
  Flip rests on the PASS rows below + the on-record S2-BATCH-5 build/test
  PASS for this exact HEAD (fo3_gamebryo_core 20 passed, fo3_nif 7 passed).

## niavobject.cpp (G067) — 31 rows

| VA | Port counterpart | Verdict | Evidence (canon element → port element) |
|---|---|---|---|
| 006e4040 | `visual_object_class_name()` | MODELLED-UNPROVEN | Canon returns &g_011f4428_arg1, a runtime-initialized class-name global (zero in the file image). Port returns the descriptive literal "NiAVObject"; the literal content is not one of the two confirmed literals ("NiNode", "m_bVisual") in S2-W2-NIAVOBJECT-STATUS.md modelled item 1. |
| 00826520 | `update_with_parent` | PASS | Decomp fnv_00a59cc0: m_parent (eventual-parent field +0x14) = arg; Target(data, false); field = 0. Port: eventual_parent = arg; update_downward_pass(object, data, 0); eventual_parent = None — same order/values. |
| 00826550 | `update_held_scene_object` | MISMATCH | Canon fnv_00a59cf0 dereferences m_pkNode unconditionally (`m_pkNode->UpdateSceneObject()`). Port adds a None guard (`if let Some(object)`) — a branch condition canon does not have (null holder crashes in canon, is skipped in the port). |
| 00826560 | `set_parent` | PASS | Decomp fnv_00a59d00: old parent at +0x18 → old parent's detach entry (vtable +0xe8) called with this; parent field then assigned in both arms. Port: old parent → detach_child(old, object); parent = new — same sequence and final value. |
| 00826590 | `get_property` | PASS | Decomp fnv_00a59d30: `if (iType >= 7) return 0`; list walk in order, first pkItem with GetType() == iType, else 0. Port: `property_type >= 7 → None`; first property with matching property_type, else None. |
| 008265e0 | `dispatch_when_selective` | PASS | Decomp fnv_00a59d80: `(unsigned char)(m_flags >> 2) & 1` gate → v46(pArg) then v47(). Port: `((flags >> 2) as u8) & 1` gate → update_downward_pass(object, data, 0) then update_world_bound(object) (slot 46/47 modelled as in the flipped 008267f0 family). |
| 00826610 | `clear_parent_field` | PASS | Decomp fnv_00a59db0: `_field_0x18 = 0`, argument ignored. Port: parent = None, `_ignored` unused. |
| 00826620 | `set_bound_object` | PASS | Decomp fnv_00a59dc0: deallocate old bound at +0x20 (ownership mechanics), store new, `flags |= 0x80000` if non-null else `flags &= 0xfff7ffff`. Port: world_bound replaced (drop = the deallocation), flags |= 0x0008_0000 / &= !0x80000. |
| 00826660 | `cull` | PASS | Decomp fnv_00a59e00: `if (!(flags & 1)) a->FUN_44(this)`. Port: bit-0 (FLAG_APP_CULLED) set → return; clear → culling callback (nodes dispatch to on_visible, the node override). Gate element exact. |
| 00826680 | `name_handle_matches` | PASS | Decomp fnv_00a59e20: handle == EmptyFS → 0; else this iff the name handle at +8 equals the handle. Port: EMPTY_NAME_HANDLE → false; else name_handle == handle. |
| 008266b0 | `push_property_to_renderer` | PASS | Decomp fnv_00a59e50: pkProperty = GetProperty(2); if present, renderer->v61(pkProperty). Port: get_property(object, 2) → renderer.apply_property. |
| 008266d0 | `process_property_list_clone` | MODELLED-UNPROVEN | Canon fnv_00a59e70: per list item, `if (holder->m_04->FUN_00b63170(item, owner) == false) item->v26(holder)`. The filter body FUN_00b63170 is not in the assigned canon files; the port models it as clone-map absence (property_needs_clone = no clone registered), but canon's CloningProcess carries a separate process map (m_pProcessMap) beside the clone map, so the predicate's identity is unproven. |
| 00826760 | `register_streamables` (AV part) | MODELLED-UNPROVEN | Canon fnv_00a59f00: gate FUN_00a5c180(arg) else false; v21(arg) on every object of the m_24 list; finally v21(arg) on the object at +0x1c; return true. Port registers extra-data tokens, then a `streamed_controller` token as the final target — the identity of canon's +0x1c target is not established in the assigned canon files, so the final element is modelled, not proven. (Gate-failure → false and list order do match.) |
| 008267b0 | `PropertyState::set_slot` | PASS | Decomp fnv_00a59f50 (Owner::SetSlot): `if (pParam && pParam->Get() <= 7) arr[pParam->Get()] = pParam`. Port: None → unchanged; index = property.state_index; `index <= 7` → slots[index] = property. |
| 008267f0 | `update_downward_pass` (leaf branch) | PASS | Ledger + fnv_00a59f90: if updateEnabled → UpdateTimeControllers(data, true); slot 46; slot 47. Port leaf branch: update_enabled → update_time_controllers(object, data, true); update_world_data; update_world_bound — same order (slot modelling as in flipped 008264f0/0082db90). Node dispatch goes to the separately flipped node pass. |
| 00826890 | `update_controllers_only` | PASS | Decomp fnv_00a5a030: unconditional `NiAVObject::UpdateTimeControllers(data, true)`. Port: update_time_controllers(object, data, true). |
| 008268a0 | `attach_property_state` | PASS | Decomp fnv_00a5a040: lock acquire (FUN_0040fbf0 on the global lock); parent present → parent->FUN_00a5e3a0(ps), else allocate 28 bytes + default-construct (FUN_00a89ab0, the defaults-capturing ctor); v44(ps); release the temporary state; hold count--; at zero the lock owner is cleared. Port: lock.acquire(); state = build_property_state_entry (parent recursion / defaults capture); update_properties_downward_pass (the v44 entry); drop(state); lock.release() clearing held at count 0. |
| 00826940 | `any_controller_passes_chain_test` | PASS | Decomp fnv_00a5a0e0: walk the chain from the head; first node whose v39() is true → true; end → false. Port walks controller_chain in order over the modelled chain-test result with the same first-true semantics (vtable-predicate modelling of the same class as the flipped 008264f0 slot modelling). |
| 00826970 | `has_property_with_nonzero_value` | PASS | Decomp fnv_00a5a110: walk list, advance next before reading, data pointer at node+8, `if (d && d->v) return true`, else false. Port iterates the property list in order, first property with data_value != 0 → true, else false. |
| 008269a0 | `recompute_property_controller_flag` | PASS | Decomp fnv_00a5a140: any node data v != 0 → `m_flags |= 0x40000`, return; full walk with none → `m_flags &= 0xfffbffff`. Port: has_property_with_nonzero_value → flags |= 0x0004_0000 else flags &= !0x0004_0000. |
| 00826ad0 | `is_equal` (AV part) | MODELLED-UNPROVEN | Canon fnv_00a5a260: base FUN_00a5c820 gate; `(other->unk30 ^ unk30) & 1` → false; transform compare FUN_00a86c30 negated; property count equality; per-property RECURSIVE FUN_00a5a260; collision FUN_00a5a260 / nullness. Port matches the flag-bit-0 XOR, the component-wise transform inequality and the collision recursion, but models the base as name + name_handle + extra_data token-list equality and the per-property recursion as (property_type, equality_value) payload equality — neither substitution is proven from the assigned canon files. |
| 00826c20 | `set_eventual_parent` | PASS | Decomp fnv_00a5a430: m_pEventualParent = arg; UpdateSceneObject(); m_pEventualParent = 0. Port identical, and update_scene_object resolves eventual_parent.or(parent) as canon does. |
| 00826fe0 | `save_binary` (AV part) | MODELLED-UNPROVEN | Canon fnv_00a5a900 elements after the base links — flags (unk30), translation (unk58), rotation matrix (unk34), scale (unk64), property count, property SaveLinkIDs in REVERSE order, collision SaveLinkID — all match the port's write order and values. Unproven element: SaveNiObjectLinks itself, modelled by the port as save_link_id(self) + extra-data count/token writes + controller token (u32::MAX when absent); that base-links function's body is not in the assigned canon files. |
| 00827190 | `SceneObject::new` | PASS | Decomp fnv_00a5aa20: collision/parent/count fields zeroed, local (m_34) and world (m_68) transforms Reset to identity, flags = (flags & 0xffffffef) \| 0x8000e with the word pre-zeroed → 0x8000e. Port: parent/collision/controllers cleared, local = world = NiTransform::default() (identity rotation, scale 1.0 — lib.rs Default impl), flags = DEFAULT_OBJECT_FLAGS 0x0008_000e. (The trailing m_1c check is dead in canon: the field was just zeroed.) |
| 00827590 | `viewer_strings` (AV part) | MODELLED-UNPROVEN | Canon fnv_00a5ad00 entry order/conditions were compared (name entry, class entry, bit-0 entry, conditional bit-11, local/world transform entries, collision text-source entry, bit 1/2/4/3 entries, per-element entries keyed by *element->GetValue(), single property-object entry, conditional bit-10/bit-13). Two blockers: (1) the entry NAMES are runtime-initialized string globals (DAT_0109bXXX), unproven per S2-W2 modelled item 1 — the port's names are descriptive; (2) the port's per-property loop substitutes canon's extra-data element entries + single property-object entry. Node-specific tail is row 0082ee90. |
| 0083bf50 | `set_state_byte` | MODELLED-UNPROVEN | Canon fnv_00a71b70: byte store at +0x18, return this. Shell-attributed row (S2-W2 modelled item 4): in the other assigned shells +0x18 is the parent POINTER field, so the byte field's identity as a distinct state byte is not proven; the port models it as a separate `state_byte` field with the same store-and-return-self operation. |
| 00854cd0 | `PropertyState::capture_defaults` | PASS | Decomp fnv_00a89960: assign the six globals in the order alpha, culling, material, shading, stencil, depth. Port capture_defaults calls set_slot in exactly that order over DefaultPropertySet (smart-pointer assignment = ownership mechanics). |
| 00864b50 | `shared_scene_global` | MODELLED-UNPROVEN | Canon fnv_00b4e1d0 returns &DAT_011f9140. The port returns a reference to a local placeholder static (value 0); the canon global's identity/content is not established by any assigned record, so equivalence of the returned object is unproven. |
| 008dae70 | `empty_three_argument_hook` | PASS | Canon fnv_00c6c760: empty body, stdcall 3 int args (ret 0xc). Port: empty body, three i32 parameters. |
| 00a72c10 | `empty_three_argument_hook_twin` | PASS | Canon @f3twin of 008dae70: empty body, same signature. Port twin function identical. |
| 00ad2a40 | `SortAdjustNode::new` | PASS | Decomp fnv_00b4e150: base ctor(0); m_fNearPlane = m_fFarPlane = 3.402823466e+38f (= f32::MAX); m_uiValue1 &= ~0x2c000; m_iG = 0; coefficients A/B/C/D = 0.0f; m_iE = m_iF = 0. Port: base flags &= !0x0002_c000; near_plane = far_plane = f32::MAX; all coefficients and value_e/value_f/value_g = 0. |

## ninode.cpp (G068) — 24 rows

| VA | Port counterpart | Verdict | Evidence (canon element → port element) |
|---|---|---|---|
| 0082d700 | `insert_child` | MODELLED-UNPROVEN | Canon fnv_00a5d8f0: spRetained = 0; node->InsertChild(pkChild, spRetained); if retained, DecRefCount. The InsertChild member body (insertion position, displacement) is not in the assigned canon files; the port appends via attach_child and always returns None displaced — S2-W2 modelled item 4 (shell-attributed, implemented from the ledger trace's observable operations only). |
| 0082d940 | `update_world_bound_and_notify_parent` + `on_child_bound_changed` | MODELLED-UNPROVEN | Canon fnv_00a5db30: own vtable slot at +0xbc called; if parent at +0x18, parent's vtable slot at +0xfc called. Neither slot target is identified in the assigned canon files; the port substitutes update_world_bound for the own slot and a notification counter + recompute-from-children for the parent slot — substitution unproven. |
| 0082d970 | `update_properties_downward_pass` (node branch) | MODELLED-UNPROVEN | Canon fnv_00a5db60: base AV pass; pLocalState = 0; BuildPropertyState(state, true, pLocalState); every child receives pLocalState; `if (state != pLocalState) DestroyPropertyState(pLocalState)`. Port matches the child propagation and the empty-properties → incoming-state flow-through, but: (1) the allocate=true initial contents go through canon FUN_00a89810(apSource) (fnv_00a5a170), whose body is in another canon file — the port substitutes fresh-defaults capture; (2) the base AV UpdatePropertiesDownwardPass body is not in the assigned files — the port models it as build + store active_property_state. |
| 0082d9f0 | `on_visible` | PASS | Decomp fnv_00a5dbe0: bound at +0x20 exists && its radius (+0xc) != 0.0f → for each child slot, non-null child → child->Cull. Port: world_bound Some && radius != 0.0 → cull each non-null child in order. |
| 0082da50 | `purge_renderer_data` | PASS | Decomp fnv_00a5dc30: node->FUN_00a59e50(renderer) first (row 008266b0, PASS above), then each non-null child's PurgeRendererData. Port node branch: push_property_to_renderer, then recurse into every child; leaf branch purges own data. |
| 0082db00 | `process_clone` (node branch) | PASS | Decomp fnv_00a5dce0: NiAVObject::ProcessClone; clone-map GetAt(this) lookup; each non-null child → ProcessClone. Port: base registration/property/collision clone processing (row 00826720 family), own-clone lookup (result unused, as in canon), then process_clone on every child. |
| 0082e030 | `update_rigid_downward_pass` | PASS | Decomp fnv_00a5e1f0, element-for-element: save updateControllers; replace with (nodeFlags >> 3) & 1; UpdateTimeControllers(data, true); restore; world data iff (flags >> 2) & 1; uFlags |= 1 iff flags & 1; loop children, recurse UpdateRigidDownwardPass only into children with (childFlags >> 1) & 1. Port reproduces every element in order (recursion gated on is_node, the free function's target class). |
| 0082e0c0 | `update_child_controllers` + `update_controllers` | PASS | Decomp fnv_00a5e280: node->UpdateTimeControllers(data, true); each non-null child → UpdateControllers(data). Port identical, with the virtual UpdateControllers entry modelled as node → child-controllers / leaf → time-controllers dispatch. |
| 0082e1f0 | `build_property_state_entry` | PASS | Decomp fnv_00a5e3a0: recompute flag 0x40000 via HasNodeWithNonZeroValue (row 00826970, PASS); parent at +0x18 → recurse, else allocate 0x1c + default-construct (defaults capture, row 00854cd0); BuildPropertyState(parentState, false, out) — the fnv_00a5a170 body confirms allocate=false → result starts as the source, overlaying own properties with GetIndex() <= 7 under the global lock, and empty property list → result = source; release parent state iff it differs from the result. Port build_property_state_entry + build_property_state(allocate=false) reproduce all of these (release = ownership). |
| 0082e290 | `node_set_selective_update_flags` | PASS | Decomp fnv_00a5e440, element-for-element: transform controllers = FUN_00a5a0e0() (row 00826940); if transforms input false → transforms = that \|\| override bit 7; selective = transforms; rigid = true; per child (slot order, nulls skipped) SetSelectiveUpdateFlags(childSelective=false, transforms, childRigid=true) aggregating selective |= childSelective, rigid &= childRigid; property controllers = HasNodeWithNonZeroValue(); selective forced if property controllers \|\| unk0C (controller-chain presence, as in flipped 00826c40); setters write masks 2 / 4 / 8 / 0x10; rigid output forced false AFTER the setter when transform controllers exist. Port reproduces every element, including capturing rigid_value for the 0x10 write before the final force-false. |
| 0082e410 | `register_streamables` (node branch) | PASS | Decomp fnv_00a5e5b0: if base FUN_00a59f00 fails → false; each non-null child → RegisterStreamables (results ignored); return true. Port node branch: base registration first with false propagating, then register_streamables on every child, return true. (The base body's own final-target modelling is row 00826760.) |
| 0082e460 | `is_equal` (node part) | MODELLED-UNPROVEN | Canon fnv_00a5e600: base FUN_00a5a260 gate; child counts (m_usArraySize, slot counts) equal; per-index nullness match; per-child recursive IsEqual. The port's node elements match exactly (children.len() slot counts, nullness, recursion), but the row inherits the AV base modelling of row 00826ad0 (base compare + property recursion modelled), so the row as a whole is not element-proven. |
| 0082e590 | `get_child` | PASS | Canon fnv_00a5e690: index < effective size (slot count at +0xa6, the same field the sibling traces use as the child-loop count) → out = children[index]; else out = null (the inc/dec choreography and the FUN_00869260 slot write are NiPointer mechanics per the ledger's own note). Port: children.get(index) flattened — Some(child) in range, None for empty slot or out of range. |
| 0082e680 | `remove_child` | PASS | Decomp fnv_00a5e780: scan slots in order; first child == pkChild → clear its parent field, remove the slot (FUN_00869260), removed child returned via the out pointer, return; not found → out = 0. Port: position by identity, set_parent_node_field(child, None), Vec::remove(index), returns Some(child); absent → None. |
| 0082e820 | `save_binary` (node part) | PASS | Decomp fnv_00a5e880: base FUN_00a5a900; write m_usSize (child slot count); SaveLinkID per child in order; write terminating u32 zero. Port node branch: write_u32(children.len()), save_link_id per slot in order (None → 0), write_u32(0). (The base part's modelling is row 00826fe0.) |
| 0082e8d0 | `child_array_add_first_available` | PASS | Decomp fnv_00a5eb20: null element → -1; scan slots below the effective size for the first null → store, return its index; else append at the effective size (grow-by mechanics), return that index. Port: None → u32::MAX; first None slot reused with its index returned; else push and return the old length. |
| 0082e990 | `child_array_insert_at` | MISMATCH | Canon fnv_00a5ebe0: null → ~0; entries shifted up from uiIndex; SetAtGrow(uiIndex, element) — for uiIndex beyond the current size the array GROWS to uiIndex+1, leaving null gap slots. Port clamps the index with `index.min(array.len())` and appends instead, so an out-of-range insert lands at a different position with a different array length. (In-range insert, shift order, return value and the null rejection all match.) |
| 0082eb10 | `attach_child` | PASS | Decomp fnv_00a5ed10: if pkChild → IncRef (ownership); pkChild->SetParent(this) (the full SetParent of row 00826560); firstAvailable → FUN_00a5eb20 (row 0082e8d0) else Add (append); DecRef. Port: Some child → set_parent(child, Some(node)); first_available → child_array_add_first_available, else push. |
| 0082ebc0 | `attach_child_at` | PASS | Decomp fnv_00a5edc0: if child → SetParent(this) (the direct parent-field setter at this array level); array insert FUN_00a5ebe0 at the given position (inc/dec pairs are NiPointer mechanics per the ledger). Port: set_parent_node_field(child, Some(node)) then child_array_insert_at. (The shared insert helper's out-of-range clamp is recorded under its own row 0082e990.) |
| 0082ec30 | `set_child_at` | PASS | Decomp fnv_00a5ee30: grow path (size <= i): new child's SetParentNode(this), SetAtGrow(i), out-param cleared to 0. Replace path: displaced child's parent field cleared, new child's SetParentNode(this), SetAt(i), displaced returned through the out parameter. Port set_child_at reproduces both paths (grow fills with None up to the index and returns None displaced; replace clears/sets the parent fields directly and returns the displaced child). Refcount choreography is NiPointer mechanics. |
| 0082eda0 | `make_clone` (node) | PASS | Decomp fnv_00a5efa0: allocate a new NiNode; CopyMemberData(clone, cloning); return it. Port make_clone: fresh object with is_node preserved, registered in the arena, copy_member_data for nodes (row 0082daa0 family, flipped), returns the new id. |
| 0082ee90 | `viewer_strings` (node tail) | PASS | Decomp fnv_00a5ea70: base FUN_00a5ad00 strings; Add(class-name global DAT_011f4428 — the confirmed "NiNode" literal per S2-W2); bVisual = (world bound exists && radius != 0.0f) ? 1 : 0; Add("m_bVisual", bVisual) — "m_bVisual" is the second confirmed literal. Port node branch appends node_class_name() then `m_bVisual = {world_bound.is_some() && radius != 0.0}` in that order. (The base part's modelling is row 00827590.) |
| 00853490 | `remove_child_at_releasing` | PASS | Decomp fnv_00a5d8a0 (ReleaseChildRef): retained = 0; node->RemoveChildAt(uiIndex, retained); if retained, DecRefCount (release = ownership). Port: remove_child_at (slot removed, removed child's parent field cleared) with the removed value dropped. |
| 008535f0 | `set_child_at_releasing` | PASS | Decomp fnv_00a93ea0 (SetChildAt): retained = 0; node->SetAt(uiIndex, pkChild, retained) (row 0082ec30); if retained, DecRefCount. Port: set_child_at with the displaced value dropped. |

## Naming

- Clean: grep for FUN_ / DAT_ / Cls_ / param_ / unk_ / GlobalObject over
  all three port files at f6a3315 (scene_graph.rs, lib.rs, node.rs) =
  0 matches.

## Summary for the coordinator

- **41 PASS rows** are flip-ready on this record + the on-record
  S2-BATCH-5 build/test PASS at f6a3315: niavobject 00826520, 00826560,
  00826590, 008265e0, 00826610, 00826620, 00826660, 00826680, 008266b0,
  008267b0, 008267f0, 00826890, 008268a0, 00826940, 00826970, 008269a0,
  00826c20, 00827190, 00854cd0, 008dae70, 00a72c10, 00ad2a40; ninode
  0082d9f0, 0082da50, 0082db00, 0082e030, 0082e0c0, 0082e1f0, 0082e290,
  0082e410, 0082e590, 0082e680, 0082e820, 0082e8d0, 0082eb10, 0082ebc0,
  0082ec30, 0082eda0, 0082ee90, 00853490, 008535f0.
- **2 MISMATCH rows** stay pending a fix lane: 00826550 (port-only None
  guard vs canon's unconditional dereference), 0082e990 (port clamps an
  out-of-range insert index; canon SetAtGrow grows the array with null
  gaps).
- **12 MODELLED-UNPROVEN rows** stay pending with the unproven element
  named in each row above: 006e4040, 008266d0, 00826760, 00826ad0,
  00826fe0, 00827590, 0083bf50, 00864b50, 0082d700, 0082d940, 0082d970,
  0082e460.
- No builds/tests were run in this lane; no code was changed, committed
  or pushed. No project output was flagged.

S2-RA-NIAVOBJECT-FULL done.
