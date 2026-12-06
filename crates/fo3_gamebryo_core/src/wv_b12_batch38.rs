//! バッチ38: VA 00776cf0（プレイヤーの読み込み）。

pub type V3 = [f32; 3];

fn le_i32(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

/// VA 00776cf0 の読み込み先状態。
pub struct PlayerLoadState {
    pub values_a: Vec<i32>,
    pub values_b: Vec<i32>,
    pub values_c: Vec<i32>,
    pub single_448: i32,
    pub bytes: [u8; 16],
    pub ints: [i32; 12],
    pub saved_point: V3,
    pub point_extra: [V3; 2],
    pub old_data: [u8; 0x68],
    pub data_block: [u8; 0x14],
    pub field_1c4: u32,
    pub id_global: u32,
    pub target: Option<u32>,
    pub id_1d0: u32,
    pub id_1d4: u32,
    pub form_region: Option<usize>,
    pub id_64c: u32,
    pub id_698: u32,
    pub stage: u32,
    pub distance: f32,
    pub topics: Vec<usize>,
    pub quest_entries: Vec<usize>,
    pub quest_items: Vec<usize>,
    pub name: Vec<u8>,
}

impl Default for PlayerLoadState {
    fn default() -> Self {
        Self {
            values_a: Vec::new(),
            values_b: Vec::new(),
            values_c: Vec::new(),
            single_448: 0,
            bytes: [0; 16],
            ints: [0; 12],
            saved_point: [0.0; 3],
            point_extra: [[0.0; 3]; 2],
            old_data: [0; 0x68],
            data_block: [0; 0x14],
            field_1c4: 0,
            id_global: 0,
            target: None,
            id_1d0: 0,
            id_1d4: 0,
            form_region: None,
            id_64c: 0,
            id_698: 0,
            stage: 0,
            distance: 0.0,
            topics: Vec::new(),
            quest_entries: Vec::new(),
            quest_items: Vec::new(),
            name: Vec::new(),
        }
    }
}

/// VA 00776cf0: プレイヤーの読み込み。版で分岐しながらスカラー群と参照群を
/// 読み、サイズ不一致を診断出力する。
#[allow(clippy::too_many_arguments)]
pub fn load_player(
    state: &mut PlayerLoadState,
    flags: u32,
    context: u32,
    version: u32,
    stream_valid: bool,
    debug_record: Option<usize>,
    mut read: impl FnMut(usize) -> Vec<u8>,
    mut read_ref: impl FnMut() -> u32,
    mut skip: impl FnMut(usize),
    mut stream_pos: impl FnMut() -> u32,
    mut report_bad_tag: impl FnMut(u32),
    mut report_mismatch: impl FnMut(i32, u32, u32),
    mut sub_load: impl FnMut(u32, u32),
    mut reset_sub: impl FnMut(usize),
    mut self_sub: impl FnMut() -> usize,
    mut convert_old: impl FnMut(&[u8; 0x68]),
    mut apply_byte: impl FnMut(u8),
    mut resolve_form: impl FnMut(u32) -> Option<usize>,
    mut cast_form: impl FnMut(u32, i32) -> Option<usize>,
    mut previous_target: Option<usize>,
    mut target_release: impl FnMut(usize),
    mut handle_active: impl FnMut() -> bool,
    mut handle_reset: impl FnMut(),
    mut apply_point_form: impl FnMut(V3, usize),
    mut map_clear: impl FnMut(),
    mut map_insert: impl FnMut(u32, u8),
    mut list_prepend: impl FnMut(usize),
    mut quest_setup: impl FnMut(usize),
    mut sub_component_load: impl FnMut(u32, u32),
    mut base_link: impl FnMut(),
    mut set_name: impl FnMut(&[u8]),
    mut default_form: impl FnMut() -> Option<usize>,
    mut apply_class: impl FnMut(usize, bool),
    mut associate: impl FnMut(usize, usize),
    region_slot: &mut Option<usize>,
    saved_point: &mut V3,
) {
    let mut scratch: u32 = 0;
    let mut base_start: u32 = 0;
    if stream_valid {
        let header = le_u32(&read(4));
        if header != 0x424c4f4b {
            report_bad_tag(0x2eba);
        }
        base_start = stream_pos();
        scratch = le_u16(&read(2)) as u32;
    }
    let wide = version >= 0x3b;
    let count_a = if wide { 0x124 / 4 } else { 0x120 / 4 };
    state.values_a = (0..count_a).map(|_| le_i32(&read(4))).collect();
    state.values_b = (0..count_a).map(|_| le_i32(&read(4))).collect();
    if version >= 0x31 || wide {
        state.values_c = (0..count_a).map(|_| le_i32(&read(4))).collect();
    }
    state.single_448 = le_i32(&read(4));
    if stream_valid {
        let current = stream_pos();
        let expect = base_start + (scratch as u16) as u32;
        if current > expect {
            report_mismatch(1, current - expect, 0x2ed2);
        } else if current < expect {
            report_mismatch(-1, expect - current, 0x2ed2);
        }
    }
    let _ = debug_record;
    sub_load(flags, context);
    let mut player_length: u32 = 0;
    let mut player_start: u32 = 0;
    if stream_valid {
        let tag = le_u32(&read(4));
        if tag != 0x424c4f4b {
            report_bad_tag(0x2ed6);
        }
        player_start = stream_pos();
        player_length = le_u16(&read(2)) as u32;
    }
    if flags & 0x10000000 != 0 {
        let s = self_sub();
        reset_sub(s);
    }
    for i in 0..4 {
        state.bytes[i] = read(1)[0];
    }
    for i in 0..4 {
        state.ints[i] = le_i32(&read(4));
    }
    for i in 4..9 {
        state.bytes[i] = read(1)[0];
    }
    state.ints[4] = le_i32(&read(4));
    state.ints[5] = le_i32(&read(4));
    state.bytes[9] = read(1)[0];
    state.ints[6] = le_i32(&read(4));
    let sp = read(12);
    *saved_point = [
        f32::from_le_bytes([sp[0], sp[1], sp[2], sp[3]]),
        f32::from_le_bytes([sp[4], sp[5], sp[6], sp[7]]),
        f32::from_le_bytes([sp[8], sp[9], sp[10], sp[11]]),
    ];
    state.saved_point = *saved_point;
    state.ints[7] = le_i32(&read(4));
    state.ints[8] = le_i32(&read(4));
    state.ints[9] = le_i32(&read(4));
    state.ints[10] = le_i32(&read(4));
    state.bytes[10] = read(1)[0];
    state.ints[11] = le_i32(&read(4));
    state.bytes[11] = read(1)[0];
    state.bytes[12] = read(1)[0];
    if version >= 0x1d {
        let _ = read(4);
    }
    if version >= 0x22 {
        state.bytes[13] = read(1)[0];
    }
    if (0x28..0x2d).contains(&version) {
        skip(1);
        let p = read(12);
        state.point_extra[0] = [
            f32::from_le_bytes([p[0], p[1], p[2], p[3]]),
            f32::from_le_bytes([p[4], p[5], p[6], p[7]]),
            f32::from_le_bytes([p[8], p[9], p[10], p[11]]),
        ];
        let p = read(12);
        state.point_extra[1] = [
            f32::from_le_bytes([p[0], p[1], p[2], p[3]]),
            f32::from_le_bytes([p[4], p[5], p[6], p[7]]),
            f32::from_le_bytes([p[8], p[9], p[10], p[11]]),
        ];
    }
    if (0x35..0x71).contains(&version) {
        skip(4);
    }
    if version >= 0x39 {
        let data = read(0x68);
        state.old_data.copy_from_slice(&data);
        convert_old(&state.old_data);
        let block = read(0x14);
        state.data_block.copy_from_slice(&block);
    }
    if version >= 0x3f {
        state.bytes[14] = read(1)[0];
    }
    if version >= 0x40 {
        let _ = read(4);
        let _ = read(4);
        let _ = read(4);
    }
    if version >= 0x49 {
        let _ = read(4);
        state.bytes[15] = read(1)[0];
    }
    if (0x4a..0x59).contains(&version) {
        skip(8);
    }
    if version == 0x59 {
        skip(4);
    }
    if version >= 0x71 {
        let _ = read(1);
        let _ = read(1);
        let _ = read(4);
        let _ = read_ref();
    }
    if version >= 0x78 {
        let b = read(1)[0];
        apply_byte(b);
    }
    if version >= 0x7a {
        state.distance = f32::from_le_bytes(read(4).try_into().unwrap());
    }
    state.field_1c4 = read_ref();
    state.id_global = read_ref();
    if let Some(prev) = previous_target {
        target_release(prev);
        if handle_active() {
            handle_reset();
        }
    }
    state.target = Some(read_ref());
    state.id_1d0 = read_ref();
    state.id_1d4 = read_ref();
    let region_ref = read_ref();
    state.form_region = cast_form(region_ref, 1);
    *region_slot = state.form_region;
    state.id_64c = read_ref();
    state.id_698 = read_ref();
    state.stage = read_ref();
    if (0x28..0x2d).contains(&version) {
        let _ = read_ref();
    }
    if version >= 0x40 {
        let _ = read_ref();
    }
    if version >= 0x42 {
        let _ = read_ref();
    }
    if version >= 0x57 {
        let _ = read_ref();
    }
    if version >= 0x60 {
        let r = read_ref();
        if let Some(form) = resolve_form(r) {
            apply_point_form(*saved_point, form);
        }
    }
    if version >= 0x63 {
        let n = le_u16(&read(2)) as u32;
        for _ in 0..n {
            let _ = read_ref();
        }
    }
    if version >= 0x6c {
        let r = read_ref();
        let related = cast_form(r, 2);
        if let (Some(region), Some(rel)) = (*region_slot, related) {
            associate(region, rel);
        }
    }
    if version >= 0x6f {
        map_clear();
        let n = le_u16(&read(2)) as u32;
        for _ in 0..n {
            let value = read_ref();
            let flag = read(1)[0];
            if value != 0 {
                map_insert(value, flag);
            }
        }
    }
    if version >= 0x73 {
        let n = le_u16(&read(2)) as u32;
        for _ in 0..n {
            let r = read_ref();
            list_prepend(r as usize);
        }
    }
    base_link();
    sub_component_load(flags, context);
    let reference = read_ref();
    if reference != 0 {
        if let Some(quest) = cast_form(reference, 3) {
            quest_setup(quest);
        }
    }
    let n = le_u16(&read(2)) as u32;
    state.topics.clear();
    for _ in 0..n {
        let r = read_ref();
        if let Some(item) = cast_form(r, 4) {
            state.topics.insert(0, item);
        }
    }
    let n = le_u16(&read(2)) as u32;
    state.quest_entries.clear();
    for _ in 0..n {
        let r = read_ref();
        let _fv = read(1)[0];
        let _st = read(1)[0];
        if let Some(quest) = cast_form(r, 3) {
            let _ = quest;
            if let Some(entry) = resolve_form(r) {
                state.quest_entries.push(entry);
            }
        }
    }
    let n = le_u16(&read(2)) as u32;
    state.quest_items.clear();
    for _ in 0..n {
        let r = read_ref();
        let _fv = le_i32(&read(4));
        if cast_form(r, 3).is_some() {
            if let Some(item) = resolve_form(r) {
                state.quest_items.push(item);
            }
        }
    }
    let name_len = read(1)[0];
    state.name = read(name_len as usize);
    let name_copy = state.name.clone();
    set_name(&name_copy);
    if version >= 0x2c {
        let r = read_ref();
        if let Some(form) = cast_form(r, 5) {
            let is_default = default_form() == Some(form);
            apply_class(form, is_default);
        }
    }
    if version >= 0x45 {
        let r = read_ref();
        if r != 0 {
            let _ = cast_form(r, 5);
        }
    }
    if stream_valid {
        let current = stream_pos();
        let expect = player_start + (player_length as u16) as u32;
        if current > expect {
            report_mismatch(1, current - expect, 0x30b5);
        } else if current < expect {
            report_mismatch(-1, expect - current, 0x30b5);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_state_defaults() {
        let s = PlayerLoadState::default();
        assert!(s.values_a.is_empty());
    }
}
