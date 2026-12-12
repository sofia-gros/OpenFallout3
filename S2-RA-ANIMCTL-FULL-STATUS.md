# S2-RA-ANIMCTL-FULL status — FULL per-item element re-audit of the 56 never-individually-re-audited ANIMCTL rows

Lane: S2-RA-ANIMCTL-FULL (VM, read-only audit; no builds, no tests, no flips, no code changes).
Scope: the 56 B2 rows of S2-RR-ANIMCTL-STATUS.md (29 nicontrollermanager.cpp + 27 nigeommorphercontroller.cpp, ledger-G061), including the rows with named unproven items (00455ff0 / 008a9300 palette ctor split, 008b4950 sentinels, 008b5070 forced time, 008b4be0 bounding-sphere seam, 008b8780 integrate body, 008c27f0 size row).
Port audited: PC worktree A:\Project\openfo3-s2-w21 @ f5705c0 (git log verified via SSH helper: f5705c0 on top of 7df12b1), files crates/fo3_render/src/controller_manager.rs (51,584 B, sha256 f7ef2345…) and geom_morpher.rs (48,825 B, sha256 cd0c7a3c…) transferred to ~/workspace/openfallout3/step2-scratch-ra-animctl-full/.
Canon: f3_decomp C++ bodies in nicontrollermanager.cpp / nigeommorphercontroller.cpp (+ nibound_console.cpp for the bound algorithm), ledger-G061 traces (full traces extracted to scratch traces.txt).
Binary arbitration: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, objdump disassembly of the specific functions at their ledger VAs (dis-*.txt in scratch) + .rdata/.data reads via PE section mapping. No expected values were derived from port output.

## Verdict counts

- **PASS: 49**
- **MISMATCH: 7** (008a8830, 008a8e50, 008a9780, 008b4be0, 008b5070, 008b5540, 008b5a60)
- **UNPROVEN: 0**
- Total audited: 56 / 56, every row individually, element by element. No sampling.

## Named items settled from the binary

- **Key-time-range sentinels (008b4950) — SETTLED, port correct.** Disassembly of 0x008b4950: lo init = `fld [0x00E2D75C]` = 0x7F7FFFFF = +f32::MAX; hi init = `fld [0x00DB7260]` = 0xFF7FFFFF = −f32::MAX; per-item locals start at the same pair. Port `lo_key_time = f32::MAX; hi_key_time = -f32::MAX` is bit-exact. Gate is object-flags byte bit 5 (`shr al,5; test al,1`, skip when set) = port `(object_flags >> 5) & 1 == 0` proceed. Loop/comparison order matches canon FUN_00a3a950.
- **Palette ctor argument split (00455ff0 / 008a9300 / 008a9090) — SETTLED, port correct.** Palette ctor body at binary 0x00838E30: arg1 → scene field at +0x18 (with scene-registration calls when non-null), arg2 → the palette map's hash size at +0x0C (malloc arg2×4, zeroed). Manager ctor at 0x008A9300 calls it with `push 0x4F; push pkTarget` → (scene = target, hash size 0x4F) = port `ObjectPalette::new(Some(target_id), 0x4F)`. Register path canon FUN_00a2f610 calls it with (owner = m_pkTarget, 0x25) = port `ObjectPalette::new(Some(target_id), 0x25)`.
- **Map construct row 00455ff0 — SETTLED.** Binary body at 0x00455FF0 = canon FUN_00a2ed80 verbatim: [this+4] = arg1 (hash size), [this+0xC] = 0, table = malloc(arg1×4) memset 0, byte [this+0x10] = arg2. The only call site in the binary (0x00456101) passes (0xFA1, 1): hash size 4001, byte 1. Port `StringPointerMap::construct(hash_size)` (zeroed buckets, count 0, owns_nodes = true) matches every element including the byte's sole canon value 1.
- **Morph setter forced time (008b5070) — SETTLED AGAINST the port.** Binary 0x008B5070, flag-bit-5 path: `fld DWORD PTR [0x00E2CC48]` stored to the time field [esi+0x28]; 0x00E2CC48 = 0xFF7FFFFF = **−f32::MAX**, not 0.0. Port `MORPH_SETTER_FORCED_TIME = 0.0` differs → MISMATCH (below).
- **Bounding-sphere seam (008b4be0) — SETTLED AGAINST the port's called body.** Row's own elements match (see table), and the else-branch centre is a BSS global at 0x0108EC68 (runtime-zero → (0,0,0), radius fldz 0.0; port Vec3::ZERO / 0.0 correct). But the called `ComputeBoundingSphere` (binary 0x00849DD0; canon Bound88::ComputeBoundingSphere in nibound_console.cpp) is the AABB-extremes algorithm: min/max corners per component → centre = midpoint, then radius pass. Port `GeometryBound::compute_bounding_sphere` computes the **centroid average** of the vertices, then max distance — a different algorithm producing different centres/radii → MISMATCH (below).
- **Integrate body (008b8780) — SETTLED, port correct.** Binary 0x008B8780: 5 iterations (esi 0..0x14 step 4), sampleTime = points[i] × fT (table at 0x00F784D4), call SampleLength(iA, iB, sampleTime), × weights[i] (table at 0x00F784C0), accumulate, return sum × fT — exactly port `integrate_sampled_length`; constants already bit-exact per S2-RA-ANIMCTL-R (from_bits forms in the port).
- **Size row (008c27f0) — SETTLED.** Canon NiColorInterpolator::GetColorKeySize body (nigeommorphercontroller.cpp line 61): no key data → 0, else m_ucKeyDataSize = port `get_color_key_size` verbatim. PASS.

## Per-row verdict table

### nicontrollermanager.cpp (29 rows)

| VA | Port counterpart | Verdict | Evidence |
|---|---|---|---|
| 00401840 | `controller_manager_class_name` | PASS | Canon FUN_00a2e1e0 returns the class object's name field; port returns CONTROLLER_MANAGER_CLASS_OBJECT.name = "NiControllerManager". |
| 00402610 | `ControlPointMap::destroy` | PASS | Canon FUN_00a2e4d0 (TargetStandIn deleting dtor): vtable reset, RemoveAll, free table ptr, free self iff flag&1, return this. Port: remove_all + storage clear + return flag (deleting-dtor form; vtable stages are ABI detail). |
| 00422b70 | `controller_manager_rtti` | PASS | Canon FUN_00a2ec40 returns &RTTI node; port returns &CONTROLLER_MANAGER_RTTI. |
| 00432ed0 | `controller_manager_class_object` | PASS | Canon FUN_00a2ede0 returns &shared class object; port returns &CONTROLLER_MANAGER_CLASS_OBJECT. |
| 0043eba0 | `ObjectArrayHolder::destroy` | PASS | Canon ~FUN_00a2eb80: ReleaseObjectArray(m_04). Port: dec_ref every object (delete-at-zero protocol) + clear. |
| 00455ff0 | `StringPointerMap::construct` | PASS | Binary-settled (above): hash size store, zero count, zeroed table alloc, byte arg = 1 at the sole call site 0x00456101; port construct matches incl. owns_nodes = true. |
| 00827ac0 | `release_registered_object` | PASS | Canon ReleaseObject: lookup via FUN_00a2e7d0 → if found, InterlockedDecrement, DeleteThis at zero. Port: index lookup (store idiom) + dec_ref with delete-at-zero. Lookup modelled as direct index; release protocol exact. |
| 0082a200 | `ControlPointMap::destroy` | PASS | Canon DestroyNiTMapBase: two vtable-stage RemoveAll, free ptr at +8, free self iff flag&1. Port destroy: remove_all + clear + return flag. |
| 0082a6a0 | `StringPointerMap::destroy_hash_table` | PASS | Canon FUN_00a2e460: if owns-nodes, per bucket/chain free each value in order; then base cleanups; free table. Port: same order, values recorded in freed_values, remove_all, buckets cleared. |
| 0082a890 | `StringPointerMap::destroy` | PASS | Canon FUN_00a2eb40 deleting dtor: RemoveAll ×2 stages, free table ptr, free self iff flag&1. Port: remove_all + clear + return flag. |
| 00838ec0 | `ObjectPalette::set_scene` | PASS | Canon FUN_00a2edf0: *(self+0x18) = scene (palette scene field, confirmed by palette ctor disasm). Port stores scene. |
| 00838ed0 | `ObjectPalette::destroy` | PASS | Canon FUN_00a2ee70 (palette deleting dtor, size 0x1C): map RemoveAll (two stages), free table, base cleanup, free self iff flag&1. Port: map remove_all + buckets clear + return flag. |
| 00838f70 | `set_map_value_or_remove` | PASS | Canon FUN_00a2ee40: null value → remove-by-name call on the map at self+8, return; else SetAt(name, obj). Port: None → remove_at, Some → set_at. |
| 008a8830 | `link_sequences_to_target` | **MISMATCH** | Canon FUN_00a2e2e0 FIRST calls base LinkObject(*kStream), then binds each sequence to pkRoot. Port function takes no stream and performs no base link call — that element is absent. (Loop, null-skip, bind call with target otherwise match.) |
| 008a8880 | `ControllerManager::is_equal` | PASS | Canon FUN_00a2e320 body: base equality → sequence size equality → map entries (lookup in other map by key, object equality, false on any miss) → slot pairs (both present: equal; one null: false; both null: ok). Port is_equal reproduces all elements in order. |
| 008a8960 | `update_transition_destinations` | PASS | Canon FUN_00a2e420: while i < count at +0x4C, element from array at +0x44, iff field at +0x44 == 4 call virtual (p, f, 0); return 0. Port: playing list, state == 4, update(time, false), returns 0. |
| 008a8da0 | `SequenceSetHolder::save_to_stream` | PASS | Canon FUN_00a2e9f0: base save, SerializeValue(flag), SerializeValue(array size as uint), SaveLinkID per non-null entry, SaveLinkID(m_pkLast). Port: identical order/conditions. |
| 008a8e50 | `post_load_fixup` | **MISMATCH** | Canon FUN_00a2eaa0 elements absent from port: (1) first call FUN_00a6d5e0(source); (2) source->FUN_00a64670() refresh call after the notify; (3) notifier pending accumulation (m_uiPending += notify(...)). Port signature (notify_result, source_version, source_palette) makes (1)–(3) impossible; only cumulative = notify result, the >= 0x0A010068 gate, and the palette refcount swap are present. |
| 008a8fb0 | `ControllerManager::destroy` | PASS | Canon FUN_00a2ebb0 release steps all have port counterparts in substantially the canon order: seq-array cleanup, listener-array clear/destroy, palette ref release, sequence-set object release (ReleaseObjectArray at +0x6C), object-map DestroyHashTable, playing-array storage free, base cleanup. Bookkeeping zeroing modelled. |
| 008a9090 | `register_all` | PASS | Canon FUN_00a2f610: base register (fail → false) → each sequence v21(arg) → palette v21(arg) if present (return true) → else create palette (owner, 0x25 — split settled above) with refcount swap → true. Port matches all elements. |
| 008a9140 | `SequenceArray::add_first_empty` | PASS | Canon FUN_00a2ec90 (SeqArr::Add): null element → 0xFFFFFFFF; if ESize < Size, backward scan for the last run of empty slots (break after first non-empty past a found slot), place + ESize++ + return slot; else grow by GrowBy when full via SetSize, SetAt, return old size. Port add_first_empty reproduces each branch incl. the break rule. |
| 008a92e0 | `destroy_deleting` | PASS | Canon FUN_00a2ef80: FUN_00a2ebb0(this); free 0x7C iff flag&1; return this. Port: destroy() + return flag. |
| 008a9300 | `ControllerManager::new` | PASS | Binary 0x008A9300 element-checked: base ctor call; seq array Construct(0, 10); format map hash size 0x25 with zeroed table and byte 0; SetTarget(pkTarget); palette created (pkTarget, 0x4F) with refcount assignment; listener lookup array created empty; list zeroed. Port new: construct(0,10), map 0x25, target stored, palette (target, 0x4F), cumulative flag stored. Palette split settled from binary. |
| 008a96e0 | `clone_into` | PASS | Canon CloneControllerManager: base CopyMemberData (port: manual copy of the time-controller fields) → cumulative flag copy → per-slot MakeClone + AttachSeqToOwner(clone, shared-name handle, 0) (port: clone callback + attach_sequence(..., stream name, false)) → palette MakeClone with refcount swap. All elements present in order. |
| 008a9780 | `process_clone` | **MISMATCH** | Canon FUN_00a2f420 FIRST calls ProcessCloneBase(kCloning) (base-class ProcessClone). Port process_clone has no base call and no base callback parameter — element absent. (Per-sequence ProcessClone + bind-to-target, clone-map set rebuild with append-original fallback, palette process step (reduced to a flag) otherwise present.) |
| 008a9920 | `ControllerManager::create` | PASS | Canon FUN_00a2f6c0: allocate 0x7C, construct in place, return (0 on alloc failure, modelled). Port create() = default manager (seq array (0,10), map 0x25, no palette — matching the default ctor, distinct from the (target, cumulative) ctor row 008a9300). |
| 008a9940 | `link_object` | PASS | Canon FUN_00a2f6e0: base LinkObject → count = GetLinkID → SetSize(count) → per loaded sequence: skip if already owned; set owner; accumulation root defaults to target name when empty; name = stream name when the stream-name handle is non-empty; refcount inc/dec around array Add; object-map SetAt(name, seq). Port reproduces all elements in order. |
| 008a9a60 | `blend_to_sequence` | PASS | Canon FUN_00a2f800: seq state != INACTIVE → false; else temp = GetTempBlendSequence(seq, key); return temp->FUN_00a350d0(seq, b, a, c, 1.0f, 1.0f, 0). Port: same gate, manager temp-blend lookup, blend_from(source, time_b, time_a, arg, 1.0, 1.0, 0). (The temp blend sequence's own blend body is row 008a94d0's seam, not this row's element.) |
| 008a9ab0 | `create_clone` | PASS | Canon FUN_00a2f850: allocate 0x7C → construct (or null) → CloneControllerManager(clone, kCloning) → return clone. Port: create() + clone_into. |

### nigeommorphercontroller.cpp (27 rows)

| VA | Port counterpart | Verdict | Evidence |
|---|---|---|---|
| 0046c1e0 | `morpher_class_object` | PASS | Canon FUN_00a3afd0 returns &shared class object g_011f3728; port returns &MORPHER_CLASS_OBJECT. |
| 0056d910 | `GeomMorpherController::destroy` (deleting form) | PASS | Canon FUN_00a3b530: BaseCleanup(); free 0x44 iff flags&1; return this. Port destroy(delete_storage): cleanup body + return flag. |
| 008b4750 | `set_target` | PASS | Canon FUN_00a3a750: pkTarget->IsAVObject() → base SetTarget(pkTarget), and if m_pkInterpolator: AdvanceControllerTime + m_bManagerControlled = true; else base SetTarget(0). Port: is_av_object gate, target stored, any-interpolator presence → advance + manager_controlled, rejected → target None. |
| 008b47a0 | `apply_to_all_items` | PASS | Canon ApplyToAllItems: for i < entries count: item = GetItem(i); if item: item->Apply(v1, v2). Port free function: identical loop/condition/argument order. |
| 008b47f0 | `load_from_stream` | PASS | Canon LoadFromStream: base load fail → false; morph data present → its load call; while index < count: item present → its load call; return true. Port: base_load callback, load_one for morph data and for each present interpolator item, true. |
| 008b4870 | `get_morph_target_name` | PASS | Canon GetMorphTargetName: md->GetTarget(idx)->GetName() handle. Port: morph data get_target(idx) name (bounds/null modelled as None). |
| 008b48a0 | `get_interpolator` | PASS | Canon FUN_00a3a8a0: return items[idx].p (the item's interpolator pointer). Port returns the item's interpolator. |
| 008b48b0 | `set_interpolator` | PASS | Canon FUN_00a3a8b0: if old != new: dec-ref old, store, inc-ref new. Port: replace slot contents (ownership models the refcount protocol; identity case is vacuous under ownership). |
| 008b4900 | `create_morph_weight_interpolator` | PASS | Canon CreateMorphWeightInterpolator: value = items ? items[idx].m_fWeight : 0.0f; allocate float interpolator with value (null on alloc failure, modelled). Port: same value rule, FloatInterpolator::new(value). |
| 008b4940 | `ZeroInitializedPair::new` | PASS | Canon FUN_00a3a940: a = 0, b = 0.0f, return self. Port: {0, 0.0}. |
| 008b4950 | `update_key_time_range` | PASS | Sentinels settled bit-exact from binary (above); gate, numTargets = morphData ? numTargets : 0, do-while loop, per-item lower/upper init pair, min/max updates in canon order all match port. Interpolator range query is the trait seam (call + use of results are this row's elements and match). |
| 008b4ba0 | `mark_geometry_dirty` | PASS | Canon FUN_00a3aba0: if tgt && need: data->SetDirtyFlags(1); if (flags&1) && data->f24: data->s40(); need = false (inside the gate). Port: target present && needs_update → set_dirty_flags(1); (object_flags&1) && rebuild_requested → rebuild call; needs_update = false inside the gate. |
| 008b4be0 | `update_geometry_bound` + `GeometryBound::compute_bounding_sphere` | **MISMATCH** | Row elements match (count != 0 → first-target sphere, loop i=1..count compute + merge, else centre/radius, write centre + radius to geometry bound; else centre (0,0,0)/radius 0 binary-confirmed). BUT the called compute body differs: canon/binary ComputeBoundingSphere = AABB min/max-extremes → midpoint centre + radius pass; port = centroid average + max distance. Different algorithm, different results. |
| 008b4cb0 | `apply_to_all_interpolators` | PASS | Canon FUN_00a3acb0: base pass call with the argument first; loop over item count; non-null interpolator → Slot26(argument). Port: base_pass(self, argument) first, loop to target count, present interpolator → apply_argument(argument). |
| 008b4e50 | `apply_entry_value_to_interpolator` | PASS | Canon FUN_00a3ae50 (@f3-verified body): value = entries ? entries[index].value : 0.0f; pose-cast the interpolator (RTTI chain test) and SetFloatValue(value) through it. Port: value = items non-empty ? stored weight : 0.0; is_pose_type() gate → set_float_value(value). |
| 008b4f30 | `GeomMorpherController::destroy` | PASS | Canon ~FUN_00a3af10: morph data pointer released first; interpolator items destroyed back-to-front; array storage freed. Port: morph_data = None; items popped back-to-front clearing interpolators. |
| 008b5070 | `MorphUpdateRequest::apply_setter_argument` | **MISMATCH** | All decision-chain elements match canon FUN_00a3b080 / binary 0x008B5070 (no-data return; rejected → acknowledged + return; validate-or-suppressed → pending; owner/pending gates; UpdateMorphWeights(m_28); global switch, availability, owner info flag == 1 gates; create + Attach; Check(obj, 2) fail → release) EXCEPT the forced-time value: canon/binary stores −f32::MAX (0x00E2CC48 = 0xFF7FFFFF) on the flag-bit-5 path; port stores MORPH_SETTER_FORCED_TIME = 0.0. |
| 008b5340 | `save_to_stream` | PASS | Canon FUN_00a3b350: base save → Save(object flags) → SaveLink(morph data) → Save(needs-update byte) → Save(target count) → per target SaveLink(interpolator) then Save(weight). Port: identical order. |
| 008b5540 | `GeomMorpherController::new` | **MISMATCH** | Canon FUN_00a3b550 returns new Obj_b10413F3(0): object flags 0, morph data null, no items, m_bUpdateEnabled = **false**, update-normals/needs-update/update-bounds false. Port new() = Default with update_enabled = **true**. All other elements match; the update-enabled element differs. |
| 008b5590 | `link_object` | PASS | Canon FUN_00a3b5a0 version ladder reproduced element-for-element: base LinkObject; morph data = loaded object; version < 0x14010003 → ClearInterpolatorArray + per-target weight = target morph weight; version < 0x0A010068 && morph data → per-target virtual SetInterpolator(this, target name, index) (port: create float interpolator + set, name-based creation is the seam call); else-if version < 0x14010003 → link-id count, if != 0 per-index loaded interpolator set; morph data && version <= 0x0401000C → virtual SetTime(lo, hi) (port set_key_times). |
| 008b5a00 | `set_morph_data` | PASS | Canon SetMorphData: store morph data; FUN_00a3b460() (item-array rebuild — port rebuild_interpolator_items); if bCanUpdate: vtable v59 update (port update_geometry_bound). |
| 008b5a60 | `copy_member_data` | **MISMATCH** | Canon FUN_00a3ba70 FIRST calls NiInterpController::CopyMemberData(pkDest, *kCloning) (base time-controller member copy). Port copy_member_data has no base call/callback and copies only object_flags before the morph-data step — dest frequency/phase/key-time etc. are never copied. (Flags copy, SetMorphData with dest-target presence, global needs-update marking of both, per-item clone + refcount swap, unconditional weight copy otherwise match.) |
| 008b5b70 | `create_clone` | PASS | Canon FUN_00a3bb80: new controller → FUN_00a3ba70(clone, kCloning) → return clone. Port: new + copy_member_data. (Inherits 008b5a60's base-copy gap via that row; this row's own elements — allocate, copy, return — match.) |
| 008b8780 | `integrate_sampled_length` | PASS | Body settled from binary (above): 5 samples, points × interval, SampleLength(iA, iB, t), × weights, sum, × interval. Constants bit-exact (S2-RA-ANIMCTL-R). |
| 008bfcb0 | `target_is_morpher_derived` | PASS | Canon IsRTTIDerivedFrom: if tgt: walk tgt->GetRTTI() base chain for the morpher RTTI node → true; else false. Port: target present → walk chain for GEOM_MORPHER_RTTI. |
| 008c27f0 | `ColorInterpolator::get_color_key_size` | PASS | Canon body verbatim: no key data → 0; else m_ucKeyDataSize. Port identical. |
| 00bd8090 | `OffsetFieldRecord::second_field_mut` | PASS | Canon FUN_00a41590: return &m4 (field at offset 4). Port returns &mut second (offset 4). |

## Flip-eligible PASS list (49 rows)

Flip-eligible on the standing S2-BATCH-4 build/test PASS at the same HEAD f5705c0 (cargo check -p fo3_render exit 0; cargo test -p fo3_render 42 passed / 0 failed / 1 ignored — S2-BATCH-4-STATUS.md, standing per S2-RR-ANIMCTL):

nicontrollermanager.cpp (26): 00401840, 00402610, 00422b70, 00432ed0, 0043eba0, 00455ff0, 00827ac0, 0082a200, 0082a6a0, 0082a890, 00838ec0, 00838ed0, 00838f70, 008a8880, 008a8960, 008a8da0, 008a8fb0, 008a9090, 008a9140, 008a92e0, 008a9300, 008a96e0, 008a9920, 008a9940, 008a9a60, 008a9ab0

nigeommorphercontroller.cpp (23): 0046c1e0, 0056d910, 008b4750, 008b47a0, 008b47f0, 008b4870, 008b48a0, 008b48b0, 008b4900, 008b4940, 008b4950, 008b4ba0, 008b4cb0, 008b4e50, 008b4f30, 008b5340, 008b5590, 008b5a00, 008b5b70, 008b8780, 008bfcb0, 008c27f0, 00bd8090

## MISMATCH list (7 rows, for a fix lane)

- 008a8830 — add the base LinkObject(stream) call at the head of link_sequences_to_target (needs a stream/base-link parameter).
- 008a8e50 — post_load_fixup lacks FUN_00a6d5e0(source), the source refresh call FUN_00a64670(), and the notifier pending accumulation.
- 008a9780 — process_clone lacks the base ProcessClone call (add a base callback, as in link_object/save paths).
- 008b4be0 — GeometryBound::compute_bounding_sphere must be the canon AABB-extremes algorithm (min/max corners → midpoint centre, then radius pass), not centroid averaging.
- 008b5070 — forced time on the flag-bit-5 path is −f32::MAX (binary 0x00E2CC48), not 0.0: MORPH_SETTER_FORCED_TIME must be -f32::MAX.
- 008b5540 — the fresh-controller factory's m_bUpdateEnabled is false; port GeomMorpherController::new()/Default yields update_enabled = true.
- 008b5a60 — copy_member_data lacks the base NiInterpController::CopyMemberData step (dest time-controller fields never copied).

## Naming grep

grep -E "FUN_|DAT_|Cls_|param_|unk_|GlobalObject" over both audited port files (geom_morpher.rs, controller_manager.rs @ f5705c0): **zero hits — clean.**

S2-RA-ANIMCTL-FULL done. No flips made by this lane.
