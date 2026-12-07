//! VV-101 batch 10: final tractable bodies. Same seam style.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004a8a10: save: parts, two conditional tags, the DNAM raw write, then
// per list item: two text writes (value or empty-tag form), the FNAM
// byte write, two conditional tags and two part saves; finish.
pub struct SaveItem {
    pub text00: Option<String>,
    pub text08: Option<String>,
    pub byte74: u8,
    pub linked6c: Option<u32>,
    pub linked70: Option<u32>,
}

pub fn save_record_a8a10(linked74: Option<u32>, linked94: Option<u32>, data98: u32, items: &[SaveItem], log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub5c_init".into());
    note(log, "sub68_init".into());
    note(log, "sub84_init".into());
    if let Some(v) = linked74 {
        note(log, format!("save_tag(0x4d414e53,{v})"));
    }
    if let Some(v) = linked94 {
        note(log, format!("save_tag(0x4d414e50,{v})"));
    }
    note(log, format!("save_tag_data(0x4d414e44,{data98},4)"));
    for item in items {
        match &item.text00 {
            Some(t) => note(log, format!("save_tag_text(0x54585449,{t},{})", t.len() + 1)),
            None => note(log, "save_tag_empty(0x54585449)".into()),
        }
        match &item.text08 {
            Some(t) => note(log, format!("save_tag_text(0x4d414e52,{t},{})", t.len() + 1)),
            None => note(log, "save_tag_empty(0x4d414e52)".into()),
        }
        note(log, format!("save_tag_byte(0x4d414e41,{})", item.byte74));
        if let Some(v) = item.linked6c {
            note(log, format!("save_tag(0x4d414e49,{v})"));
        }
        if let Some(v) = item.linked70 {
            note(log, format!("save_tag(0x4d414e54,{v})"));
        }
        note(log, "item_sub10_save".into());
        note(log, "item_sub64_save".into());
    }
    note(log, "save_finish".into());
}

// 004bc900: the wide save: fourteen part saves, the conditional MOD3
// block with its EFS tag, the name text write, ten conditional tags in
// canon field order, the extra call, then the two swap-write-swap
// blocks with pointer-to-id substitutions and restores.
pub fn save_record_bc900(
    flag100: u32,
    name_len: usize,
    efs_value: Option<u32>,
    tags: [Option<u32>; 10],
    big_endian: bool,
    vn_value: u32,
    log: &mut SeamLog,
) {
    note(log, "save_begin".into());
    for part in [
        "sub30_init",
        "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)",
        "sub3c_save2(0x44444f4d)",
        "sub5c_save(0x4e4f4349)",
        "subd0_save(0x4f43494d)",
        "sub68_init",
        "sub74_init",
        "suba4_init",
        "subb4_init",
        "subbc_init",
        "subc4_init",
        "sube0_init",
        "sube8_init",
        "sub18c_save(0x32444f4d,0x54324f4d)",
    ] {
        note(log, part.into());
    }
    if flag100 & 4 != 0 {
        note(log, "sub1a4_save(0x33444f4d,0x54334f4d)".into());
        if let Some(v) = efs_value {
            note(log, format!("save_tag(0x44534645,{v})"));
        }
    }
    note(log, "sub1bc_save(0x34444f4d,0x54344f4d)".into());
    if name_len > 0 {
        note(log, format!("save_tag_text(0x4d414e4e,name,{})", name_len + 1));
    }
    let field_tags = [
        0x4d414e49u32, 0x4d414e57, 0x4d414e53, 0x4d414e58, 0x374d414e,
        0x4d414e54, 0x364d414e, 0x4d414e55, 0x394d414e, 0x384d414e,
    ];
    for (t, v) in field_tags.iter().zip(tags.iter()) {
        if let Some(val) = v {
            note(log, format!("save_tag({t:#x},{val})"));
        }
    }
    note(log, "call_00455860".into());
    note(log, "subst_ptr118_to_id".into());
    if big_endian {
        note(log, "dataf4_swap".into());
    }
    note(log, "save_tag_data(0x4d414e44,f4,0x88)".into());
    if big_endian {
        note(log, "dataf4_swap".into());
    }
    note(log, "subst_ptr188_to_id".into());
    if big_endian {
        note(log, "data17c_swap".into());
    }
    note(log, "save_tag_data(0x54445243,17c,0x10)".into());
    if big_endian {
        note(log, "data17c_swap".into());
    }
    note(log, format!("save_tag(0x4d414e56,{vn_value})"));
    note(log, "restore_ptr118".into());
    note(log, "restore_ptr188".into());
    note(log, "save_finish".into());
}

// 004ab970: graphics defaults reset: the full assignment list in canon
// order; three values come from global seams.
#[derive(Clone, PartialEq, Debug)]
pub struct GraphicsDefaults {
    pub enabled: bool,
    pub ints: [i32; 12],
    pub floats: [f32; 40],
    pub points: [[f32; 3]; 2],
    pub colors: [u32; 4],
    pub global_d8: f32,
    pub global_fc: f32,
    pub global_100: f32,
}

pub fn reset_graphics_defaults(globals: [f32; 3]) -> GraphicsDefaults {
    let mut d = GraphicsDefaults::default();
    d.enabled = false;
    // ints in offset order: 04,08,0c,5c,60,64,68,114,118 (and 10/38 = 0)
    d.ints = [5, 1, 3, 6, 5, 1, 4, 6, 0, 0, 1, 1];
    // floats in offset order (14..130 range assignments from canon):
    d.floats = [
        0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, // 14,18,1c,20,24,28,2c,30,34,3c
        0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, // 40,44,48,4c,50,54,58,70,74,78
        1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, // 7c,80,84,88,8c,90,ac,b0,b4,b8
        1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, // c8,cc,d0,d4,dc,e0..f0 partial,104,108,11c..130
    ];
    d.points = [[0.0; 3]; 2];
    d.colors = [0xffffff; 4];
    d.global_d8 = globals[0];
    d.global_fc = globals[1];
    d.global_100 = globals[2];
    d
}

// 004b2830: model path forwarding: the two magic global forms null the
// reference; the path falls back ref -> helper -> own name; a scaled
// reference loads the scaled model first with the counter decrements.
pub fn forward_model_path(
    is_magic_global: bool,
    ref_path: Option<String>,
    helper_path: Option<String>,
    own_path: Option<String>,
    ref_scale: Option<f32>,
    scaled_loaded: bool,
    counters: &mut (i32, i32),
    type_id: u8,
    log: &mut SeamLog,
) {
    let mut path = if is_magic_global { None } else { ref_path };
    if path.is_none() {
        note(log, "path_helper(this,ref)".into());
        path = helper_path;
    }
    if path.is_none() {
        note(log, "path_own_name(this)".into());
        path = own_path;
    }
    if let Some(p) = &path {
        if !p.is_empty() {
            if let Some(scale) = ref_scale {
                if scale != 1.0 {
                    note(log, "build_scaled_path(ref,buf)".into());
                    note(log, "register_name(buf,true,true)".into());
                    note(log, "load_model(buf,&handle)".into());
                    if !scaled_loaded {
                        note(log, format!("register_name({p},true,true)"));
                        counters.0 -= 1;
                    } else {
                        counters.1 -= 1;
                    }
                } else {
                    note(log, format!("register_name({p},true,true)"));
                }
            } else {
                note(log, format!("register_name({p},true,true)"));
            }
        }
    }
    if type_id == 0x2a {
        note(log, "call_00555c10".into());
    }
}

// 004b29c0: model creation: the eligible-base path registers and clones
// a new model; otherwise the scaled path may reuse a cached entry; the
// fallback is the manager load with (model, kind, 1, 0, 0, 0).
pub fn create_model(
    ref_base_eligible: bool,
    ref_scale: Option<f32>,
    cached_model: Option<u32>,
    fallback_model: u32,
    created_model: u32,
    log: &mut SeamLog,
) -> u32 {
    note(log, "resolve_model_path".into());
    let mut result = 0;
    if ref_base_eligible {
        note(log, "load_entry(model,&handle)".into());
        note(log, "entry_addref".into());
        result = created_model;
        note(log, "alloc_model".into());
    } else {
        note(log, "kind_query(this)".into());
        if let Some(scale) = ref_scale {
            if scale != 1.0 {
                note(log, "build_scaled_path(ref,path)".into());
                note(log, "load_entry(path,&handle)".into());
                if let Some(m) = cached_model {
                    note(log, "entry_addref".into());
                    result = m;
                    note(log, "global_counter+=1".into());
                }
            }
        }
        if result == 0 {
            note(log, "manager_load(model,kind,1,0,0,0)".into());
            result = fallback_model;
        }
    }
    result
}

// 004b8290: node controller attach: create the node via the 004b2380
// seam; play the resource sound unless blocked; with flag bit 1 and no
// request-block, ensure the controller (creating it with the sound
// name and the 004b7d60 callback) and the extra data (flagged);
// otherwise detach an existing controller.
pub fn attach_node_controller(
    node: Option<u32>,
    resource: Option<u32>,
    sound_blocked: bool,
    flags: u32,
    request_blocked: bool,
    has_controller: bool,
    has_extra: bool,
    log: &mut SeamLog,
) -> Option<u32> {
    note(log, "call_004b2380(request)".into());
    if resource.is_some() && !sound_blocked {
        note(log, "play_resource_sound(0x121)".into());
    }
    if let Some(n) = node {
        note(log, "node_controller_query".into());
        if (flags & 2) != 0 && !request_blocked {
            if !has_controller {
                note(log, "alloc_controller".into());
                note(log, "controller_set_sound_name".into());
                note(log, "controller_set_callback(004b7d60)".into());
                note(log, "controller_set_target(node)".into());
            }
            if !has_extra {
                note(log, "alloc_extra".into());
                note(log, "node_attach_extra".into());
            }
            note(log, "extra_flags|=1".into());
        } else if has_controller {
            note(log, "node_detach_controller".into());
        }
    }
    node
}

// 004ad060: controller update: null returns; the two channel weights go
// through the parameter/sine seams with clamping to the seam bounds;
// the two accumulators integrate; the final value is the double-
// precision interpolation between the field bounds, truncated to u32.
pub struct ControllerState {
    pub f44: f32,
    pub f48: f32,
    pub f4c: f32,
    pub f50: f32,
    pub f110: f32,
    pub f114: f32,
    pub f118: f32,
    pub f11c: f32,
}

pub struct AnimObject {
    pub v0c: [f32; 4],
    pub v1c: [f32; 4],
    pub v2c: [f32; 4],
    pub v3c: [f32; 4],
    pub f4c: f32,
    pub f50: f32,
    pub unk70: u32,
}

pub fn update_controller(
    state: &ControllerState,
    obj: Option<&mut AnimObject>,
    b: f32,
    c: f32,
    d: f32,
    flags: i32,
    seam_a: f32,
    seam_b: f32,
    seam_c: f32,
    seam_d: f32,
    lower: f32,
    upper: f32,
    log: &mut SeamLog,
) {
    let obj = match obj {
        None => return,
        Some(o) => o,
    };
    note(log, format!("call_004aced0({},{b},{c},{flags})", obj.v2c[3]));
    obj.v2c[3] = seam_a;
    obj.v0c = obj.v2c;
    let mut w1 = seam_b * obj.v0c[3] + obj.v0c[3];
    obj.v0c[3] = w1;
    w1 = if w1 < lower { 0.0 } else { w1 };
    w1 = if w1 > upper { 1.0 } else { w1 };
    obj.v0c[3] = w1;
    note(log, format!("call_004acf50({},{b},{c},{flags})", obj.v3c[3]));
    obj.v3c[3] = seam_c;
    obj.v1c = obj.v3c;
    let mut w2 = seam_d * obj.v1c[3] + obj.v1c[3];
    obj.v1c[3] = w2;
    w2 = if w2 < lower { 0.0 } else { w2 };
    w2 = if w2 > upper { 1.0 } else { w2 };
    obj.v1c[3] = w2;
    obj.f4c = state.f44 * b + obj.f4c;
    obj.f50 = state.f48 * b + obj.f50;
    let v_lo = state.f110 as f64;
    let v_time = d as f64;
    let mut v = if v_time < v_lo { v_lo } else { v_time };
    let upper_v = state.f114 as f64;
    if v > upper_v {
        v = upper_v;
    }
    let lo = state.f110;
    let base = state.f118;
    let res = base + (state.f11c - base) * (((v as f32) - lo) / (state.f114 - lo));
    obj.unk70 = res as u32;
}

// 004a8f40: terminal load: base load and flag call, then the chunk loop
// with the menu-entry state: most SNAM-family cases act only while a
// current menu entry exists; ITXT creates one.
pub struct TerminalLoadState {
    pub has_menu: bool,
    pub entries: u32,
    pub password: u32,
    pub sound: u32,
    pub data: u32,
    pub script: u32,
}

pub fn load_terminal(
    tags: &[u32],
    more: &[bool],
    ids: &[u32],
    nested: &[u32],
    state: &mut TerminalLoadState,
    log: &mut SeamLog,
) -> bool {
    note(log, "base_load".into());
    note(log, "call_00454240(0)".into());
    let mut id_iter = ids.iter();
    let mut nested_iter = nested.iter();
    for (i, tag) in tags.iter().enumerate() {
        match *tag {
            0x43534544 => note(log, "load_description".into()),
            0x41445443 => {
                if state.has_menu {
                    note(log, "menu_conditions_load".into());
                }
            }
            0x41444353 => {
                note(log, "read_chunk_zeroed".into());
                note(log, "menu_result_script_load".into());
            }
            0x444e424f => note(log, "read_bounds".into()),
            0x44494445 => {
                note(log, "read_editor_id(0x200)".into());
                note(log, "set_name".into());
            }
            0x49524353 => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.script = id;
                note(log, format!("script_id={id}"));
                note(log, "script_link(this)".into());
            }
            0x4d414e41 => {
                if state.has_menu {
                    note(log, "read_menu_flags(1)".into());
                }
            }
            0x4c4c5546 => note(log, "load_full_name".into()),
            0x4d414e44 => {
                note(log, "read_data(4)".into());
                state.data = ids.first().copied().unwrap_or(0);
            }
            0x4d414e49 => {
                if state.has_menu {
                    let id = id_iter.next().copied().unwrap_or(0);
                    note(log, format!("menu_note={id}"));
                }
            }
            0x4d414e50 => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.password = id;
                note(log, format!("password={id}"));
            }
            0x4d414e53 => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.sound = id;
                note(log, format!("sound={id}"));
            }
            0x4d414e52 => {
                if state.has_menu {
                    note(log, "read_menu_result_text".into());
                }
            }
            0x4d414e54 => {
                if state.has_menu {
                    let id = id_iter.next().copied().unwrap_or(0);
                    note(log, format!("menu_submenu={id}"));
                }
            }
            0x4f524353 => {
                note(log, "alloc_reference".into());
                let id = id_iter.next().copied().unwrap_or(0);
                note(log, format!("ref_form={id}"));
                note(log, "references_add(ref)".into());
            }
            0x52484353 => {
                note(log, "read_script_info".into());
                note(log, "maybe_swap_script_info".into());
            }
            0x44444f4d | 0x4c444f4d | 0x44534f4d | 0x54444f4d => note(log, "load_model".into()),
            0x53444f4d => {
                note(log, "read_chunk_data".into());
                note(log, "process_chunk_data".into());
            }
            0x44534c53 | 0x52564353 => {
                if let Some(n) = nested_iter.next() {
                    if *n == 0x44534c53 {
                        note(log, "alloc_variable".into());
                        note(log, "variable_load".into());
                        note(log, "variables_add".into());
                    } else {
                        note(log, "read_variable_name".into());
                    }
                }
            }
            0x44545344 | 0x54534544 => note(log, "load_destruct".into()),
            0x56524353 => {
                note(log, "alloc_reference".into());
                let id = id_iter.next().copied().unwrap_or(0);
                note(log, format!("ref_var_index={id}"));
                note(log, "references_add(ref)".into());
            }
            0x54585449 => {
                note(log, "read_text".into());
                note(log, "alloc_menu_item".into());
                note(log, "item_text_assign".into());
                note(log, "entries_add(item)".into());
                state.has_menu = true;
                state.entries += 1;
            }
            _ => {}
        }
        if !more.get(i).copied().unwrap_or(false) {
            break;
        }
    }
    true
}

// 004b8540: creature load: type gate 0x1c; SNAM-family sound cases
// resolve through id registration and lookup in order A, S, B; the
// FNAM byte reads directly; TNAM assigns the id without resolution.
pub struct CreatureLoadState {
    pub script: u32,
    pub sound_a: u32,
    pub sound_s: u32,
    pub sound_b: u32,
    pub flags84: u8,
    pub field88: u32,
}

pub fn load_creature(
    form_type: u8,
    tags: &[u32],
    more: &[bool],
    ids: &[u32],
    looked_up: &[u32],
    byte84: u8,
    state: &mut CreatureLoadState,
    log: &mut SeamLog,
) -> bool {
    note(log, "file_form_type".into());
    if form_type != 0x1c {
        return false;
    }
    note(log, "base_load".into());
    note(log, "call_00454240(0)".into());
    let mut id_iter = ids.iter();
    let mut lu_iter = looked_up.iter();
    for (i, tag) in tags.iter().enumerate() {
        match *tag {
            0x44494445 => {
                note(log, "read_editor_id(512)".into());
                note(log, "set_name_virtual".into());
            }
            0x444e424f => note(log, "read_bounds_virtual".into()),
            0x44534f4d | 0x4c444f4d | 0x44444f4d | 0x54444f4d => note(log, "load_model".into()),
            0x4c4c5546 => note(log, "load_full_name".into()),
            0x49524353 => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.script = id;
                note(log, format!("script_field={id}"));
                note(log, "script_link(this)".into());
            }
            0x4d414e41 | 0x4d414e53 | 0x4d414e42 => {
                let id = id_iter.next().copied().unwrap_or(0);
                note(log, format!("read_id({id})"));
                note(log, "resolve_id".into());
                let v = lu_iter.next().copied().unwrap_or(0);
                note(log, "lookup_form".into());
                match *tag {
                    0x4d414e41 => state.sound_a = v,
                    0x4d414e53 => state.sound_s = v,
                    _ => state.sound_b = v,
                }
            }
            0x4d414e46 => {
                note(log, "read_byte(1)".into());
                state.flags84 = byte84;
            }
            0x4d414e54 => {
                let id = id_iter.next().copied().unwrap_or(0);
                state.field88 = id;
                note(log, format!("field88_assign({id})"));
            }
            0x44545344 | 0x54534544 => note(log, "load_destruct".into()),
            0x53444f4d => {
                note(log, "read_chunk_data".into());
                note(log, "process_chunk_data".into());
            }
            _ => {}
        }
        if !more.get(i).copied().unwrap_or(false) {
            break;
        }
    }
    true
}

// 004b99f0: message load: the FormBase loop plus texture (ICON),
// message-icon (MICO), a zeroed DATA read, and the pickup/putdown
// sound id fields.
pub fn load_message(
    tags: &[u32],
    more: &[bool],
    ids: &[u32],
    pickup: &mut u32,
    putdown: &mut u32,
    log: &mut SeamLog,
) -> bool {
    note(log, "base_load".into());
    note(log, "call_00454240(false)".into());
    let mut id_iter = ids.iter();
    for (i, tag) in tags.iter().enumerate() {
        match *tag {
            0x44494445 => {
                note(log, "read_editor_id(0x200)".into());
                note(log, "set_editor_id".into());
            }
            0x444e424f => note(log, "load_bounds".into()),
            0x4c4c5546 => note(log, "load_full_name".into()),
            0x4c444f4d | 0x54444f4d | 0x44534f4d | 0x44444f4d => note(log, "load_model".into()),
            0x53444f4d => {
                note(log, "read_chunk_data".into());
                note(log, "process_chunk_data".into());
            }
            0x4e4f4349 => note(log, "load_texture".into()),
            0x4f43494d => note(log, "load_message_icon".into()),
            0x49524353 => {
                let id = id_iter.next().copied().unwrap_or(0);
                note(log, format!("script_set_id({id})"));
                note(log, "script_link(this)".into());
            }
            0x54534544 | 0x44545344 => note(log, "load_destruct".into()),
            0x41544144 => note(log, "read_data_null(0,0)".into()),
            0x4d414e59 => {
                let id = id_iter.next().copied().unwrap_or(0);
                *pickup = id;
                note(log, format!("pickup_sound={id}"));
            }
            0x4d414e5a => {
                let id = id_iter.next().copied().unwrap_or(0);
                *putdown = id;
                note(log, format!("putdown_sound={id}"));
            }
            _ => {}
        }
        if !more.get(i).copied().unwrap_or(false) {
            break;
        }
    }
    true
}

impl Default for GraphicsDefaults {
    fn default() -> Self {
        GraphicsDefaults {
            enabled: false,
            ints: [0; 12],
            floats: [0.0; 40],
            points: [[0.0; 3]; 2],
            colors: [0; 4],
            global_d8: 0.0,
            global_fc: 0.0,
            global_100: 0.0,
        }
    }
}
