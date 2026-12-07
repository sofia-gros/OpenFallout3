//! ≤100行帯その1: エフェクト開始・カメラ行列・所有者破棄・記録追加等。
//! 未同定の呼び先・大域値・定数は seam（引数・クロージャ）として受け取る。

/// ビット n の検査。
pub fn bit(flags: u32, n: u32) -> bool {
    (flags >> n) & 1 == 1
}

/// エフェクト状態（0x006995d0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectState {
    pub active: bool,
    pub m54: f32,
    pub m58: f32,
    pub m5c: f32,
    pub start: f32,
}

/// 0x006995d0: 開始状態を記録し、音響有効なら乱数確率で効果音を鳴らす。
pub fn effect_start(
    state: &mut EffectState,
    a: f32,
    b: f32,
    c: f32,
    now: u32,
    sound_enabled: bool,
    rand_raw: &mut dyn FnMut() -> u32,
    play_sound: &mut dyn FnMut(),
) {
    state.active = true;
    state.m54 = a;
    // 正典は m58=m5c=b の連鎖代入（右結合: 両方へ b が入る）
    state.m5c = b;
    state.m58 = state.m5c;
    state.start = now as f32;
    if sound_enabled {
        // 正典: 乱数を先に float へ丸めてから double 乗算し、float へ丸めて比較する
        let chance = ((rand_raw() as f32) as f64 * 2.3283064365386963e-10) as f32;
        if chance <= c {
            play_sound();
        }
    }
}

/// 0x0068eb40: カメラ回転行列の第0列から外積系の行列を構成する。
pub fn camera_matrix(v: [f32; 3]) -> [[f32; 3]; 3] {
    let nx = -v[0];
    let xy = nx * v[1];
    let xz = nx * v[2];
    let yz = -v[1] * v[2];
    [
        [v[1] * v[1] + v[2] * v[2], xy, xz],
        [xy, v[0] * v[0] + v[2] * v[2], yz],
        [xz, yz, v[0] * v[0] + v[1] * v[1]],
    ]
}

/// 所有者破棄の対象（0x00697140）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OwnerDtor {
    pub root: Option<u32>,
    pub target: Option<u32>,
}

/// 0x00697140: ルートを空にし、対象があれば破棄する（配列破棄は最後）。
pub fn owner_destroy(owner: &mut OwnerDtor, log: &mut dyn FnMut(&'static str)) {
    owner.root = None;
    log("root_clear");
    if owner.target.is_some() {
        log("target_destroy");
    }
    log("array_free");
}

/// 0x00683f70: サービス更新→前処理→設定条件が揃えば通知する。
pub fn start_menu_refresh(
    service_present: bool,
    settings_flag: bool,
    extra_blocked: bool,
    log: &mut dyn FnMut(&'static str),
) {
    if service_present {
        log("service_refresh");
    }
    log("pre");
    if !settings_flag && !extra_blocked {
        log("notify");
    }
}

/// 0x006843b0: 周期と乱数オフセットから角度と不透明度をタイルへ設定する。
pub fn menu_pulse(
    tile_value: f32,
    rand_raw: u32,
    clock: f32,
    half: f64,
    angle_factor: f64,
    angle_base: f64,
    bounds_hi: f32,
    clamp_other: &mut dyn FnMut(f32) -> f32,
    log: &mut dyn FnMut(String),
) {
    // 正典: 周期・乱数・オフセット・角度は double で計算し、格納点でのみ float 化する。
    // 大域定数 (half / angle_factor / angle_base) も double のまま受け取る。
    let period = ((tile_value as f64) * 1000.0) as f32;
    let random = (((rand_raw as f32) as f64) * 2.3283064365386963e-10) as f32;
    let offset = ((random as f64) * (period as f64) - (period as f64) * half) as f32;
    // 最大値の正典式 (b > a ? b : a): NaN 入力では NaN が返る
    let time = if 0.0f32 > clock { 0.0 } else { clock };
    let angle = (angle_base - ((time as f64 + offset as f64) / 1000.0) * angle_factor) as f32;
    let alpha = if 0.0 < time && time < 1.0 {
        1.0
    } else {
        clamp_other(time)
    };
    log(format!("alpha={alpha}"));
    log(format!("bounds(1,{angle},{bounds_hi})"));
}

/// 鎖の歩行ステップ（0x00685170）。Empty は要素なしノード（本体は即 return）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ItemStep {
    Empty,
    Item { id: i32, has_target: bool },
}

/// 0x00685170: 鎖を辿り id 一致要素の対象へ設定値を書き込む。
pub fn find_item_setting(
    nodes: &[ItemStep],
    id: i32,
    get_setting: &dyn Fn(i32) -> f32,
) -> Option<f32> {
    for node in nodes {
        match *node {
            ItemStep::Empty => return None,
            ItemStep::Item { id: item_id, has_target } => {
                if item_id == id {
                    if has_target {
                        return Some(get_setting(id));
                    }
                    return None;
                }
            }
        }
    }
    None
}

/// 0x0068b4d0: モード別の補間／ステップで百分率を求めタイルへ反映する。
pub fn mode_value(
    mode: i32,
    frac_in: f32,
    step3: f64,
    step2: f64,
    step1: f64,
    interp: &dyn Fn(f32, f32, f32, f64, f64) -> f32,
    step: &dyn Fn(f32, f32, f32, f64, f64) -> f32,
    log: &mut dyn FnMut(String),
) -> i32 {
    let fraction = 1.0f32 - frac_in;
    let value = match mode {
        4 => interp(fraction, 0.0, 1.0, 100.0, 0.0),
        3 => step(fraction, 0.0, 1.0, 100.0, step3),
        2 => step(fraction, 0.0, 1.0, 100.0, step2),
        1 => step(fraction, 0.0, 1.0, 100.0, step1),
        0 => 100.0,
        _ => 0.0,
    };
    let percent = value as i32;
    let scale = percent as f32 / 100.0;
    log(format!("scale={scale}"));
    log("text".to_string());
    percent
}

/// 0x006854e0: メニューとプレイヤーが揃えばラベル文字列と数値を設定する。
pub fn player_label(
    menu_present: bool,
    player_present: bool,
    name: &str,
    label: &str,
    level: u16,
    format_text: &dyn Fn(&str, &str, u16) -> String,
    log: &mut dyn FnMut(String),
) {
    if menu_present && player_present {
        log(format!("text={}", format_text(name, label, level)));
        log(format!("level={level}"));
    }
}

/// 全体鎖の要素（0x00693890）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListEntry {
    pub items: Vec<u32>,
}

/// 0x00693890: 全体鎖を先頭から解放する（要素内項目→要素→頭部除去の順）。
/// 戻り値は（解放した項目数, 解放した要素数）。
pub fn clear_global_list(entries: &mut Vec<ListEntry>) -> (usize, usize) {
    let mut items_freed = 0usize;
    let mut entries_freed = 0usize;
    while !entries.is_empty() {
        let entry = entries.remove(0);
        items_freed += entry.items.len();
        entries_freed += 1;
    }
    (items_freed, entries_freed)
}

/// 汎用記録（0x006852f0 / 0x00685220 共用）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Record {
    pub key: i32,
    pub count: i32,
    pub value: i32,
}

/// 項目の要約（0x006852f0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemRec {
    pub key: i32,
    pub delta: i32,
    pub value: i32,
    pub setting_flags: u32,
    pub type_flags: u32,
}

/// 0x006852f0: 項目を記録へ集約する（既存は加算、新規は符号・値規則つき）。
pub fn add_item_record(
    records: &mut Vec<Record>,
    item: Option<&ItemRec>,
    find: &mut dyn FnMut(i32) -> Option<usize>,
) {
    let Some(item) = item else { return };
    let key = if bit(item.type_flags, 1) { item.key } else { -1 };
    if let Some(idx) = find(key) {
        records[idx].count += item.delta;
        return;
    }
    let mut record = Record { key, count: item.delta, value: 0 };
    if bit(item.setting_flags, 2) {
        record.count = -record.count;
    }
    if !bit(item.setting_flags, 1) {
        record.value = item.value;
    }
    records.push(record);
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn effect_start_chance_uses_float_rounding() {
        // 2^24+1 は f32 化で 2^24 に丸まる。旧形 (f64 直接) では chance が大きくなる
        let mut st = EffectState::default();
        let mut played = 0;
        let raw = (1u32 << 24) + 1;
        let c = ((raw as f32) as f64 * 2.3283064365386963e-10) as f32;
        effect_start(&mut st, 0.0, 0.0, c, 0, true, &mut || raw, &mut || played += 1);
        assert_eq!(played, 1);
    }

    #[test]
    fn menu_pulse_nan_time_stays_nan() {
        let mut logs = Vec::new();
        menu_pulse(1.0, 0, f32::NAN, 0.5, 1.0, 0.0, 1.0, &mut |t| t, &mut |s| logs.push(s));
        assert!(logs[0].contains("NaN") || logs[1].contains("NaN"), "{logs:?}");
    }
}
