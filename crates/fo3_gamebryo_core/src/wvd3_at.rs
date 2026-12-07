// WV-D3 continuation: four routines (0x007882f0, 0x00727dd0,
// 0x00787470, 0x0072a7e0).

use crate::wvd_model::{seam_call, Obj, Seam};

/// Held-object replacement.
pub const LOG_MESSAGE: u32 = 0x0088_7da0;
pub const RELEASE_SINK: u32 = 0x0086_ba60;
pub const HOLDER_UPDATE: u32 = 0x0078_6560;
/// Camera shake.
pub const CHECK_ENABLED: u32 = 0x0061_9160;
pub const INPUT_RUMBLE: u32 = 0x006e_4eb0;
pub const RUMBLE_PLAY: u32 = 0x00be_9c50;
/// Visibility decision.
pub const POS_INIT: u32 = 0x004a_22a0;
pub const NODE_TEST: u32 = 0x004a_2a70;
pub const GET_SINGLETON: u32 = 0x004e_8880;
pub const SINGLETON_TEST: u32 = 0x0050_1130;
pub const HIDE_CALL: u32 = 0x0078_3280;
pub const SHOW_CALL: u32 = 0x0076_be20;
/// Wobble table init.
pub const FILE_EXISTS: u32 = 0x00bc_7d50;
pub const MESH_LOAD: u32 = 0x0042_9eb0;
pub const HEAP_ALLOC2: u32 = 0x0086_b930;
pub const INTERN_TEXT: u32 = 0x0082_42a0;
pub const MESH_SET_NAME: u32 = 0x0082_45d0;
pub const INTERN_RELEASE: u32 = 0xFFFF_0110;

/// 0x007882f0 - replace the held object (word at +0x1B0): when
/// the current object exists: when the replacement is non-null,
/// log the warning message (0x00887da0 with the message id); then
/// release the current object through the global sink
/// (0x0086ba60). Only then store the replacement. Finally, when
/// the settings block's byte at +0x51 or its byte at +0x52 is
/// non-zero (short-circuit), run the update (0x00786560).
pub fn und_7882f0(
    seam: Seam,
    this: &mut Obj,
    sink: &mut Obj,
    settings: &Obj,
    held_objs: &mut [Obj],
    replacement: i64,
    message_id: i64,
) {
    let current = this.word(0x1B0) as i64;
    if current != 0 {
        if replacement != 0 {
            seam_call(seam, LOG_MESSAGE, sink, &[message_id]);
        }
        seam_call(seam, RELEASE_SINK, sink, &[current]);
        let _ = held_objs;
    }
    this.set_word(0x1B0, replacement as u32);
    if settings.byte(0x51) != 0 || settings.byte(0x52) != 0 {
        seam_call(seam, HOLDER_UPDATE, this, &[]);
    }
}

/// 0x00727dd0 - camera shake: when the global flag is clear or
/// the strength is not positive, return. The distance is the
/// length of (camera position - source). inner = setting1 *
/// strength; falloff = setting2 * strength; inner is clamped up
/// to setting3. When the distance is not below inner + falloff,
/// return. When the distance exceeds inner, the strength scales
/// by (1 - (distance - inner) / falloff). The strength clamps to
/// 1.0 above, and to the resolved minimum setting below. The
/// globals block then stores the strength (float at +0x34c) and
/// setting5 (float at +0x350). When the enabled check
/// (0x00619160) fails: get the rumble device (0x006e4eb0) and
/// play (0x00be9c50) with power = setting6 * strength on both
/// channels and duration (int)(stored duration * 1000.0 *
/// setting7). The camera position, the settings values and the
/// resolved minimum are premises.
#[allow(clippy::too_many_arguments)]
pub fn und_727dd0(
    seam: Seam,
    globals: &mut Obj,
    input: &mut Obj,
    rumble: &mut Obj,
    flag_set: bool,
    strength_in: f32,
    source: [f32; 3],
    camera: [f32; 3],
    settings: [f32; 7],
    resolved_min: f32,
) {
    if !flag_set || !(strength_in > 0.0) {
        return;
    }
    let d = [
        camera[0] - source[0],
        camera[1] - source[1],
        camera[2] - source[2],
    ];
    let distance = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let mut strength = strength_in;
    let mut inner = settings[0] * strength;
    let falloff = settings[1] * strength;
    if inner < settings[2] {
        inner = settings[2];
    }
    if !(distance < inner + falloff) {
        return;
    }
    if distance > inner {
        strength *= 1.0 - (distance - inner) / falloff;
    }
    if strength > 1.0 {
        strength = 1.0;
    } else if strength < settings[3] {
        strength = resolved_min;
    }
    globals.set_f32(0x34c, strength);
    globals.set_f32(0x350, settings[4]);
    if seam_call(seam, CHECK_ENABLED, globals, &[]) == 0 {
        seam_call(seam, INPUT_RUMBLE, input, &[]);
        let power = settings[5] * globals.f32_at(0x34c);
        let duration = (globals.f32_at(0x350) * 1000.0 * settings[6]) as i64;
        seam_call(
            seam,
            RUMBLE_PLAY,
            rumble,
            &[
                power.to_bits() as i64,
                power.to_bits() as i64,
                duration,
                0,
                0,
                0,
                0,
            ],
        );
    }
}

/// 0x00787470 - visibility decision: returns early when the
/// global byte is zero or the settings bytes at +0x51 / +0x52
/// are non-zero. Found starts as the byte at +0x6e8. When the
/// array pointer (word at +0x6fc) exists instead: build the
/// position from the word at +0x2c (0x004a22a0); walk the array
/// (premise items, count = its u16 at +0x0a): skip items whose
/// flags word (+0x08) has bit 5; walk the item's node list (head
/// word at +0x1c; nodes item +0x00 / next index+1 at +0x04, the
/// walk continuing while a node has an item or a next) testing
/// each item (0x004a2a70) until one passes. Without the array:
/// the singleton (0x004e8880) missing or failing its test
/// (0x00501130) means found. Finally: not found calls the hide
/// routine (0x00783280 with 0); found calls the show routine
/// (0x0076be20).
#[allow(clippy::too_many_arguments)]
pub fn und_787470(
    seam: Seam,
    this: &mut Obj,
    settings: &Obj,
    global_byte_set: bool,
    array: Option<&Obj>,
    items: &[Obj],
    item_array: &[i64],
    nodes: &[Obj],
    node_objs: &mut [Obj],
    singleton: &mut Obj,
) {
    if !global_byte_set {
        return;
    }
    if settings.byte(0x51) != 0 || settings.byte(0x52) != 0 {
        return;
    }
    let mut found = this.byte(0x6e8) != 0;
    if !found {
        if let Some(arr) = array {
            let mut pos = Obj::new(None);
            seam_call(seam, POS_INIT, &mut pos, &[this.word(0x2c) as i64]);
            let count = arr.u16_at(0x0a) as i64;
            let mut i = 0i64;
            while i < count {
                let item_id = item_array[i as usize];
                i += 1;
                let item = &items[(item_id - 1) as usize];
                if (item.word(0x08) >> 5) & 1 != 0 {
                    continue;
                }
                let mut idx = item.word(0x1c) as i64;
                while !found && idx != 0 {
                    let node = &nodes[(idx - 1) as usize];
                    let n_item = node.word(0x00) as i64;
                    let n_next = node.word(0x04) as i64;
                    if n_next == 0 && n_item == 0 {
                        break;
                    }
                    if n_item != 0
                        && seam_call(seam, NODE_TEST, &mut node_objs[(n_item - 1) as usize], &[0]) != 0
                    {
                        found = true;
                    }
                    idx = n_next;
                }
                if found {
                    break;
                }
            }
        } else {
            let r = seam_call(seam, GET_SINGLETON, this, &[]);
            if r == 0 || seam_call(seam, SINGLETON_TEST, singleton, &[]) == 0 {
                found = true;
            }
        }
    }
    if !found {
        seam_call(seam, HIDE_CALL, this, &[0]);
    } else {
        seam_call(seam, SHOW_CALL, this, &[]);
    }
}

/// State for 0x0072a7e0: the two twelve-entry tables and the
/// ready flag.
pub struct WobbleTables {
    pub meshes: [i64; 12],
    pub names: [i64; 12],
    pub ready: bool,
}

/// 0x0072a7e0 - initialise the twelve wobble entries: clear both
/// tables and the ready flag. For each i: build the path
/// (premise: the format applied to the base name and, for i > 0,
/// the name table entry). When the file object exists and the
/// existence check (0x00bc7d50 with (path, 0, 6, 1)) passes: load
/// the mesh (0x00429eb0 with (path, 0, 1, 0, 0, 0)); allocate
/// strlen(mesh name) + 1 bytes (0x0086b930) as the name copy slot
/// (the copy itself is a byte copy of the premise name); intern
/// the path (0x008242a0) and set it as the mesh's name
/// (0x008245d0); the temporary string's destructor releases it
/// (modelled) unless it is the empty-string sentinel. At the
/// end, set the ready flag.
pub fn und_72a7e0(
    seam: Seam,
    tables: &mut WobbleTables,
    loader: &mut Obj,
    heap: &mut Obj,
    mut file_obj: Option<&mut Obj>,
    meshes: &mut [Obj],
    path_for: &dyn Fn(usize) -> String,
    mesh_name: &dyn Fn(i64) -> String,
    sentinel: i64,
) {
    tables.meshes = [0; 12];
    tables.names = [0; 12];
    tables.ready = false;
    for i in 0..12usize {
        let path = path_for(i);
        let path_id = path.len() as i64;
        let exists = match file_obj.as_deref_mut() {
            Some(fo) => seam_call(seam, FILE_EXISTS, fo, &[path_id, 0, 6, 1]) != 0,
            None => false,
        };
        if exists {
            let mesh = seam_call(seam, MESH_LOAD, loader, &[path_id, 0, 1, 0, 0, 0]);
            tables.meshes[i] = mesh;
            let size = mesh_name(mesh).len() as i64 + 1;
            tables.names[i] = seam_call(seam, HEAP_ALLOC2, heap, &[size]);
            let interned = seam_call(seam, INTERN_TEXT, loader, &[path_id]);
            if mesh != 0 {
                seam_call(seam, MESH_SET_NAME, &mut meshes[(mesh - 1) as usize], &[interned]);
            }
            if interned != sentinel {
                seam_call(seam, INTERN_RELEASE, heap, &[interned]);
            }
        }
    }
    tables.ready = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shake_out_of_range() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut globals = Obj::new(None);
        let mut input = Obj::new(None);
        let mut rumble = Obj::new(None);
        und_727dd0(&mut seam,
            &mut globals,
            &mut input,
            &mut rumble,
            true,
            1.0,
            [100.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0, 2.0, 1.0, 1.0],
            0.0,
        );
        assert_eq!(globals.word(0x34c), 0);
    }
}
