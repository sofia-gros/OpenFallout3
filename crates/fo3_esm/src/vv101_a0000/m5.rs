//! VV-101 batch 5: chunk loaders (shared engine) and the remaining
//! save/init bodies. The file object is a seam: chunk tags, continuation
//! flags and read results are supplied in canon consumption order, and
//! every file operation is logged in order.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

/// Seam for a chunked record file.
#[derive(Default)]
pub struct ChunkStream {
    /// Chunk tags in read order.
    pub tags: Vec<u32>,
    /// Continuation flag after each iteration (the loop-exit query).
    pub more: Vec<bool>,
    /// Form-id reads in consumption order.
    pub ids: Vec<u32>,
    /// Current chunk size reported by the file.
    pub chunk_size: u32,
    /// File version reported by the file.
    pub version: u16,
}

/// Mutable record state touched by the loaders.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct LoadState {
    pub editor_id: String,
    pub script_id: u32,
    pub markers: u32,
    pub field74: u32,
    pub field88: u32,
    pub sound: u32,
    pub voice: u32,
    pub radio: u32,
    pub extra: u32,
    pub linked8: i32,
    pub linked4: u32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum LoaderKind {
    /// 004a7330: base load, then the four-case loop.
    Collection,
    /// 004ba1f0: file prefix call, then the same loop as Collection.
    CollectionPrefixed,
    /// 004ada80: base load + flag(false), plus FULL/DEST/MANM cases.
    FormBase,
    /// 004a7710: FormBase plus SNAM (0x53) -> field74, SNV (0x56) -> field88.
    FormWithSound,
    /// 004ad3e0: FormBase plus PFPC -> linked8, PFIG -> linked4.
    FormLinked,
    /// 004b3650: FormWithSound plus MANV/MANW/MANR cases.
    Activator,
}

pub fn load_chunks(kind: LoaderKind, stream: &ChunkStream, state: &mut LoadState, log: &mut SeamLog) -> bool {
    if kind == LoaderKind::CollectionPrefixed {
        note(log, "file_00448cc0".into());
    }
    note(log, "base_load".into());
    if kind != LoaderKind::Collection && kind != LoaderKind::CollectionPrefixed {
        note(log, "call_00454240(false)".into());
    }
    let mut id_iter = stream.ids.iter();
    for (i, tag) in stream.tags.iter().enumerate() {
        match *tag {
            0x44494445 => {
                note(log, "read_editor_id".into());
                state.editor_id = "editor".to_string();
                note(log, "set_editor_id".into());
            }
            0x444e424f => note(log, "read_bounds".into()),
            0x43504650 if kind == LoaderKind::FormLinked => {
                let v = stream.chunk_size as i32;
                note(log, format!("read_i32({v})"));
                state.linked8 = v;
            }
            0x47494650 if kind == LoaderKind::FormLinked => {
                let id = id_iter.next().copied().unwrap_or(0);
                note(log, format!("read_id({id})"));
                state.linked4 = id;
            }
            // FULL/SCRI/DEST exist only in the form loaders' canon
            // switches; the Collection switches (004a7330/004ba1f0) have
            // no such cases, so those kinds ignore the chunks entirely.
            0x4c4c5546 if kind != LoaderKind::Collection && kind != LoaderKind::CollectionPrefixed => note(log, "load_full_name".into()),
            0x4c444f4d | 0x44444f4d | 0x44534f4d | 0x54444f4d => note(log, "load_model".into()),
            0x53444f4d => {
                note(log, format!("read_chunk_data({})", stream.chunk_size));
                note(log, format!("process_chunk_data({},{})", stream.chunk_size, stream.version));
            }
            0x49524353 if kind != LoaderKind::Collection && kind != LoaderKind::CollectionPrefixed => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.script_id = id;
                note(log, format!("script_id={id}"));
                note(log, "script_link(this)".into());
            }
            0x54534544 | 0x44545344 if kind != LoaderKind::Collection && kind != LoaderKind::CollectionPrefixed => note(log, "load_destruct".into()),
            0x4d414e4d if kind == LoaderKind::FormBase => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.markers = id;
                note(log, format!("markers={id}"));
            }
            0x4d414e53 if kind == LoaderKind::FormWithSound || kind == LoaderKind::Activator => {
                let id = id_iter.next().copied().unwrap_or(0);
                if kind == LoaderKind::Activator {
                    state.sound = id;
                } else {
                    state.field74 = id;
                }
                note(log, format!("read_id({id})"));
            }
            0x4d414e56 if kind == LoaderKind::FormWithSound => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.field88 = id;
                note(log, format!("read_id({id})"));
            }
            0x4d414e56 if kind == LoaderKind::Activator => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.voice = id;
                note(log, format!("read_id({id})"));
            }
            0x4d414e57 if kind == LoaderKind::Activator => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.radio = id;
                note(log, format!("read_id({id})"));
            }
            0x4d414e52 if kind == LoaderKind::Activator => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.extra = id;
                note(log, format!("read_id({id})"));
            }
            _ => {}
        }
        if kind == LoaderKind::Collection || kind == LoaderKind::CollectionPrefixed {
            if !stream.more.get(i).copied().unwrap_or(false) {
                break;
            }
        } else {
            if !stream.more.get(i).copied().unwrap_or(false) {
                break;
            }
        }
    }
    true
}

// Leveled-list loaders 004af7a0 (form type 0x34) and 004afbb0 (0x4c):
// the type gate runs first; then a do-while over chunks with the nested
// LVLO/COED pair; the current-entry global is a seam token cleared by
// COED; the flag call with false precedes the true return.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct LeveledState {
    pub current_entry: u32,
    pub chance: u8,
    pub flags: u32,
    pub global: u32,
    pub entries: Vec<(u16, u16, u32)>,
}

pub fn load_leveled_list(
    expected_type: u8,
    form_type: u8,
    stream: &ChunkStream,
    nested_tags: &[u32],
    entry_data: &[(u16, u16, u32)],
    chance_value: u8,
    flags_value: u32,
    state: &mut LeveledState,
    log: &mut SeamLog,
) -> bool {
    note(log, "file_00448cc0".into());
    if form_type != expected_type {
        return false;
    }
    note(log, "base_load".into());
    let mut entry_iter = entry_data.iter();
    let mut nested_iter = nested_tags.iter();
    let mut id_iter = stream.ids.iter();
    for tag in &stream.tags {
        match *tag {
            0x44494445 => {
                note(log, "read_editor_id".into());
                note(log, "set_editor_id".into());
            }
            0x444e424f => note(log, "read_bounds".into()),
            0x4f4c564c | 0x44454f43 => {
                if let Some(nested) = nested_iter.next() {
                    match *nested {
                        0x4f4c564c => {
                            let e = entry_iter.next().copied().unwrap_or((0, 0, 0));
                            note(log, "read_entry(12)".into());
                            note(log, format!("list_add({},{},{},0)", e.0, e.1, e.2));
                            state.entries.push(e);
                            state.current_entry = 1;
                        }
                        0x44454f43 => {
                            if state.current_entry != 0 {
                                note(log, "alloc_extra".into());
                                note(log, "extra_load(file)".into());
                                note(log, "entry_extra=extra".into());
                                state.current_entry = 0;
                            }
                        }
                        _ => {}
                    }
                }
            }
            0x444c564c => {
                note(log, "read_chance(0)".into());
                state.chance = chance_value;
                note(log, format!("list_set_chance({chance_value})"));
            }
            0x464c564c => {
                note(log, "read_flags(0)".into());
                state.flags = flags_value;
            }
            0x474c564c => {
                let id = id_iter.next().copied().unwrap_or(0);
                note(log, format!("read_id({id})"));
                state.global = id;
            }
            _ => {}
        }
    }
    note(log, "call_00454240(false)".into());
    true
}

// 004ae240: one-time init: component init, the furniture-marker check
// call, then the flag call with 1 — only when not yet initialised.
pub fn init_once_ae240(initialized: bool, log: &mut SeamLog) {
    if !initialized {
        note(log, "component_init(this)".into());
        note(log, "call_004adcc0".into());
        note(log, "call_00454240(1)".into());
    }
}

// 004af180: one-time init with two component inits in order.
pub fn init_once_af180(initialized: bool, log: &mut SeamLog) {
    if !initialized {
        note(log, "first_init(this)".into());
        note(log, "second_init(this)".into());
        note(log, "call_00454240(1)".into());
    }
}

// 004adcc0: furniture marker check: bit 14 of flags or a nonzero field
// 0x84 returns early; otherwise one of two warnings by the model-validity
// seam, then Reset(0) in both warning paths.
pub fn check_furniture_markers(flags: u32, field84: u32, model_valid: bool, model_path: &str, name: &str, log: &mut SeamLog) {
    let b = (flags >> 14) & 1;
    if b != 0 {
        return;
    }
    if field84 != 0 {
        return;
    }
    if !model_valid {
        note(log, format!("warn(MODELS: No FurnitureMarkers found in '{model_path}'.)"));
    } else {
        note(log, format!("warn(MODELS: You have not selected any FurnitureMarkers for '{name}'.)"));
    }
    note(log, "reset(0)".into());
}

// 004a84b0: status query: null -> false; state&0x7f: 0 -> false; 1 ->
// the actor-value seam call result compared to 0.0; default -> true.
pub fn status_query(record: Option<u8>, seam_value: f32, log: &mut SeamLog) -> bool {
    match record {
        None => false,
        Some(state) => match state & 0x7f {
            0 => false,
            1 => {
                note(log, "call_00543420(0x14,player,&value)".into());
                seam_value == 0.0
            }
            _ => true,
        },
    }
}

// 004ab7c0: cast seam; on success: base copy, a 0x134-byte memcpy from
// source+0x18, then three sub-record copies at 0x14c/0x158/0x164.
pub fn copy_big_record(dst_block: &mut [u8; 0x134], src: Option<[u8; 0x134]>, log: &mut SeamLog) {
    if let Some(block) = src {
        note(log, "copy_base".into());
        note(log, "memcpy(0x18,0x134)".into());
        *dst_block = block;
        note(log, "sub14c_copy".into());
        note(log, "sub158_copy".into());
        note(log, "sub164_copy".into());
    }
}

// 004bb4b0: tree copy: base copy; rebuild the seed list from the source
// (clear, then add each in order); copy the data record and two fields.
pub fn copy_tree(dst_seeds: &mut Vec<u32>, src_seeds: &[u32], dst_data: &mut u64, src_data: u64, dst_tail: &mut [u32; 2], src_tail: [u32; 2], cast_ok: bool, log: &mut SeamLog) {
    if !cast_ok {
        return;
    }
    note(log, "copy_base".into());
    dst_seeds.clear();
    note(log, "seeds_remove_all".into());
    for s in src_seeds {
        dst_seeds.push(*s);
        note(log, format!("seeds_add({s})"));
    }
    note(log, "data_copy_v18c".into());
    *dst_data = src_data;
    *dst_tail = src_tail;
}

// 004a5990: save with parts at -0x14, +0x30, -8 and a conditional SNAM
// tag for the linked record's field at +0x0c.
pub fn save_record_a5990(linked_value0c: Option<u32>, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub-14_init".into());
    note(log, "sub30_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub-8_init".into());
    note(log, "write_raw(this+0x54,1)".into());
    if let Some(v) = linked_value0c {
        note(log, format!("save_tag(0x4d414e53,{v})"));
    }
    note(log, "save_finish".into());
}

// 004b6640: save returning the finish result, with six part inits.
pub fn save_record_b6640(finish_result: bool, log: &mut SeamLog) -> bool {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_init".into());
    note(log, "sub48_init".into());
    note(log, "sub68_init".into());
    note(log, "sub144_init".into());
    note(log, "sub14c_init".into());
    note(log, "call_00455860".into());
    note(log, "save_finish".into());
    finish_result
}

// 004b7360: save with conditional SNAM (sound) and QNAM (quest) tags.
pub fn save_record_b7360(sound_id: Option<u32>, quest_id: Option<u32>, flags94: u8, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "part3c_init".into());
    note(log, "part48_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "part68_init".into());
    note(log, "part30_init".into());
    note(log, "part7c_init".into());
    note(log, format!("write_raw(flags94,{flags94})"));
    if let Some(id) = sound_id {
        note(log, format!("save_tag(0x4d414e53,{id})"));
    }
    if let Some(id) = quest_id {
        note(log, format!("save_tag(0x4d414e51,{id})"));
    }
    note(log, "save_finish".into());
}

// 004a3700: node save: model triple, DATA tag with the ui index, the
// conditional SNAM sound tag, and a swap-write-swap of the 4-byte data.
pub fn save_node(ui_index: u32, sound_id: Option<u32>, big_endian: bool, data: &mut u32, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "model_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, format!("save_tag(0x41544144,{ui_index})"));
    if let Some(id) = sound_id {
        note(log, format!("save_tag(0x4d414e53,{id})"));
    }
    if big_endian {
        *data = data.swap_bytes();
        note(log, "data_swap".into());
    }
    note(log, "save_tag_data(0x4d414e44,data,4)".into());
    if big_endian {
        *data = data.swap_bytes();
        note(log, "data_swap".into());
    }
    note(log, "save_finish".into());
}

// 004a61c0: save of the DNAM record: the form reference is replaced by
// its id (0 when null) in a COPY, swapped under the global flag, written
// under DNAM, and swapped back.
pub fn save_saved_form(form_ref_id: Option<u32>, big_endian: bool, data: &mut [u32; 2], log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "model_save(0x4c444f4d,0x54444f4d)".into());
    let mut copy = *data;
    copy[0] = form_ref_id.unwrap_or(0);
    if big_endian {
        copy = [copy[0].swap_bytes(), copy[1].swap_bytes()];
        note(log, "data_swap".into());
    }
    note(log, "save_tag_data(0x4d414e44,copy,8)".into());
    if big_endian {
        note(log, "data_swap".into());
    }
    let _ = data;
    note(log, "save_finish".into());
}

// 004a4ae0: debris copy: cast failure returns; clear, base copy, then
// for each source node with data, add (percentage, modelPath, flags).
pub fn copy_debris(cast_ok: bool, nodes: &[Option<(u8, &str, u8)>], log: &mut SeamLog) {
    if !cast_ok {
        return;
    }
    note(log, "clear_data18".into());
    note(log, "copy_form_data".into());
    for node in nodes {
        if let Some((pct, path, flags)) = node {
            note(log, format!("add_data({pct},{path},{flags})"));
        }
    }
}

// 004bbea0: weapon ResetDefaults: zero the whole data block, then the
// canon default assignments in order, the critical block, the pointer
// fields, three model inits, castingType=2 and soundLevel=1.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct WeaponDefaults {
    pub ammo_use: i32,
    pub action_points: f32,
    pub minimum_spread: f32,
    pub body_part_chance: f32,
    pub unknown_float: f32,
    pub base_vats_chance: i32,
    pub reload_animation: i32,
    pub attack_animation: i32,
    pub grip_animation: i32,
    pub projectile: u32,
    pub projectile_count: i32,
    pub minimum_range: f32,
    pub maximum_range: f32,
    pub hit_behavior: i32,
    pub left_rumble: f32,
    pub right_rumble: f32,
    pub rumble_duration: f32,
    pub damage_to_weapon_multiplier: f32,
    pub shots_per_second: f32,
    pub skill: i32,
    pub limb_damage_multiplier: f32,
    pub sight_usage: f32,
    pub resistance: i32,
    pub minimum_semi_auto_delay: f32,
    pub maximum_semi_auto_delay: f32,
    pub critical_damage: i32,
    pub critical_chance_multiplier: f32,
    pub critical_effect_on_death: bool,
    pub critical_effect: u32,
    pub effect_shader: u32,
    pub sounds: [u32; 8],
    pub impact_data_set: u32,
    pub first_person_object: u32,
    pub casting_type: i32,
    pub sound_level: i32,
}

pub fn reset_weapon_defaults(log: &mut SeamLog) -> WeaponDefaults {
    note(log, "memset_data_0".into());
    let mut d = WeaponDefaults::default();
    d.ammo_use = 1;
    d.action_points = 5.0;
    d.minimum_spread = 0.0;
    d.body_part_chance = 10.0;
    d.unknown_float = 1.0;
    d.base_vats_chance = 5;
    d.reload_animation = 0;
    d.attack_animation = 255;
    d.grip_animation = 255;
    d.projectile = 0;
    d.projectile_count = 1;
    d.minimum_range = 500.0;
    d.maximum_range = 2000.0;
    d.hit_behavior = 0;
    d.left_rumble = 0.0;
    d.right_rumble = 0.5;
    d.rumble_duration = 1.0;
    d.damage_to_weapon_multiplier = 0.33;
    d.shots_per_second = 1.0;
    d.skill = 45;
    d.limb_damage_multiplier = 1.0;
    d.sight_usage = 0.0;
    d.resistance = -1;
    d.minimum_semi_auto_delay = 0.1;
    d.maximum_semi_auto_delay = 0.5;
    d.critical_damage = 0;
    d.critical_chance_multiplier = 1.0;
    d.critical_effect_on_death = true;
    d.critical_effect = 0;
    d.effect_shader = 0;
    d.sounds = [0; 8];
    d.impact_data_set = 0;
    d.first_person_object = 0;
    note(log, "model_init".into());
    note(log, "first_person_model_init".into());
    note(log, "third_person_model_init".into());
    d.casting_type = 2;
    d.sound_level = 1;
    d
}

// 004bd280: projectile node lookup: the custom node name is used only
// when flag 0x20 is set and the name is non-null and non-empty; the
// fallback name is "##ProjectileNode".
pub fn find_projectile_node(flags100: u32, custom_name: Option<&str>, found_custom: Option<u32>, found_default: Option<u32>, found_fallback: Option<u32>, log: &mut SeamLog) -> Option<u32> {
    let name = match custom_name {
        Some(n) if (flags100 & 0x20) != 0 && !n.is_empty() => n,
        _ => "ProjectileNode",
    };
    note(log, format!("find_node({name},1)"));
    let first = if name == "ProjectileNode" { found_default } else { found_custom };
    if first.is_some() {
        return first;
    }
    note(log, "find_node(##ProjectileNode,1)".into());
    found_fallback
}

// 004a3110: list copy: a null destination is created with the source's
// ownership flag; each node is either deep-copied (owned destination:
// free the copy when the add fails) or added directly.
pub fn copy_list(dst_owns: Option<bool>, src_owns: bool, items: &[u32], add_results: &[bool], log: &mut SeamLog) -> bool {
    let owns = match dst_owns {
        Some(o) => o,
        None => {
            note(log, format!("create_list({src_owns})"));
            src_owns
        }
    };
    for (i, item) in items.iter().enumerate() {
        if owns {
            note(log, format!("item_clone({item},0)"));
            let added = add_results.get(i).copied().unwrap_or(true);
            note(log, format!("dst_add(copy,0.0)={added}"));
            if !added {
                note(log, "heap_free(copy)".into());
            }
        } else {
            note(log, format!("dst_add({item},0.0)"));
        }
    }
    true
}

// 004b0a40: create object: a non-empty name uses the named constructor,
// else the plain one; a created object whose state query is false is
// wrapped by a second new object with Attach(result, true).
pub fn create_object(name_len: usize, argument: u32, created: Option<u32>, state_ok: bool, wrapper: u32, log: &mut SeamLog) -> Option<u32> {
    let result = if name_len > 0 {
        note(log, format!("create_named({argument})"));
        created
    } else {
        note(log, "create_plain(0)".into());
        created
    };
    if let Some(r) = result {
        if !state_ok {
            note(log, "create_wrapper(0)".into());
            note(log, format!("wrapper_attach({r},true)"));
            return Some(wrapper);
        }
    }
    result
}

// 004b2720: actor reset: get the process (no-create), reset it, build the
// zeroed parameter block, apply it, return true.
pub fn actor_reset(log: &mut SeamLog) -> bool {
    note(log, "get_process(false)".into());
    note(log, "process_reset".into());
    note(log, "params_zeroed".into());
    note(log, "process_apply(params)".into());
    true
}

// 004b23c0: like 004b2720 but first the name query result is forwarded
// to the global registrar with (1, 1).
pub fn actor_reset_with_name(name_token: u32, log: &mut SeamLog) -> bool {
    note(log, "query_name(this)".into());
    note(log, format!("register_name({name_token},1,1)"));
    actor_reset(log)
}

// 004b5a60: reset gated on flag 3 (set = return); five part inits; the
// packed byte check converts through the seam and resets to 0xff when
// out of [0x20, 0x2e]; the flag call runs last.
pub fn reset_record_b5a60(flag3: bool, packed_hi: &mut u8, conv_result: i32, log: &mut SeamLog) {
    if flag3 {
        return;
    }
    note(log, "part68_init(this)".into());
    note(log, "part74_init(this)".into());
    note(log, "part9c_init(this)".into());
    note(log, "part3c_init(this)".into());
    note(log, "partb4_init(this)".into());
    if *packed_hi != 0xff {
        note(log, format!("convert(2,{})", *packed_hi));
        if conv_result < 0x20 || conv_result > 0x2e {
            *packed_hi = 0xff;
        }
    }
    note(log, "call_00454240(1)".into());
}

// 004b0f60: recursive scene walk: group nodes recurse; leaf nodes fetch
// property type 2 and, when present, overwrite its vector with the
// global seam value and bump its version.
pub struct SceneNode {
    pub is_group: bool,
    pub children: Vec<SceneNode>,
    pub property: Option<([f32; 4], u32)>,
}

pub fn reset_property_vectors(node: &mut SceneNode, global_vector: [f32; 4], log: &mut SeamLog) {
    for child in node.children.iter_mut() {
        if child.is_group {
            reset_property_vectors(child, global_vector, log);
        } else if let Some((vector, version)) = &mut child.property {
            note(log, "node_property(2)".into());
            *vector = global_vector;
            *version += 1;
        }
    }
}

// 004b1580 (re-triaged from hold): phase/target update. The numeric
// constants are defined inline in the canon body as double-precision
// values (0.009999999776482582 in the unreachable path aside, 357913952,
// 1.100000023841858, 1.2000000476837158, 238609296, 1.2999999523162842,
// 6.2831854820251465, 1.7000000476837158, 0.30000001192092896,
// 2.5999999046325684, 0.4000000059604645, 0.6000000238418579); the
// lower clamp bound is -1.0. Only the two runtime globals are unknown:
// they are seam-supplied here, and agreement of their values with the
// original is NOT proven (the supplier owns that responsibility).
// Canon notes: the random-based target assignment inside the first
// branch is unreachable (it sits behind a re-test of the outer
// condition, which is always true there), so it is not implemented.
// The object is always supplied by the seam; `object_present` gates
// only the two places canon itself null-checks the object. Canon
// dereferences the object unconditionally for the vector/value writes.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct PhaseObject {
    pub value_c4: f32,
    pub counter: u32,
    pub phase: [f32; 3],
    pub vector: [f32; 3],
}

#[derive(Default, Clone)]
pub struct PhaseSeams {
    pub object_present: bool,
    /// Runtime global (float in canon), seam-supplied; value unproven.
    pub global_delta: f32,
    /// Runtime global (float in canon), seam-supplied; value unproven.
    pub global_scale: f32,
    /// Random values in consumption order.
    pub randoms: Vec<u32>,
    /// Result of the global manager-availability check.
    pub manager_check: bool,
}

fn sine_of(x: f64) -> f32 {
    ((x as f32) as f64).sin() as f32
}

pub fn update_phase_or_target(
    owner_flags: u32,
    owner_b4: f32,
    obj: &mut PhaseObject,
    target: &mut f32,
    input_value: Option<f32>,
    seams: &PhaseSeams,
    log: &mut SeamLog,
) -> bool {
    let mut result = false;
    let mut rand_iter = seams.randoms.iter();
    if owner_flags & 0x48 == 0 {
        if (owner_flags & 0x80) != 0
            || (owner_flags & 0x100) != 0
            || matches!(input_value, Some(v) if v == 0.0)
        {
            let delta = seams.global_delta;
            let mut step = 0.1f32;
            if (owner_flags & 0x100) != 0 {
                step = 0.05;
            }
            let mut value = obj.value_c4;
            if value < *target {
                value += step * delta;
            } else {
                value -= step * delta;
            }
            obj.counter += 1;
            obj.value_c4 = value;
            let difference = value - *target;
            if (difference as f64).abs() < step as f64 {
                if matches!(input_value, Some(v) if v == 0.0) {
                    result = true;
                } else if (owner_flags & 0x80) != 0 || (owner_flags & 0x100) != 0 {
                    if *target > 0.5 {
                        *target = (owner_b4 as f64 * 0.25) as f32;
                    } else {
                        *target = owner_b4;
                    }
                }
            }
        }
    } else {
        let mut delta = seams.global_delta;
        let (mut x, mut y, mut z) = (1.0f32, 0.0f32, 0.0f32);
        if seams.object_present {
            x = obj.phase[0];
            y = obj.phase[1];
            z = obj.phase[2];
        }
        if (owner_flags & 0x40) != 0 {
            delta = (delta as f64 * 0.5) as f32;
        }
        let mut next_rand = || -> f64 {
            let r = rand_iter.next().copied().unwrap_or(0);
            r as f32 as f64
        };
        x = ((next_rand() / 357913952.0 + 1.100000023841858) * delta as f64 + x as f64) as f32;
        y = ((next_rand() / 357913952.0 + 1.2000000476837158) * delta as f64 + y as f64) as f32;
        z = ((next_rand() / 238609296.0 + 1.2999999523162842) * delta as f64 + z as f64) as f32;
        const TWO_PI: f64 = 6.2831854820251465;
        if (x as f64) > TWO_PI {
            x = (x as f64 - TWO_PI) as f32;
        }
        if (y as f64) > TWO_PI {
            y = (y as f64 - TWO_PI) as f32;
        }
        if (z as f64) > TWO_PI {
            z = (z as f64 - TWO_PI) as f32;
        }
        if seams.object_present {
            obj.counter += 3;
            obj.phase = [x, y, z];
        }
        let dx = x as f64 + 1.7000000476837158;
        let sx = sine_of(dx * 2.0);
        let dy = y as f64 + 0.5;
        let sy = sine_of(dy * 1.7000000476837158);
        let dz = z as f64 + 0.30000001192092896;
        let sz = sine_of(dz * 2.5999999046325684);
        let t = ((seams.global_scale * sx * sy) as f64 * 0.5) as f32;
        let amplitude = if (seams.global_scale + t) as f64 > 0.0 { t } else { 0.0 };
        obj.vector = [amplitude * sx, amplitude * sy, amplitude * sz];
        if seams.manager_check {
            note(log, "manager_notify(object)".into());
        } else {
            note(log, "object_apply_params(0)".into());
        }
        let a = sine_of(dz * 3.0);
        let b = sine_of(dy * 1.2999999523162842);
        let s2 = sine_of(dx * 1.100000023841858);
        let mut value = (((s2 + 1.0) as f64 * (((b + 1.0) as f64) * 0.5) * 0.5) / 3.0
            + a as f64 / 5.0) as f32;
        if 1.0 < value {
            value = 1.0;
        }
        if (value as f64) < -1.0 {
            value = -1.0;
        }
        value = (value as f64 * 0.5 + 0.5) as f32;
        value = ((value as f64 * 0.4000000059604645 + 0.6000000238418579) * owner_b4 as f64) as f32;
        obj.counter += 1;
        obj.value_c4 = value;
    }
    result
}
