//! B007 ドラフト (その5): 記述子表初期化と補間器生成。

/// 記述子エントリ (名前は不透明トークン)。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DescriptorEntry {
    /// 名前トークン。
    pub name: u32,
    /// 補助値。
    pub aux: u32,
    /// キャッシュ値。
    pub cached: u32,
    /// カテゴリ。
    pub category: u32,
    /// 属性。
    pub attributes: u32,
    /// 補助バイト対 1。
    pub aux_e: u32,
    /// 補助バイト対 2。
    pub aux_10: u32,
    /// ID。
    pub id: u32,
    /// 末尾値。
    pub tail: u32,
}

/// 記述子表 A の初期化 (5 件)。
///
/// トレース順: 先頭エントリの末尾を 0 にし、先頭と 2 件目へキャッシュ
/// 値を書き、4/5 件目のカテゴリへ 6 を先行して書く。次に 2 件目
/// (ID 13, カテゴリ 24, 属性 3), 3 件目 (ID 14, カテゴリ 5),
/// 4 件目 (ID 16, カテゴリ 6), 5 件目 (ID 18, カテゴリ 6) を初期化する。
pub fn init_descriptor_table_a(entries: &mut [DescriptorEntry; 5], cached: u32, names: [u32; 4]) {
    entries[0].tail = 0;
    entries[0].cached = cached;
    entries[1].cached = cached;
    entries[3].category = 6;
    entries[4].category = 6;
    // 2 件目はフィールド単位で書く: 先行して書いた cached は原典でも
    // 保持されるため、構造体ごとの上書きはしない。
    entries[1].name = names[0];
    entries[1].aux = 0;
    entries[1].category = 24;
    entries[1].attributes = 3;
    entries[1].aux_e = 0;
    entries[1].aux_10 = 0;
    entries[1].id = 13;
    entries[1].tail = 0;
    entries[2] = DescriptorEntry { name: names[1], category: 5, id: 14, ..Default::default() };
    entries[3] = DescriptorEntry { name: names[2], category: 6, id: 16, ..Default::default() };
    entries[4] = DescriptorEntry { name: names[3], category: 6, id: 18, ..Default::default() };
}

/// 記述子表 B の初期化 (6 件)。
///
/// トレース順は表 A と同じ先行書き込みに加え、6 件目
/// (ID 20, カテゴリ 20) が末尾に初期化される。
pub fn init_descriptor_table_b(entries: &mut [DescriptorEntry; 6], cached: u32, names: [u32; 5]) {
    entries[0].tail = 0;
    entries[0].cached = cached;
    entries[1].cached = cached;
    entries[3].category = 6;
    entries[4].category = 6;
    // 2 件目はフィールド単位で書く (表 A と同じく cached を保持)。
    entries[1].name = names[0];
    entries[1].aux = 0;
    entries[1].category = 24;
    entries[1].attributes = 3;
    entries[1].aux_e = 0;
    entries[1].aux_10 = 0;
    entries[1].id = 13;
    entries[1].tail = 0;
    entries[2] = DescriptorEntry { name: names[1], category: 5, id: 14, ..Default::default() };
    entries[3] = DescriptorEntry { name: names[2], category: 6, id: 16, ..Default::default() };
    entries[4] = DescriptorEntry { name: names[3], category: 6, id: 18, ..Default::default() };
    entries[5] = DescriptorEntry { name: names[4], category: 20, id: 20, ..Default::default() };
}

/// ブール補間器の生成。
///
/// トレース: ポーズ値を取得し、0x18 バイトを確保して
/// その値で構築する。確保に失敗すれば 0。
pub fn create_bool_interpolator(
    pose_word: u32,
    allocation_ok: bool,
    events: &mut Vec<String>,
) -> u32 {
    events.push("get_pose_value".to_string());
    if allocation_ok {
        events.push(format!("construct:{pose_word}"));
        return 1;
    }
    0
}

/// ブレンド補間器の生成。
///
/// トレース: 0x34 バイトを確保し、引数 (第 2 引数を 2 回, 浮動小数,
/// 第 5 引数) で構築する。失敗すれば 0。
pub fn create_blend_interpolator(
    arg: i32,
    float_arg: f32,
    last_arg: i32,
    allocation_ok: bool,
    events: &mut Vec<String>,
) -> u32 {
    if allocation_ok {
        events.push(format!("construct:{arg},{arg},{float_arg},{last_arg}"));
        return 1;
    }
    0
}

/// 対象数の設定。
///
/// トレース: 対象数を書き、0 なら戻る。補間器配列を確保して
/// 各要素の参照カウントを増やし、対象配列を確保してゼロ初期化する。
pub fn set_target_count(
    count: u16,
    state: &mut (u16, usize, usize),
    events: &mut Vec<String>,
) {
    state.0 = count;
    if count == 0 {
        return;
    }
    state.1 = count as usize;
    for _ in 0..count {
        events.push("inc_ref".to_string());
    }
    state.2 = count as usize;
    events.push("zero_targets".to_string());
}

/// 補間器配列の再構築。
///
/// トレース: 対象数が 0 か配列が無ければ戻る。配列を破棄して
/// 同数で再確保し、各要素のオフセット位置へ初期化関数を適用し、
/// 対象配列をゼロ初期化する。
pub fn rebuild_interpolators(
    count: u16,
    has_array: bool,
    events: &mut Vec<String>,
) {
    if count == 0 || !has_array {
        return;
    }
    events.push("delete_array".to_string());
    events.push("new_array".to_string());
    for i in 0..count {
        events.push(format!("init_element:{}", 4 + i as usize * 0x30));
    }
    events.push("zero_targets".to_string());
}

/// 補間器シェルの構築。
///
/// トレース: 初期化呼び出しの後、テーブル トークンと保存値と引数を
/// 書き、引数があればその +4 位置へ関数を適用し、末尾を 0 にする。
pub fn construct_interpolator_shell(
    arg: Option<u32>,
    stored: u32,
    events: &mut Vec<String>,
) -> (u32, u32, Option<u32>, u32) {
    events.push("base_init".to_string());
    if arg.is_some() {
        events.push("apply_to_arg_plus4".to_string());
    }
    (0x0b4, stored, arg, 0)
}

/// キー時刻範囲の取得: 開始・終了とも 0.0 を書く。
pub fn key_time_range() -> (f32, f32) {
    (0.0, 0.0)
}

/// アニメーション対象の生成: 生成して仮想呼び出しを行い返す。
pub fn create_anim_target(events: &mut Vec<&'static str>) -> u32 {
    events.push("create");
    events.push("virtual_call_52");
    1
}

/// 点補間器の生成。
///
/// トレース: 仮想スロット (オフセット 0xec) で値を取得し、
/// 0x20 バイトを確保してその値で構築する。
pub fn create_point_interpolator(
    allocation_ok: bool,
    events: &mut Vec<String>,
) -> u32 {
    events.push("get_value_via_slot".to_string());
    if allocation_ok {
        events.push("construct".to_string());
        return 1;
    }
    0
}
