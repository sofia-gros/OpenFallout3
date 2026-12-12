# S2-PRESENCE-102 — hand-verification of the 102-row ABSENT residue from S2-PRESENCE-216

Started: 2026-12-06 01:23 JST. Finished: 2026-12-06 ~01:50 JST. Lane S2-PRESENCE-102. READ-ONLY everywhere except this file + step2-scratch-presence-102/.
Target tree: int6 @ e72a558a4102af8cbb491180ac34386cbc0fa7f9 (PC HEAD verified via ssh-pc.sh; pulled once via `git archive e72a558` into step2-scratch-presence-102/int6-tree/, 460 files / 372 .rs). All checks ran against that exact tree.

## HEADLINE RESULT
**PRESENT 102 / ABSENT 0 / UNDECIDABLE 0 (sum = 102).** The entire residue is the same bookkeeping artifact the predecessor found in the verified blocks: every row's distinctive trace element is present, in the right port file/function, in int6 @ e72a558. The automated ABSENT signal fired only because these rows' RA records yielded no extractable name signals (empty `signals` field in presence-all.tsv for all 102). No genuine drop exists in the residue; combined with the predecessor's arithmetic, all 216 contained-gap rows are present-but-uncredited (explanation (b) for the full 216).

## Method
Per row: distinctive element from the flip family's RA/batch/V record + ledger canon_trace (audit/chunks/ledger-*.tsv) — a (name, value-bits) pair, a trace-specific constant, a formula shape, or a call sequence — required in the named port file/function context in the e72a558 tree. Name-only hits were never used alone. Per-row table: step2-scratch-presence-102/presence-102.tsv (ledger, line, VA, class, distinctive element, file:line in int6).

## Per-family evidence (all PRESENT)
- **S026 ×32 (CA-44/45/47/48 setting ctors):** (name, bits) from step2-scratch-ra-ca{44,45,47,48}/exe_rows.json matched exactly as `GameSetting::new(bits, "name")` in fo3_ui/src/setting_collection.rs:1721–1860 (e.g. fPersBoastIntel 0x40000000 @1722, iPersuasionDemandDisposition 0xfffffffe @1735; the 8 zero-bits rows match GameSetting::new(0x0000_0000, name) with the per-setting init-fn doc comment).
- **G036 ×5 (GEN-F005 empty bodies):** canon bodies are 1-byte RETs; the flip list names all 5 VAs among the 219 implemented as fo3_gamebryo_core/src/reserved_noops.rs (RESERVED_NOOP_COUNT=219 @14, tests registry_has_one_slot_per_reserved_function / every_slot_is_the_empty_function @31/38).
- **DTORCORE ×11 (G014:2, G022:1, S012:2, S014:1, S020:5):** each row's exact mangled BSSimpleArray element type is a registry entry in fo3_gamebryo_core/src/bs_simple_array_dtors.rs (NavMeshObstacleEdge* @194, TESObjectCELL* @196, SandBoxChoiceListItem @315, EdgeExtraInfo @220, NavMeshInfo* @235, SpecialBookButton @332, CombatSearchLocation @262 + AStarNode<CombatPlanNode*,CombatPlanLink*>* @269, WeaponData @282, TESAmmo* @283; B-form rows covered by the entry's true,true form flags).
- **G068 ×5 (NiNode):** scene_graph.rs — apply_transform_to_children @2053 (R^T*(kMat*R); (R^T*(kMat*t+kTrn−t))/scale), node_update_selected_downward_pass @1702 ((flags>>3)&1 save/replace/restore), node_update_transform_and_bounds @1841 (two bound phases), update_world_bound_from_children @1879 (flag19 && !flag13, set-then-merge), get_object_by_name @1330 (self, then DFS).
- **G069 ×13 (NiStream ×7 + NiSkinPartition ×5 + NiAccumulator ×1):** fo3_nif/src/stream.rs — remove_object_loader @729, invoke_named_factory @735, save_top_level_objects @1246, save_link_ids @1326 (seek-back rewrite), change_object @1132, register_object_loader returns 0 @711, add_object duplicate→false @1151. skin_partition.rs — normalize_weights @725 (sum, 1/sum, scale), contains_sorted_subset @528, build_triangle_list @381, find_matching_item @1279 (flags[i]=1, ret i / −1), WeightMap::destroy @862 (double remove_all + free + flags&1), set_sorting_camera @1886.
- **G350 ×8 (token reader):** fo3_ui/src/token_reader.rs — skip_whitespace @127 (64-byte chunks, matches the __declspec SkipWhitespace marker row), read_byte_value @460 (null source → 0), get_float_value @342, read_double @351 (strtod at cursor), read_until_value @364, read_signed_int64 @331 (both twin traces dcc860/dcc8a0), read_bool @429 (peek 6, "true"+terminator, advance 4).
- **G072 ×4:** particle_system.rs set_selective_update_flags @984 (|=2, |=0xC, bit4 from rigid), create_interpolator_by_index @1625 (0→Float(0.0), 1→Bool(false)), EmitterController::create @1871; particle_mesh_emitter.rs mesh_reconstruction_sample @763 (no model data/skin/group → false).
- **G067 ×2:** image_convert.rs — add_image_reader @2602 (insert(0) = canon AddHead); the +0x990 reader-list-head accessor (008457b0) is realised as DevImageConverter's pub `readers` field @2586, head-maintained; the RA-IMGCONVERT-FIX flip scope explicitly credits this VA.
- **G008 ×11 (ShadowSceneNode):** fo3_render/src/shadow_scene.rs — find_first_match @719, list_item_at @652, candidate_is_valid @1112, process_node_children @1118, update_shadow_lights @1932, set_shadow_enabled_by_key @690, check_bound_and_children @1181 (gate fail → false, as canon), add_bound @1558, remove_light_from_node @2431, remove_bound_by_owner @1571, add_object @1919.
- **G061 ×4:** controller_manager.rs — ControlPointMap::lookup @528 (key%hash_size chain walk, key 0 never matches), transition_sequence @819 (deactivate + start_sequence arg order), find_item_by_binding_id @652 (inc_ref while examining, require-flag gate), attach_sequence @998 (owner rollback on bind failure, palette copy at target+8).
- **G353 ×4:** fo3_physics/src/bhk_rigid.rs — pop_and_release @75, get_linked_record_value @121 (two-level guard → record.unk08), add_motion_type_name @178 (1→DYNAMIC, 2/3→SPHERE, 4/5→BOX, AddFirstEmpty), register_loaded_object @757 (kind constraint/ref-object → add_ref + tail push).
- **S001 ×3:** extra_data.rs — remove_entry_for_type_62 @7140, remove_entry_for_type_69 @7155 (canon: push 62/69; call remove-by-type), field_dword_or_zero(53, 0xc) @7546 (canon: lookup 0x35, return +0xc dword or 0).

## Self-check (brief step 5) — 5/5 PASS, method not too strict
1. S026 verified block: fVATSGrenadeRangeMin = GameSetting::new(0x4300_0000, ...) @ setting_collection.rs:1534 ✓
2. S025 line 141 (GEN-THUNK-2): GameSetting::new(0x437a_0000, "fAlignGoodMinKarma") @ setting_collection.rs:11475 — same line as at b373511 ✓
3. S052 line 3 (RTTI): doc comment "初期化関数 0x00c8da80 / オブジェクト 0x0106fd00" @ rtti_objects.rs:51 ✓
4. S038 line 2 (F004): doc comment "静的初期化子 (原典 VA 0x00c85a20)" @ registered_float_settings.rs:2265 ✓
5. INI row: ("General", "uInterior Cell Buffer") pair @ ini_registry.rs:1124 (+ default "3" @1181) ✓

## ABSENT list / drop routes
None. No row is ABSENT, so no drop route is named for any row.

## UNDECIDABLE list
None. Every row had a distinctive element in its flip record or canon trace.

## Scratch (~/workspace/openfallout3/step2-scratch-presence-102/)
- presence-102.tsv — per-row deliverable (102 rows, class totals sum to 102)
- int6-tree/ — the e72a558 tree as pulled; int6-e72a558.tar — the archive
