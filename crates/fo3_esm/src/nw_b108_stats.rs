// B108 下書き: 雑多統計テーブル・ガンマ・小物自由関数。
// 下書き最大化フェーズのため PASS 主張はしない。未モデル化 callee は名前つきシームで分離。

/// 正典トレースに基づく下書き。
#[derive(Clone, Copy, Default)]
pub struct MiscStatSlot {
    pub value: i32,
    pub id: u32,
}

pub const MISC_STAT_COUNT: usize = 26;

/// VA 0048c440: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
pub fn stat_set_all_values(slots: &mut [Option<MiscStatSlot>; MISC_STAT_COUNT], values: &[i32]) {
    for i in 0..MISC_STAT_COUNT {
        if let Some(slot) = &mut slots[i] {
            slot.value = values[i];
        }
    }
}

/// VA 0048c480: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
pub fn stat_get_all_ids(slots: &[MiscStatSlot; MISC_STAT_COUNT], output: &mut [u32]) {
    for i in 0..MISC_STAT_COUNT {
        output[i] = slots[i].id;
    }
}

/// VA 0048c590: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
pub fn stat_clear_values(slots: &mut [Option<MiscStatSlot>; MISC_STAT_COUNT]) {
    for i in 0..MISC_STAT_COUNT {
        if let Some(slot) = &mut slots[i] {
            slot.value = 0;
        }
    }
}

/// VA 0048c3f0: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
pub fn stat_find_index(
    names: &[Option<&str>; MISC_STAT_COUNT],
    name: &str,
    warn: &mut dyn FnMut(&str),
) -> i32 {
    for i in 0..MISC_STAT_COUNT {
        if let Some(n) = names[i] {
            if n.eq_ignore_ascii_case(name) {
                return i as i32;
            }
        }
    }
    warn(name);
    26
}

/// 正典トレースに基づく下書き。
/// 正典トレースに基づく下書き。
fn stat_notify(notify: &mut dyn FnMut(i32), index: i32) {
    notify(index);
}

/// VA 0048c360: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
pub fn stat_set_id(
    slots: &mut [Option<MiscStatSlot>; MISC_STAT_COUNT],
    index: i32,
    new_id: u32,
    notify: &mut dyn FnMut(i32),
) {
    if index < 0x1a {
        if index >= 0 {
            if let Some(slot) = &mut slots[index as usize] {
                slot.id = new_id;
                stat_notify(notify, index);
            }
        }
    }
}

/// VA 0048c3a0: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
pub fn stat_add_value(
    slots: &mut [Option<MiscStatSlot>; MISC_STAT_COUNT],
    index: i32,
    delta: i32,
    notify: &mut dyn FnMut(i32),
) {
    if delta != 0 {
        if index < 0x1a && index >= 0 {
            if let Some(slot) = &mut slots[index as usize] {
                slot.id = (slot.id as i32).wrapping_add(delta) as u32;
                stat_notify(notify, index);
            }
        }
    }
}

/// VA 0048c4b0: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
pub fn stat_save(
    slots: &[Option<MiscStatSlot>; MISC_STAT_COUNT],
    write_u32: &mut dyn FnMut(u32),
) {
    write_u32(MISC_STAT_COUNT as u32);
    for i in 0..MISC_STAT_COUNT {
        let id = match &slots[i] {
            Some(slot) => slot.id,
            None => 0,
        };
        write_u32(id);
    }
}

/// VA 0048c520: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
/// 正典トレースに基づく下書き。
pub fn stat_load(
    slots: &mut [Option<MiscStatSlot>; MISC_STAT_COUNT],
    version: u32,
    read_u32: &mut dyn FnMut() -> u32,
) {
    let mut count: u32 = 0x15;
    if version >= 0xb {
        count = read_u32();
        for i in 0..count {
            let value = read_u32();
            if i < 0x1a {
                if let Some(slot) = &mut slots[i as usize] {
                    slot.id = value;
                }
            }
        }
    }
}

/// VA 0048c6b0: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
/// 正典トレースに基づく下書き。
pub fn stat_manager_ensure(
    slots: &mut [Option<MiscStatSlot>; MISC_STAT_COUNT],
    names: &[&str; MISC_STAT_COUNT],
    make: &mut dyn FnMut(&str, u32) -> MiscStatSlot,
) -> bool {
    if slots[0].is_none() {
        for i in 0..MISC_STAT_COUNT {
            slots[i] = Some(make(names[i], i as u32));
        }
    }
    true
}

/// VA 0048c2d0: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
pub fn lip_path_rewrite(path: &str) -> Option<String> {
    let dot = path.rfind('.')?;
    let mut out = String::with_capacity(dot + 4);
    out.push_str(&path[..dot]);
    out.push_str(".lip");
    Some(out)
}

/// VA 0048c070: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
/// 正典トレースに基づく下書き。
/// 正典トレースに基づく下書き。
pub fn rle_read(
    read_byte: &mut dyn FnMut() -> Option<u8>,
    read_u16: &mut dyn FnMut() -> u16,
    out: &mut Vec<u8>,
    mut size: u32,
) -> bool {
    let mut result = true;
    while size > 0 {
        let value = match read_byte() {
            Some(v) => v,
            None => {
                result = false;
                break;
            }
        };
        if value != 0 {
            out.push(value);
            size -= 1;
        } else {
            let run = read_u16();
            for _ in 0..run {
                out.push(0);
            }
            return result;
        }
    }
    result
}

/// VA 0048f820: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
pub fn table_code_for_index(x: i32) -> i32 {
    match x {
        0 => 0,
        1 => 0x14,
        2 => 0x15,
        3 => 0x16,
        4 => 0x17,
        5 => 0x18,
        6 => 0x19,
        7 => 0x1a,
        8 => 0x1b,
        9 => 0x1c,
        10 => 0x1d,
        11 => 0x1e,
        12 => 0x6f,
        13 => 0x70,
        14 => 0x24,
        15 => 0x71,
        16 => 0x72,
        17 => 0x73,
        18 => 0x74,
        _ => 0,
    }
}

/// VA 0048f910: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
#[derive(Clone, Copy, Default)]
pub struct GammaState {
    pub gamma: f32,
    pub dirty: i32,
    pub mirror: f32,
}

/// VA 0048f910: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
pub fn gamma_set(state: &mut GammaState, value: f32) {
    if state.gamma != value && value > 0.0 {
        state.gamma = value;
        state.dirty = 1;
        state.mirror = value;
    }
}

/// VA 0048fdf0: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
/// 正典トレースに基づく下書き。
pub fn gamma_rebuild_ramp(state: &mut GammaState, apply: &mut dyn FnMut(&[u16; 256])) {
    let mut ramp = [0u16; 256];
    let saved = state.gamma;
    state.mirror = state.gamma;
    state.dirty = 0;
    for i in 0..256i32 {
        let x = (i as f64 / 255.0) as f32;
        let v = ((x as f64).powf(saved as f64)) as f32;
        ramp[i as usize] = (v as f64 * 65535.0 + 0.5) as u16;
    }
    apply(&ramp);
}

/// VA 0048b9f0: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
pub fn negative_scaled(field: i32, scale: f32) -> f32 {
    if field < 0 {
        (-field) as f32 * scale
    } else {
        0.0
    }
}

/// VA 00491730: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
/// 正典トレースに基づく下書き。
pub fn rand_unit(next: &mut dyn FnMut(u32) -> u32) -> f32 {
    let raw = next(u32::MAX);
    let value = raw as f32;
    (value as f64 * 4.656612873077393e-10 - 1.0) as f32
}

/// VA 00491770: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
pub fn rand_fraction_le(next: &mut dyn FnMut(u32) -> u32, threshold: f32) -> i32 {
    let value = next(u32::MAX);
    let fraction = ((value as f32) as f64 * 2.3283064365386963e-10) as f32;
    if fraction <= threshold {
        1
    } else {
        0
    }
}

/// VA 00493030: 正典トレースに基づく下書き（詳細は台帳トレース参照）。
/// 正典トレースに基づく下書き。
/// 正典トレースに基づく下書き。
pub fn wrap_value(value: &mut f32, lo: f32, hi: f32) {
    if !(lo > hi) {
        if *value > hi {
            *value = (*value - lo) % (hi - lo) + lo;
        } else if *value < lo {
            *value = (*value - lo) % (hi - lo) + hi;
        }
    }
}

/// VA 00f4ca28: LIP チャネル重みテーブル（16 個の f32）。台帳レコードの値をそのまま収録。
pub const LIP_CHANNEL_WEIGHTS: [f32; 16] = [
    0.7, 0.95, 0.0, 0.0, 0.0, 0.4, 0.4, 0.0, 0.6, 0.0, 0.0, 0.6, 0.95, 0.2, 0.2, 0.4,
];

/// VA 0106f2f8: 雑多統計の名前テーブル（26 件）。台帳レコードの値をそのまま収録。
pub const MISC_STAT_NAMES: [&str; MISC_STAT_COUNT] = [
    "Quests Completed",
    "Locations Discovered",
    "People Killed",
    "Creatures Killed",
    "Locks Picked",
    "Computers Hacked",
    "Stimpaks Taken",
    "Rad-X Taken",
    "RadAway Taken",
    "Chems Taken",
    "Times Addicted",
    "Mines Disarmed",
    "Speech Successes",
    "Pockets Picked",
    "Pants Exploded",
    "Books Read",
    "Bobbleheads Found",
    "Weapons Created",
    "People Mezzed",
    "Captives Rescued",
    "Sandman Kills",
    "Paralyzing Punches",
    "Robots Disabled",
    "Contracts Completed",
    "Corpses Eaten",
    "Mysterious Stranger Visits",
];
