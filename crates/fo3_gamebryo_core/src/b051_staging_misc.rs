//! 滞留ブロックの雑多な振る舞い群の下書き。
//!
//! 箱判定、走査スケジューラ、設定書き出し、参照スタブ差し替え、
//! 多角形の耳判定、所有リスト操作、収集走査、要求の状態遷移を表す。

/// 3成分ベクトル。
pub type Vec3 = [f32; 3];

/// 点が箱の許容範囲内かを判定する。x, y は「超えていない」、
/// z は「以下」で判定する非対称な形をそのまま保つ（許容 0.01、倍精度比較）。
pub fn box_contains(center: Vec3, radii: Vec3, point: Vec3) -> bool {
    let dx = (point[0] - center[0]).abs();
    let dy = (point[1] - center[1]).abs();
    let dz = (point[2] - center[2]).abs();
    !((dx - radii[0]) as f64 > 0.01f32 as f64)
        && !((dy - radii[1]) as f64 > 0.01f32 as f64)
        && (dz - radii[2]) as f64 <= 0.01f32 as f64
}

/// 走査状態。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanState {
    /// 現在スロット。
    pub slot: u32,
    /// 現在キー。
    pub key: i64,
    /// 開始済みか。
    pub started: bool,
    /// 終了済みか。
    pub finished: bool,
}

/// キュー走査シーム。
pub trait ScanQueue {
    /// スロット数。
    fn count(&self) -> u32;
    /// 先頭から取得する。
    fn fetch_first(&mut self, slot: u32, key: &mut i64, item: &mut u32) -> bool;
    /// 続きを取得する。
    fn fetch_next(&mut self, slot: u32, key: &mut i64, item: &mut u32) -> bool;
}

/// 走査を1件進める。終了済みなら false。取得できなければスロットを進め、
/// 末尾なら終了を立て、advance 指定時は開始フラグを戻して続行する。
#[allow(unused_assignments)]
pub fn scan_next(queue: &mut dyn ScanQueue, state: &mut ScanState, key_out: &mut i64, item: &mut u32, advance: bool) -> bool {
    let mut result = false;
    if state.finished {
        result = false;
    } else {
        loop {
            if !state.started {
                result = queue.fetch_first(state.slot, &mut state.key, item);
                state.started = true;
            } else {
                result = queue.fetch_next(state.slot, &mut state.key, item);
            }
            if !result {
                state.slot += 1;
                if state.slot >= queue.count() {
                    state.finished = true;
                } else if advance {
                    state.started = false;
                    continue;
                }
            } else {
                *key_out = state.key;
            }
            break;
        }
    }
    result
}

/// 設定値の表現。
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    /// 文字列。
    Text(String),
    /// 整数。
    Integer(i32),
    /// 実数。
    Real(f32),
    /// 符号なし整数（色分解の対象にもなる）。
    Unsigned(u32),
}

/// 設定項目。
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileSetting {
    /// 種別コード（0 なら書き出さない）。正規化前の値。
    pub raw_type: u32,
    /// 値。
    pub value: SettingValue,
}

/// 色を (r, g, b, a) へ分解する。最上位バイトから r, g, b, a の順。
pub fn unpack_color(value: u32) -> (u32, u32, u32, u32) {
    (value >> 24, (value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff)
}

/// 設定値を種別ごとに整形する。6=文字列、1/3=整数、5=小数4桁、
/// 7=RGB、8=RGBA、その他=符号なし整数。
/// 値は共用体として読まれる: 種別が指すメンバと値の表現が食い違う場合は
/// ビット列をそのまま再解釈する（整数↔符号なしは `as`、実数はビット変換）。
/// ただし種別 6 で文字列でない値、および文字列を数値種別で読む場合は
/// ポインタ読みとなり、この模型では表せない（フォールバック整形に留める）。
pub fn format_setting_value(normalized_type: u32, value: &SettingValue) -> String {
    match (normalized_type, value) {
        (6, SettingValue::Text(s)) => s.clone(),
        (1, SettingValue::Integer(v)) | (3, SettingValue::Integer(v)) => format!("{}", v),
        (1, SettingValue::Unsigned(v)) | (3, SettingValue::Unsigned(v)) => format!("{}", *v as i32),
        (1, SettingValue::Real(v)) | (3, SettingValue::Real(v)) => format!("{}", v.to_bits() as i32),
        (5, SettingValue::Real(v)) => format!("{:.4}", v),
        (5, SettingValue::Integer(v)) => format!("{:.4}", f32::from_bits(*v as u32)),
        (5, SettingValue::Unsigned(v)) => format!("{:.4}", f32::from_bits(*v)),
        (7, SettingValue::Unsigned(v)) => {
            let (r, g, b, _a) = unpack_color(*v);
            format!("{},{},{}", r, g, b)
        }
        (7, SettingValue::Integer(v)) => {
            let (r, g, b, _a) = unpack_color(*v as u32);
            format!("{},{},{}", r, g, b)
        }
        (7, SettingValue::Real(v)) => {
            let (r, g, b, _a) = unpack_color(v.to_bits());
            format!("{},{},{}", r, g, b)
        }
        (8, SettingValue::Unsigned(v)) => {
            let (r, g, b, a) = unpack_color(*v);
            format!("{},{},{},{}", r, g, b, a)
        }
        (8, SettingValue::Integer(v)) => {
            let (r, g, b, a) = unpack_color(*v as u32);
            format!("{},{},{},{}", r, g, b, a)
        }
        (8, SettingValue::Real(v)) => {
            let (r, g, b, a) = unpack_color(v.to_bits());
            format!("{},{},{},{}", r, g, b, a)
        }
        (_, SettingValue::Unsigned(v)) => format!("{}", v),
        (_, SettingValue::Integer(v)) => format!("{}", *v as u32),
        (_, SettingValue::Real(v)) => format!("{}", v.to_bits()),
        (_, SettingValue::Text(s)) => s.clone(),
    }
}

/// 設定を書き出す。種別が 0 なら何もしない。ハンドルが無ければ開き、
/// 開いた後のハンドルがある場合だけ書く。開いた場合は、書けたかどうか
/// によらず閉じる。種別正規化・区画とキーの取得・開閉・実際の書き込みは
/// 名前つきシームとして受ける。呼び出し順は、正規化→区画→キー→整形→
/// 書き込み。
pub fn write_profile_setting(
    setting: &ProfileSetting,
    handle_open: bool,
    normalize: &dyn Fn(u32) -> u32,
    section_of: &dyn Fn(&ProfileSetting) -> String,
    key_of: &dyn Fn(&ProfileSetting) -> String,
    write: &mut dyn FnMut(&str, &str, &str) -> bool,
    open: &mut dyn FnMut() -> bool,
    close: &mut dyn FnMut(),
) -> bool {
    let mut result = false;
    if setting.raw_type != 0 {
        let mut handle = handle_open;
        let opened = !handle;
        if opened {
            handle = open();
        }
        if handle {
            let normalized = normalize(setting.raw_type);
            let section = section_of(setting);
            let key = key_of(setting);
            let text = format_setting_value(normalized, &setting.value);
            result = write(&section, &key, &text);
        }
        if opened {
            close();
        }
    }
    result
}

/// 参照スタブの差し替え結果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StubAssignOutcome {
    /// 非空スロット数の増減。
    pub count_delta: i32,
    /// 容量（次インデックス）更新後の値。
    pub capacity: u16,
    /// 古いスタブへの参照を解放すべきか（旧が 0 でなく新と異なる場合）。
    /// 解放は参照数を1減らすことで、破棄されるのは数が 0 に達した場合だけ。
    pub release_old: bool,
}

/// スタブスロットへ差し替える中核計算。容量拡張と非空数の増減、
/// 旧スタブの解放要否の判定までを行い、実際の増減と解放は呼び出し側
/// シームが行う。
pub fn stub_assign_core(
    index: u32,
    capacity: &mut u16,
    slots: &[u32],
    new_stub: u32,
    sentinel: u32,
    old_stub: u32,
) -> StubAssignOutcome {
    let mut delta = 0i32;
    if index >= *capacity as u32 {
        *capacity = (index + 1) as u16;
        if new_stub != sentinel {
            delta += 1;
        }
    } else if new_stub != sentinel {
        if slots[index as usize] == sentinel {
            delta += 1;
        }
    } else if slots[index as usize] != sentinel {
        delta -= 1;
    }
    StubAssignOutcome {
        count_delta: delta,
        capacity: *capacity,
        release_old: old_stub != 0 && old_stub != new_stub,
    }
}

/// 名前で拡張要素を探し、無ければ生成シームで作る。対象か名前が無ければ
/// None。検索は拡張要素がある場合だけ行うが、生成は拡張要素の有無に
/// かかわらず生成フラグがあれば行う。
pub fn find_or_create<T>(
    has_obj: bool,
    has_name: bool,
    has_extra: bool,
    find: &mut dyn FnMut() -> Option<T>,
    create: &mut dyn FnMut() -> T,
    create_flag: bool,
) -> Option<T> {
    if !has_obj || !has_name {
        return None;
    }
    if has_extra {
        if let Some(found) = find() {
            return Some(found);
        }
    }
    if create_flag {
        return Some(create());
    }
    None
}

/// 三角形内に点があるかのシーム型。
pub type PointInTriangle = dyn Fn([f32; 2], u32, u32, u32) -> bool;

/// 耳が有効かを判定する。凹頂点リストが無ければ true。先端が凹リストに
/// 含まれれば false。他の凹頂点が三角形内に入れば false、それ以外は true。
pub fn ear_is_valid(
    tip: u32,
    previous: u32,
    next: u32,
    concave: Option<&[u16]>,
    vertices: &dyn Fn(u32) -> [f32; 2],
    point_in_triangle: &PointInTriangle,
) -> bool {
    if let Some(list) = concave {
        if !list.is_empty() {
            let key = tip as u16;
            if !list.contains(&key) {
                for &index in list {
                    let index = index as u32;
                    if index != previous && index != next {
                        let point = vertices(index);
                        if point_in_triangle(point, previous, tip, next) {
                            return false;
                        }
                    }
                }
                return true;
            }
            return false;
        }
    }
    true
}

/// 一覧から対象を取り除き、対象へビット解除を通知する。
pub fn remove_from_owner_list(list: &mut Vec<u32>, target: u32, clear_bit: &mut dyn FnMut(u32)) {
    for i in 0..list.len() {
        let entry = list[i];
        if entry != 0 && entry == target {
            list.remove(i);
            clear_bit(entry);
            break;
        }
    }
}

/// 対象を第1リストへ加え、第2リストからは全て取り除く。追加と除去が
/// 起きるのは、対象が第1リストに無い場合と、末尾の要素としてだけ
/// 見つかった場合（探索位置が末尾で尽きるため未発見と同じ扱いになる）。
/// 途中で見つかった場合は何もしない。
pub fn register_unique(first: &mut Vec<u32>, second: &mut Vec<u32>, target: u32) {
    if target == 0 {
        return;
    }
    let absent = match first.iter().position(|&entry| entry == target) {
        None => true,
        Some(i) => i == first.len() - 1,
    };
    if absent {
        first.push(target);
        second.retain(|&entry| entry != target);
    }
}

/// 第2リストへの登録（重複が無ければ追加する）。追加時はまず最初の
/// 空きスロット（0 の要素）を埋め、空きが無ければ末尾へ追加する。
pub fn add_if_absent(list: &mut Vec<u32>, target: u32) {
    if target == 0 {
        return;
    }
    if !list.contains(&target) {
        if let Some(i) = list.iter().position(|&entry| entry == 0) {
            list[i] = target;
        } else {
            list.push(target);
        }
    }
}

/// 生成済み一覧を処理する。第1一覧の非ゼロ要素を登録シームへ渡して空にし、
/// 第2一覧の非ゼロ要素を除去シームへ渡して空にする。
pub fn flush_spawned(
    first: &mut Vec<u32>,
    second: &mut Vec<u32>,
    register: &mut dyn FnMut(u32),
    remove: &mut dyn FnMut(u32),
) {
    let first_items: Vec<u32> = first.drain(..).collect();
    for value in first_items {
        if value != 0 {
            register(value);
        }
    }
    let second_items: Vec<u32> = second.drain(..).collect();
    for value in second_items {
        if value != 0 {
            remove(value);
        }
    }
}

#[cfg(test)]
#[path = "b051_staging_misc_tests.rs"]
mod tests;
