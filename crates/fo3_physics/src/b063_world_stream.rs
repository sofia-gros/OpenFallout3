//! 物理ワールドのストリーム読み書きと参照表まわりの下書きモジュール。
//!
//! 読み書き手順の順序と条件分岐を着地させ、実 IO は名前つきシームとして明示する。

/// ストリーム読み取りの対象データ。
#[derive(Debug, Default)]
pub struct StreamData {
    /// 第 1 ブロック（0x40 バイト）。
    pub block20: Vec<u8>,
    /// 第 2 ブロック（0x40 バイト）。
    pub block60: Vec<u8>,
    /// 値 c4。
    pub c4: u32,
    /// 値 c8。
    pub c8: u32,
    /// 既定実数（bc）。0 なら 100.0 に置き換わる。
    pub default_float: f32,
    /// 追加値 a2（条件付きで読む）。
    pub a2: u32,
    /// 形状参照 b0 があるか。
    pub has_shape: bool,
}

/// ストリーム読み取りシーム群。
pub struct ReadSeams<'a> {
    /// 基底読み取り。
    pub base_read: &'a mut dyn FnMut(),
    /// バイナリ読み取り（宛先番号, バイト数）。
    pub binary_read: &'a mut dyn FnMut(u8, usize),
    /// 値読み取り（宛先番号）。
    pub value_read: &'a mut dyn FnMut(u8),
    /// ブロック交換。
    pub swap_block: &'a mut dyn FnMut(u8),
    /// 版数条件付きの対象生成。無い場合は None。
    pub make_object: &'a mut dyn FnMut() -> Option<usize>,
    /// 対象の取り付け。
    pub attach: &'a mut dyn FnMut(usize),
    /// 対象の解放。
    pub release: &'a mut dyn FnMut(usize),
}

/// ストリームからの読み取り手順。順序と条件分岐（版数 0x1d 超、エンディアン交換有無、
/// 既定実数 0 の置換）をそのまま再現する。
pub fn read_from_stream(data: &mut StreamData, endian_swap: bool, format_version: u32, seams: &mut ReadSeams) {
    (seams.base_read)();
    (seams.binary_read)(0x20, 0x40);
    (seams.binary_read)(0x60, 0x40);
    (seams.value_read)(0xc4);
    (seams.value_read)(0xc8);
    (seams.value_read)(0xbc);
    if !endian_swap {
        (seams.swap_block)(0x20);
        (seams.swap_block)(0x60);
    }
    if format_version > 0x1d {
        let obj = (seams.make_object)();
        if let Some(o) = obj {
            (seams.attach)(o);
            (seams.value_read)(0xa2);
            (seams.release)(o);
        }
    }
    if data.default_float == 0.0 {
        data.default_float = 100.0;
    }
}

/// ストリームへの書き込み手順。形状がある場合だけ追加値を書く。
pub fn write_to_stream(data: &StreamData, base: &mut dyn FnMut(), serialize: &mut dyn FnMut(u8), save_shape: &mut dyn FnMut(bool)) {
    base();
    serialize(0x20);
    serialize(0x60);
    serialize(0xc4);
    serialize(0xc8);
    serialize(0xbc);
    save_shape(data.has_shape);
    if data.has_shape {
        serialize(0xa2);
    }
}

/// 制約の文字列表現項目（名前つきコピー項目と数値項目）。
pub fn constraint_string_items(has_constraint: bool, angle_a: f32, angle_b: f32, friction: f32, motor_active: bool) -> Vec<(String, Option<f32>)> {
    let mut items: Vec<(String, Option<f32>)> = Vec::new();
    if !has_constraint {
        return items;
    }
    for name in ["PivotInA", "PivotInB", "AxleInB", "Perp2AxleInA1", "Perp2AxleInA2"] {
        items.push((name.to_string(), None));
    }
    items.push(("MinAngle".to_string(), Some(angle_a * 57.2957763671875)));
    items.push(("MaxAngle".to_string(), Some(angle_b * 57.2957763671875)));
    items.push(("MaxFrictionTrq".to_string(), Some(friction)));
    items.push((if motor_active { "Motor=Active".to_string() } else { "Motor=Inactive".to_string() }, None));
    items
}

/// フィールド 0x20 だけを 0 で初期化する生成物。
#[derive(Debug, Default, PartialEq)]
pub struct ZeroFieldObject {
    /// 0 で初期化される値。
    pub field20: i32,
}

/// 入力設定ヘルパ転送。値とその値自身をシームへ渡す。
pub fn set_from_input(value: i32, seam: &mut dyn FnMut(i32, i32)) {
    seam(value, value);
}

/// シミュレーション進行の全体状態（部分着地）。
#[derive(Debug, Default)]
pub struct StepState {
    /// 保留バイト数（unk30）。
    pub pending_bytes: i32,
    /// 処理済み印（全体フラグ a2）。
    pub processed_flag: bool,
    /// 全体時刻値。
    pub time_value: f32,
    /// 全体印 1。
    pub flag_value: i32,
    /// 全体件数値。
    pub count_value: i32,
}

/// シミュレーション進行の前半。保留バイト列を上限 0xbb8 で切り、
/// 全体件数との小さい方だけ消費シームへ渡し、制約処理シームを呼ぶ。
/// 後半（ワールド歩進）はシームへ委ねる。
pub fn step_simulation_front(state: &mut StepState, global_count: i32, consume: &mut dyn FnMut(i32, i32), process_constraints: &mut dyn FnMut(), extra: &mut dyn FnMut(), rest_seam: &mut dyn FnMut(&mut StepState)) {
    state.time_value = 0.0;
    state.flag_value = 1;
    state.count_value = 0;
    if state.pending_bytes > 0 {
        if !state.processed_flag {
            if state.pending_bytes >= 0xbb8 {
                state.pending_bytes = 0xbb8;
            }
            let val = state.pending_bytes;
            let mut count = global_count;
            if val < count {
                count = val;
            }
            let remaining = val - count;
            consume(remaining, count);
            state.pending_bytes = remaining;
            state.processed_flag = true;
        }
        process_constraints();
        extra();
    }
    rest_seam(state);
}

/// アクションのエンティティ再割当て。現在のエンティティと異なる場合だけ、
/// ワールドからの除去→割当て→ワールドへの追加を行い true を返す。
pub fn reassign_action_entity(
    action_present: bool,
    current_entity: usize,
    new_entity: Option<usize>,
    world_present: bool,
    remove_from_world: &mut dyn FnMut(),
    assign: &mut dyn FnMut(usize),
    add_to_world: &mut dyn FnMut(),
    touch_position: &mut dyn FnMut(),
) -> bool {
    if !action_present {
        return false;
    }
    let ent = new_entity.unwrap_or(0);
    if current_entity == ent {
        return false;
    }
    touch_position();
    if world_present {
        remove_from_world();
    }
    assign(ent);
    if world_present {
        add_to_world();
    }
    true
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_front_clamps_and_consumes() {
        let mut st = StepState { pending_bytes: 5000, ..Default::default() };
        let mut consumed = (0, 0);
        step_simulation_front(&mut st, 100, &mut |rem, cnt| consumed = (rem, cnt), &mut || {}, &mut || {}, &mut |_| {});
        // 0xbb8=3000 に切り、count=min(3000,100)=100、remaining=2900
        assert_eq!(consumed, (2900, 100));
        assert_eq!(st.pending_bytes, 2900);
        assert!(st.processed_flag);
    }
    #[test]
    fn reassign_only_when_different() {
        let mut assigned = 0usize;
        let r = reassign_action_entity(true, 3, Some(9), true, &mut || {}, &mut |e| assigned = e, &mut || {}, &mut || {});
        assert!(r && assigned == 9);
        let r2 = reassign_action_entity(true, 9, Some(9), true, &mut || {}, &mut |_| {}, &mut || {}, &mut || {});
        assert!(!r2);
    }
    #[test]
    fn constraint_items_literals() {
        let items = constraint_string_items(true, 0.5, -0.5, 2.0, true);
        assert_eq!(items.len(), 9);
        assert!((items[5].1.unwrap() - 28.64788818359375).abs() < 1e-4);
        assert_eq!(items[8].0, "Motor=Active");
    }
}
