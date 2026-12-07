//! VV-101 batch 6: constructors/destructors recovered from the canon
//! chunk tails, plus the remaining medium bodies. Same seam style.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004a0da0: destructor whose body is the Cleanup() call.
pub fn destroy_via_cleanup(log: &mut SeamLog) {
    note(log, "cleanup".into());
}

// 004a31f0: destructor: drain the point list (004a3080), then delete the
// result object when present.
pub fn destroy_point_list(has_result: bool, log: &mut SeamLog) {
    note(log, "call_004a3080".into());
    if has_result {
        note(log, "delete_result".into());
    }
}

// 004a3af0: destructor whose body is the base release call.
pub fn destroy_via_base_release(log: &mut SeamLog) {
    note(log, "base_release".into());
}

// 004a9d00: destructor: base release call, then the menu-clear call.
pub fn destroy_terminal(log: &mut SeamLog) {
    note(log, "base_release".into());
    note(log, "call_004a9b30".into());
}

// 004baef0: destructor whose body is the tree-release call.
pub fn destroy_tree_object(log: &mut SeamLog) {
    note(log, "release_tree".into());
}

// 004bf2a0: weapon destructor: body is the 004bd400 buffer destroy.
pub fn destroy_weapon(log: &mut SeamLog) {
    note(log, "call_004bd400".into());
}

// Empty-body rows recovered from chunk tails:
// 004a53f0, 004a5c10, 004ab430, 004af730, 004b3e60, 004b4400, 004b79e0.
pub fn destroy_noop_a53f0() {}
pub fn destroy_noop_a5c10() {}
pub fn destroy_noop_ab430() {}
pub fn destroy_noop_af730() {}
pub fn destroy_noop_b3e60() {}
pub fn destroy_noop_b4400() {}
pub fn destroy_noop_b79e0() {}

// 004b33d0: destructor body: if the child pointer is set, unlink it
// through the child call with `this`.
pub fn destroy_with_child(child_present: bool, log: &mut SeamLog) {
    if child_present {
        note(log, "child_unlink(this)".into());
    }
}

// 004a1c20: entry-point manager constructor: store the flag; when set
// and the global counter is zero, walk both 16-entry tables in steps of
// 2, clearing each occupied slot and calling Slot0(1) on it; then
// increment the counter (only inside the flag branch).
pub fn construct_entry_manager(
    flag: bool,
    flag_out: &mut bool,
    counter: &mut u32,
    table_a: &mut [Option<u32>; 16],
    table_b: &mut [Option<u32>; 16],
    log: &mut SeamLog,
) {
    *flag_out = flag;
    if flag {
        if *counter == 0 {
            for i in (0..16).step_by(2) {
                if let Some(obj) = table_a[i].take() {
                    note(log, format!("table_a[{i}]_slot0(1) obj={obj}"));
                }
                if let Some(obj) = table_b[i].take() {
                    note(log, format!("table_b[{i}]_slot0(1) obj={obj}"));
                }
            }
        }
        *counter += 1;
    }
}

// 004a55a0: explosion constructor: Reset the settings, formType = 0x51,
// field70 = 0, Reset the settings AGAIN, castingType = 2.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct ExplosionSettings {
    pub force: f32,
    pub damage: f32,
    pub radius: f32,
    pub light: u32,
    pub sound: u32,
    pub impact: u32,
    pub image_radius: f32,
    pub flags90: u32,
    pub unk94: u32,
    pub radiation_level: f32,
    pub radiation_time: f32,
    pub radiation_radius: f32,
    pub sound_level: u32,
}

impl ExplosionSettings {
    pub fn reset(&mut self) {
        self.force = 0.0;
        self.damage = 0.0;
        self.sound_level = 1;
        self.radius = 0.0;
        self.light = 0;
        self.radiation_level = 0.0;
        self.sound = 0;
        self.radiation_time = 0.0;
        self.impact = 0;
        self.radiation_radius = 0.0;
        self.flags90 = 0;
        self.image_radius = 0.0;
        self.unk94 = 0;
    }
}

pub fn construct_explosion(settings: &mut ExplosionSettings, form_type: &mut u8, field70: &mut u32, casting_type: &mut u32, log: &mut SeamLog) {
    settings.reset();
    note(log, "settings_reset".into());
    *form_type = 0x51;
    *field70 = 0;
    settings.reset();
    note(log, "settings_reset".into());
    *casting_type = 2;
}

// 004a7160: projectile constructor: formType = 0x33, then the
// data-initialisation call (004a6330).
pub fn construct_projectile(form_type: &mut u8, log: &mut SeamLog) {
    *form_type = 0x33;
    note(log, "call_004a6330".into());
}

// 004a8ea0: menu-item constructor: flag call with 0 on the sub-record,
// its reset call, sub byte at +0x28 = 0, then fields 0x6c, 0x70, 0x74 = 0.
pub fn construct_menu_item(sub28: &mut u8, field6c: &mut u32, field70: &mut u32, field74: &mut u8, log: &mut SeamLog) {
    note(log, "sub10_call_00454240(0)".into());
    note(log, "sub10_reset".into());
    *sub28 = 0;
    *field6c = 0;
    *field70 = 0;
    *field74 = 0;
}

// 004ad290: flora constructor: typeID = 0x26, flag call with true.
pub fn construct_flora(type_id: &mut u8, log: &mut SeamLog) {
    *type_id = 0x26;
    note(log, "call_00454240(true)".into());
}

// 004afa90: leveled-spell constructor: typeID = 0x4c, flag call true.
pub fn construct_lev_spell(type_id: &mut u8, log: &mut SeamLog) {
    *type_id = 0x4c;
    note(log, "set_form_flag(true)".into());
}

// 004b1f20: light constructor: diffuse is initialised to (0,0,0) by the
// member-init list; body: sound = 0, type = 0x1e, data zeroed,
// fade = 1.0, data.fov = 90.0.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct LightData {
    pub duration: u32,
    pub radius: u32,
    pub color: u32,
    pub flags: u32,
    pub falloff: f32,
    pub fov: f32,
}

pub fn construct_light(data: &mut LightData, fade: &mut f32, sound: &mut u32, type_id: &mut u8) -> [f32; 3] {
    let diffuse = [0.0f32; 3];
    *sound = 0;
    *type_id = 0x1e;
    *data = LightData::default();
    *fade = 1.0;
    data.fov = 90.0;
    diffuse
}

// 004b3f30: activator constructor: formType = 0x15, the four sound /
// template pointers zeroed in order, flag call with 1.
pub fn construct_activator(form_type: &mut u8, ptrs: &mut [u32; 4], log: &mut SeamLog) {
    *form_type = 0x15;
    *ptrs = [0; 4];
    note(log, "call_00454240(1)".into());
}

// 004b6440: book constructor: formType = 0x19, data zeroed,
// castingType = 0, data.teachesSkill = -1.
pub fn construct_book(form_type: &mut u8, data: &mut (u8, i8), casting_type: &mut u32) {
    *form_type = 0x19;
    *data = (0, 0);
    *casting_type = 0;
    data.1 = -1;
}

// 004b9fa0: misc-object constructor: formType = 0x1f, flag call true.
pub fn construct_misc(form_type: &mut u8, log: &mut SeamLog) {
    *form_type = 0x1f;
    note(log, "call_00454240(true)".into());
}

// 004bf540: weapon constructor: formType = 0x28, then the defaults call
// (004bbea0).
pub fn construct_weapon(form_type: &mut u8, log: &mut SeamLog) {
    *form_type = 0x28;
    note(log, "call_004bbea0".into());
}

// 004b2ce0: bounds constructor: field1c = 0, field20 = 0, field18 = 0 in
// this order, the vtable pointer seat (seam token), then min and max
// from the zero-point seam.
pub fn construct_bounds(fields: &mut [u32; 3], vptr: &mut u32, vptr_token: u32, min: &mut [f32; 2], max: &mut [f32; 2]) {
    fields[0] = 0; // +0x1c
    fields[1] = 0; // +0x20
    fields[2] = 0; // +0x18
    *vptr = vptr_token;
    *min = [0.0; 2];
    *max = [0.0; 2];
}

// 004b5eb0: copy: cast seam; on success the base copy is called with the
// ORIGINAL argument, then field 0xc0 is copied from the cast result.
pub fn copy_form_c0(dst_c0: &mut u32, cast: Option<u32>, log: &mut SeamLog) {
    if let Some(v) = cast {
        note(log, "copy_base(other)".into());
        *dst_c0 = v;
    }
}

// 004b4d10: armor editor init (eight parts), gated like 004b4480.
pub fn init_armor_full(flag3: bool, biped_zero: bool, name: &str, log: &mut SeamLog) {
    if !flag3 {
        if biped_zero {
            note(log, format!("warn(MASTERFILE: Armor '{name}' needs to have biped slots selected in the editor.)"));
        }
        note(log, "part3c_init(this)".into());
        note(log, "part48_init(this)".into());
        note(log, "part14c_init(this)".into());
        note(log, "part70_init(this)".into());
        note(log, "part15c_init(this)".into());
        note(log, "part164_init(this)".into());
        note(log, "part16c_init(this)".into());
        note(log, "call_00454240(1)".into());
    }
}

// 004a3f70: save like 004b9ca0 but with the extra call and two
// conditional tags (MANR 0x4d414e52, MANC 0x4d414e43) before a second
// finish call.
pub fn save_record_a3f70(linked_a8: Option<u32>, linked_ac: Option<u32>, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub5c_save(0x4e4f4349)".into());
    note(log, "sub8c_save(0x4f43494d)".into());
    note(log, "sub68_init".into());
    note(log, "sub84_init".into());
    note(log, "call_00455860".into());
    if let Some(v) = linked_a8 {
        note(log, format!("save_tag(0x4d414e52,{v})"));
    }
    if let Some(v) = linked_ac {
        note(log, format!("save_tag(0x4d414e43,{v})"));
    }
    note(log, "save_finish".into());
}

// 004a7920: save: parts 30/3c/5c/68, conditional SNAM (0x53) and SNAV
// (0x56) tags, finish.
pub fn save_record_a7920(linked74: Option<u32>, linked88: Option<u32>, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    note(log, "sub5c_init".into());
    note(log, "sub68_init".into());
    if let Some(v) = linked74 {
        note(log, format!("save_tag(0x4d414e53,{v})"));
    }
    if let Some(v) = linked88 {
        note(log, format!("save_tag(0x4d414e56,{v})"));
    }
    note(log, "save_finish".into());
}

// 004b4da0: save returning nothing: nine part inits, the extra call, the
// u16 swap-write-swap of the 4-byte field at +0x178, finish.
pub fn save_record_b4da0(big_endian: bool, half178: &mut u16, log: &mut SeamLog) {
    note(log, "save_begin".into());
    for p in ["sub30_init", "sub3c_init", "sub48_init", "sub70_init", "sub14c_init", "sub15c_init", "sub164_init", "sub154_init", "sub16c_init"] {
        note(log, p.into());
    }
    note(log, "call_00455860".into());
    if big_endian {
        *half178 = half178.swap_bytes();
    }
    note(log, "save_tag_data(0x4d414e44,178,4)".into());
    if big_endian {
        *half178 = half178.swap_bytes();
    }
    note(log, "save_finish".into());
}

// 004b5e20: save: ten part inits, a 2-byte raw write at +0xc0, finish.
pub fn save_record_b5e20(log: &mut SeamLog) {
    note(log, "save_begin".into());
    for p in ["sub30_init", "sub3c_save(0x4c444f4d,0x54444f4d,0x53444f4d)", "sub5c_save(0x4e4f4349)", "suba4_save(0x4f43494d)", "sub68_init", "sub74_init", "sub94_init", "sub9c_init", "subb4_init"] {
        note(log, p.into());
    }
    note(log, "write_raw(this+0xc0,2)".into());
    note(log, "save_finish".into());
}

// 004a8ce0: string assign: the source length is its stored length, or
// strlen when the stored length is 0xffff. Fits: copy (or free when 0).
// Grows: allocate, copy, free the old buffer, set max length.
pub struct SeamString {
    pub data: Vec<u8>,
    pub len: u16,
    pub cap: u16,
}

pub fn assign_string(dst: &mut SeamString, src_data: &[u8], src_len: u16, log: &mut SeamLog) -> bool {
    let n: u32 = if src_len == 0xffff {
        src_data.iter().position(|&c| c == 0).unwrap_or(src_data.len()) as u32
    } else {
        src_len as u32
    };
    if n <= dst.cap as u32 {
        if n > 0 {
            note(log, format!("memcpy(data,src,{})", n + 1));
            dst.data = src_data[..=(n as usize)].to_vec();
        } else {
            if !dst.data.is_empty() {
                note(log, "heap_free(data)".into());
            }
            dst.data = Vec::new();
            dst.cap = 0;
        }
    } else {
        let old_nonempty = !dst.data.is_empty();
        note(log, format!("heap_alloc({})", n + 1));
        dst.data = src_data[..=(n as usize)].to_vec();
        if old_nonempty {
            note(log, "heap_free(old)".into());
        }
        dst.cap = n as u16;
        note(log, format!("set_max_length({n})"));
    }
    dst.len = n as u16;
    note(log, format!("set_length({n})"));
    n != 0
}

// 004b2510: form eligibility by type: the global-pointer identity sets
// are seam inputs; the final fallthrough is the reserved-id query.
pub fn form_is_eligible(
    type_id: u8,
    form: u32,
    type1c_global: u32,
    type20_globals: &[u32; 12],
    model_name: &str,
    has_extra: bool,
    reserved: bool,
) -> bool {
    if form == 0 {
        return false;
    }
    match type_id {
        0x1c => {
            if type1c_global == form {
                return true;
            }
        }
        4 | 0x30 => return true,
        0x20 => {
            if type20_globals.contains(&form) {
                return true;
            }
        }
        0x15 => {
            if model_name != "EditorMarker.NIF" {
                return true;
            }
        }
        0x1e => {
            if !has_extra {
                return true;
            }
        }
        _ => {}
    }
    reserved
}

// 004b0fe0: recursive search: for each child in order, recurse into
// node children; for leaf children walk the RTTI base chain looking for
// the target type token; return the first matching child id.
pub struct SearchNode {
    pub id: u32,
    pub is_node: bool,
    pub children: Vec<SearchNode>,
    pub rtti_chain: Vec<u32>,
}

pub fn find_first_of_type(node: &SearchNode, target_rtti: u32) -> Option<u32> {
    for child in &node.children {
        if child.is_node {
            if let Some(r) = find_first_of_type(child, target_rtti) {
                return Some(r);
            }
        } else {
            for rtti in &child.rtti_chain {
                if *rtti == target_rtti {
                    return Some(child.id);
                }
            }
        }
    }
    None
}

// 004bcca0: state-to-rank switch: states 0-2 -> 2; 3-9 -> a nested
// comparison chain (1, or 0 when both global thresholds are exceeded);
// 10 -> 3; 11-12 -> 4; anything else warns and returns 2.
pub fn state_rank(state: i32, sub: Option<(f32, f64)>, threshold_a: f32, threshold_b: f64, log: &mut SeamLog) -> i32 {
    match state {
        0 | 1 | 2 => 2,
        3 | 4 | 5 | 6 | 7 | 8 | 9 => {
            if let Some((v78, vaf)) = sub {
                if v78 > threshold_a {
                    if vaf > threshold_b {
                        return 0;
                    }
                }
            }
            1
        }
        10 => 3,
        11 | 12 => 4,
        _ => {
            note(log, format!("warn_bad_state({state})"));
            2
        }
    }
}

// 004baa00: weapon quad geometry: positions from the (possibly
// defaulted) size, the fixed NBT table, UVs, white colors and the index
// list — all canon constants.
pub fn build_weapon_quad(dimensions: [f32; 2], along_z: bool) -> ([[f32; 3]; 4], [[f32; 3]; 12], [[f32; 2]; 4], [[f32; 4]; 4], [u16; 6]) {
    let mut size = dimensions;
    if size[1] <= 0.0 {
        size[1] = 1400.0;
    }
    size[0] = size[1] * 0.5;
    let mut positions = [[0.0f32; 3]; 4];
    positions[0] = [-size[0], 0.0, 0.0];
    positions[3] = [size[0], 0.0, 0.0];
    if along_z {
        positions[1] = [-size[0], 0.0, size[1]];
        positions[2] = [size[0], 0.0, size[1]];
    } else {
        positions[1] = [-size[0], size[1], 0.0];
        positions[2] = [size[0], size[1], 0.0];
    }
    let mut nbt = [[0.0f32; 3]; 12];
    for i in 0..4 {
        nbt[i] = [0.0, 1.0, 0.0];
    }
    for i in 4..8 {
        nbt[i] = [0.0, 0.0, -1.0];
    }
    for i in 8..12 {
        nbt[i] = [1.0, 0.0, 0.0];
    }
    let uv = [[1.0f32, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];
    let colors = [[1.0f32, 1.0, 1.0, 0.0]; 4];
    let indices = [0u16, 2, 1, 0, 3, 2];
    (positions, nbt, uv, colors, indices)
}

// 004bdd70: weapon copy: base copy, part copies and field copies in
// canon order (note 1e8 is copied before 1e4).
#[derive(Clone, PartialEq, Debug)]
pub struct WeaponCopyState {
    pub chunk: [u8; 0x88],
    pub chunk_tail: [u32; 4],
    pub fields: [u32; 11],
    pub flag04: u32,
}

pub fn copy_weapon(dst: &mut WeaponCopyState, src: &WeaponCopyState, src_text: &str, dst_text: &mut String, cast_ok: bool, log: &mut SeamLog) {
    if !cast_ok {
        return;
    }
    note(log, "base_copy".into());
    note(log, "part18c_copy".into());
    note(log, format!("text200_set({src_text},0)"));
    *dst_text = src_text.to_string();
    note(log, "part1bc_copy".into());
    note(log, "part1a4_copy".into());
    dst.fields = src.fields;
    note(log, "memcpy(chunk0f4,0x88)".into());
    dst.chunk = src.chunk;
    dst.chunk_tail = src.chunk_tail;
    dst.flag04 = src.flag04;
}

impl Default for WeaponCopyState {
    fn default() -> Self {
        WeaponCopyState { chunk: [0; 0x88], chunk_tail: [0; 4], fields: [0; 11], flag04: 0 }
    }
}
