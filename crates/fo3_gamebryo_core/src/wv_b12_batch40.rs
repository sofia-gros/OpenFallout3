//! バッチ40: VA 0077fe40（バッファからの読み込み）。

pub type V3 = [f32; 3];

fn le_i32(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// VA 0077fe40 の読み込み先状態。
pub struct BufferLoadState {
    pub values_a: [i32; 73],
    pub values_b: [i32; 73],
    pub values_c: [i32; 73],
    pub single_448: i32,
    pub bytes: [u8; 24],
    pub ints: [i32; 14],
    pub point: V3,
    pub block: [i32; 5],
    pub quest: Option<usize>,
    pub class: Option<usize>,
    pub region: Option<usize>,
    pub refs: [u32; 6],
    pub topics: Vec<usize>,
    pub notes: Vec<usize>,
    pub records: u32,
    pub entries_a: Vec<(usize, u8, u8)>,
    pub perks: Vec<(Option<usize>, u8)>,
    pub entries_b: Vec<(i32, i32, usize)>,
    pub quest_log: Vec<usize>,
    pub quest_objectives: Vec<usize>,
}

impl Default for BufferLoadState {
    fn default() -> Self {
        Self {
            values_a: [0; 73],
            values_b: [0; 73],
            values_c: [0; 73],
            single_448: 0,
            bytes: [0; 24],
            ints: [0; 14],
            point: [0.0; 3],
            block: [0; 5],
            quest: None,
            class: None,
            region: None,
            refs: [0; 6],
            topics: Vec::new(),
            notes: Vec::new(),
            records: 0,
            entries_a: Vec::new(),
            perks: Vec::new(),
            entries_b: Vec::new(),
            quest_log: Vec::new(),
            quest_objectives: Vec::new(),
        }
    }
}

/// VA 0077fe40: バッファからの読み込み。スカラー群を固定順で読み、
/// 参照リスト群を件数分だけ読み込む。
#[allow(clippy::too_many_arguments)]
pub fn load_from_buffer(
    state: &mut BufferLoadState,
    version: u32,
    extended: bool,
    mut sound_stop: impl FnMut(),
    mut sound_reset: impl FnMut(),
    mut read: impl FnMut(usize) -> Vec<u8>,
    mut read_ref_id: impl FnMut() -> u32,
    mut read_form: impl FnMut() -> Option<usize>,
    mut read_count: impl FnMut() -> u32,
    mut sub_load: impl FnMut(),
    mut extended_load: impl FnMut(),
    mut changed_check: impl FnMut() -> bool,
    mut on_flag_changed: impl FnMut(),
    mut cast: impl FnMut(Option<usize>, i32) -> Option<usize>,
    mut apply_point: impl FnMut(V3, usize),
    mut associate_weather: impl FnMut(usize, usize),
    mut sub_component_load: impl FnMut(),
    mut topic_sort: impl FnMut(),
    mut record_load: impl FnMut(),
    mut post_call: impl FnMut(),
    mut quest_stage_entry: impl FnMut(usize, u8, u8) -> Option<usize>,
    mut quest_objective: impl FnMut(usize, i32) -> Option<usize>,
) {
    sound_stop();
    sound_reset();
    for i in 0..73 {
        state.values_a[i] = le_i32(&read(4));
    }
    for i in 0..73 {
        state.values_b[i] = le_i32(&read(4));
    }
    for i in 0..73 {
        state.values_c[i] = le_i32(&read(4));
    }
    state.single_448 = le_i32(&read(4));
    sub_load();
    if extended {
        extended_load();
    }
    for i in 0..8 {
        state.bytes[i] = read(1)[0];
    }
    for i in 0..4 {
        state.ints[i] = le_i32(&read(4));
    }
    for i in 8..11 {
        state.bytes[i] = read(1)[0];
    }
    state.ints[4] = le_i32(&read(4));
    state.bytes[11] = read(1)[0];
    let old_flag = state.bytes[12];
    state.bytes[12] = read(1)[0];
    if state.bytes[12] != old_flag && changed_check() {
        on_flag_changed();
    }
    state.bytes[13] = read(1)[0];
    state.ints[5] = le_i32(&read(4));
    let p = read(12);
    state.point = [
        f32::from_le_bytes([p[0], p[1], p[2], p[3]]),
        f32::from_le_bytes([p[4], p[5], p[6], p[7]]),
        f32::from_le_bytes([p[8], p[9], p[10], p[11]]),
    ];
    for i in 6..9 {
        state.ints[i] = le_i32(&read(4));
    }
    state.bytes[14] = read(1)[0];
    state.ints[9] = le_i32(&read(4));
    state.ints[10] = le_i32(&read(4));
    state.ints[11] = le_i32(&read(4));
    state.bytes[15] = read(1)[0];
    state.ints[12] = le_i32(&read(4));
    state.ints[13] = le_i32(&read(4));
    state.bytes[16] = read(1)[0];
    state.bytes[17] = read(1)[0];
    for i in 0..4 {
        state.ints[i] = le_i32(&read(4));
    }
    state.bytes[18] = read(1)[0];
    state.bytes[19] = read(1)[0];
    state.bytes[20] = read(1)[0];
    let _ = read(4);
    state.bytes[21] = read(1)[0];
    state.bytes[22] = read(1)[0];
    if version >= 0xd {
        state.bytes[23] = read(1)[0];
        let _ = read(1)[0];
    }
    if version >= 0x10 {
        let _ = read(1)[0];
    }
    if version >= 0x12 {
        let _ = read(1)[0];
    }
    if version >= 0x15 {
        let _ = read(4);
        let _ = read(4);
        for i in 0..5 {
            state.block[i] = le_i32(&read(4));
        }
    }
    sub_component_load();
    state.quest = cast(read_form(), 3);
    state.class = cast(read_form(), 5);
    let h = read_form();
    if let Some(form) = h {
        apply_point(state.point, form);
    }
    state.region = cast(read_form(), 1);
    let weather = cast(read_form(), 2);
    if let (Some(region), Some(w)) = (state.region, weather) {
        associate_weather(region, w);
    }
    state.refs[0] = read_ref_id();
    if version >= 0x12 {
        state.refs[1] = read_ref_id();
    }
    state.refs[2] = read_ref_id();
    state.refs[3] = read_ref_id();
    state.refs[4] = read_ref_id();
    state.refs[5] = read_ref_id();
    let n1 = read_count();
    state.topics.clear();
    for _ in 0..n1 {
        if let Some(f) = cast(read_form(), 4) {
            state.topics.insert(0, f);
        }
    }
    topic_sort();
    let n2 = read_count();
    state.notes.clear();
    for _ in 0..n2 {
        if let Some(f) = cast(read_form(), 6) {
            state.notes.push(f);
        }
    }
    let n3 = read_count();
    state.records = n3;
    for _ in 0..n3 {
        record_load();
    }
    post_call();
    let n4 = read_count();
    state.entries_a.clear();
    if n4 != 0 {
        for _ in 0..n4 {
            let form = read_ref_id() as usize;
            let b1 = read(1)[0];
            let b2 = read(1)[0];
            state.entries_a.insert(0, (form, b1, b2));
        }
    }
    let n5 = read_count();
    state.perks.clear();
    for _ in 0..n5 {
        let perk = cast(read_form(), 7);
        let rank = read(1)[0];
        state.perks.insert(0, (perk, rank));
    }
    // 特典リストから特典の無い項目を取り除く。
    state.perks.retain(|(perk, _)| perk.is_some());
    let n6 = read_count();
    state.entries_b.clear();
    if n6 != 0 {
        for _ in 0..n6 {
            let a = le_i32(&read(4));
            let b = le_i32(&read(4));
            let c = read_ref_id() as usize;
            state.entries_b.insert(0, (a, b, c));
        }
    }
    let n10 = read_count();
    state.quest_log.clear();
    for _ in 0..n10 {
        let quest = cast(read_form(), 3);
        let stage_idx = read(1)[0];
        let log_idx = read(1)[0];
        if let Some(q) = quest {
            if let Some(entry) = quest_stage_entry(q, stage_idx, log_idx) {
                state.quest_log.push(entry);
            }
        }
    }
    let n11 = read_count();
    state.quest_objectives.clear();
    for _ in 0..n11 {
        let quest = cast(read_form(), 3);
        let value = le_i32(&read(4));
        if let Some(q) = quest {
            if let Some(obj) = quest_objective(q, value) {
                state.quest_objectives.push(obj);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_load_defaults() {
        let s = BufferLoadState::default();
        assert_eq!(s.values_a.len(), 73);
    }
}
