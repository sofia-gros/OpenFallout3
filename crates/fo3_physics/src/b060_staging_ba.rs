//! ステージング領域 BA の下書き（フィールド参照・スケール更新・曲線サンプリング・リンク操作・生成）。
//! 配置先: crates/fo3_physics/src/b060_staging_ba.rs

/// +0x90 フィールドを持つ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Field90<T: Copy> {
    /// +0x90 の値。
    pub field90: T,
}

/// +0x90 フィールドをそのまま返す（G347:42）。
pub fn field_at_90<T: Copy>(obj: &Field90<T>) -> T {
    obj.field90
}

/// スケール済み値を持つ対象。
#[derive(Clone, Copy, Debug, Default)]
pub struct ScaledValue {
    /// +0xB0 の値。
    pub scaled: f32,
}

/// スケール済み値を更新する（G347:47）: (第1定数 / 第2定数) * 第3定数を書き、常に真を返す。定数はシーム引数。
pub fn update_scaled_value(obj: &mut ScaledValue, c1: f32, c2: f32, c3: f32) -> bool {
    obj.scaled = (c1 / c2) * c3;
    true
}

/// 累積曲線の点。
#[derive(Clone, Copy, Debug)]
pub struct CurvePoint {
    /// 累積確率。
    pub cumulative: f32,
    /// 値。
    pub value: f32,
}

/// 曲線サンプリング（G347:48）。乱数源はシーム引数（0 以上 1 未満の単位乱数）。
/// 単位乱数が 0.5 以上なら曲線をそのまま引き、未満なら 1 から引いた側を引いて反転する。
/// 引き当てた値に偏差を掛けて平均を加える。
/// 注: 曲線の先頭で累積が既に乱数以上だった場合、原典は添字 -1 を参照する未定義動作のため対象外。
pub fn sample_curve(unit_rand: f32, curve: &[CurvePoint], mean: f32, deviation: f32) -> f32 {
    let mut i = 0usize;
    let value: f32;
    if unit_rand >= 0.5 {
        while curve[i].cumulative < unit_rand {
            i += 1;
        }
        value = curve[i.saturating_sub(1)].value;
    } else {
        let r = 1.0 - unit_rand;
        while curve[i].cumulative < r {
            i += 1;
        }
        value = 1.0 - curve[i.saturating_sub(1)].value;
    }
    value * deviation + mean
}

/// 状態バイトを持つ対象。
#[derive(Clone, Copy, Debug, Default)]
pub struct StateByte {
    /// +0x02 の状態。
    pub state02: u8,
    /// +0x5C の値。
    pub byte5c: u8,
}

/// 状態を設定する（G347:58）。
pub fn set_state02(obj: &mut StateByte, state: u8) {
    obj.state02 = state;
}

/// +0x5C へ値を書く（G347:63）。
pub fn set_byte5c(obj: &mut StateByte, value: u8) {
    obj.byte5c = value;
}

/// ゲート評価（G347:66）。等値条件群は結果に影響せず、フラグが非ゼロなら 1、
/// そうでなければ末尾の閾値条件（正の値があるか）で 1 か 0 を返す。
pub fn evaluate_gate(flag_nonzero: bool, threshold_positive: bool) -> i32 {
    if flag_nonzero {
        return 1;
    }
    if !threshold_positive {
        return 0;
    }
    1
}

/// テーブル参照（G347:70）: 固定テーブルを 1 始まりの添字で引く。
pub fn table_value(index: i32) -> i32 {
    const TABLE: [i32; 11] = [1, 0, 2, 3, 6, 7, 8, 9, 4, 5, 10];
    TABLE[(index - 1) as usize]
}

/// 仮想スロット 0x98 へ引数を転送する（G347:84）。転送先はシーム。
pub fn forward_to_slot98(arg: i32, sink: impl FnOnce(i32)) {
    sink(arg);
}

/// 値を保持する対象群。
#[derive(Clone, Copy, Debug, Default)]
pub struct ValueHolder {
    /// そのまま返す値。
    pub value: i32,
    /// +0x7C の値。
    pub value7c: i32,
    /// +0x88 の値。
    pub value88: i32,
    /// +0x8C の値。
    pub value8c: u16,
    /// 参照対象があるか。
    pub has_ref: bool,
}

/// そのまま値を返す（G347:111）。
pub fn cpu_value(obj: &ValueHolder) -> i32 {
    obj.value
}

/// +0x7C へ値を書く（G347:112）。
pub fn set_value7c(obj: &mut ValueHolder, value: i32) {
    obj.value7c = value;
}

/// +0x8C を返す（G347:159）。
pub fn value8c(obj: &ValueHolder) -> u16 {
    obj.value8c
}

/// +0x88 を返す（G347:164）。
pub fn value88(obj: &ValueHolder) -> i32 {
    obj.value88
}

/// 参照対象を設定する（G347:163）。
pub fn set_ref_object(obj: &mut ValueHolder, has_ref: bool) {
    obj.has_ref = has_ref;
}

/// リンク先ノード（+0x08 の値と +0x0C の 2 バイト値）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinkedNode {
    /// +0x08 の値（識別子として扱う）。
    pub field08: usize,
    /// +0x0C の値。
    pub field0c: u16,
}

/// リンクを持つ対象（リンクは +0x84 または +0x104 のどちらか）。
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkedHolder {
    /// +0x80 の値。
    pub field80: i32,
    /// リンク先。
    pub linked: Option<LinkedNode>,
}

/// +0x80 へ値を書く（G347:158）。
pub fn set_field80(obj: &mut LinkedHolder, a: i32) {
    obj.field80 = a;
}

/// リンク先の +0x0C を返す（G347:161 / G347:178 共通形）。リンクが無ければ 0。
pub fn linked_field0c(obj: &LinkedHolder) -> u32 {
    obj.linked.map(|p| p.field0c as u32).unwrap_or(0)
}

/// リンク先へ値と 2 バイト値を書き、リンク先の有無を返す（G347:162 / G347:179 共通形）。
pub fn set_linked(obj: &mut LinkedHolder, value: usize, short_value: u16) -> bool {
    if let Some(p) = &mut obj.linked {
        p.field08 = value;
        p.field0c = short_value;
        return true;
    }
    false
}

/// 生成される対象（G347:188）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Constructed {
    /// 仮想表識別子（シーム）。
    pub vtable_id: u32,
    /// +0x7C（初期 0）。
    pub field7c: i32,
    /// +0x58（初期 0x10）。
    pub field58: i32,
    /// +0x1C（初期 3）。
    pub field1c: i32,
}

/// 生成する（G347:188）: 基底初期化シームを呼んでから各フィールドの初期値を書く。
pub fn construct_4080(vtable_id: u32, base_init: impl FnOnce()) -> Constructed {
    base_init();
    Constructed {
        vtable_id,
        field7c: 0,
        field58: 0x10,
        field1c: 3,
    }
}

/// 霧プロパティの複製（G347:207）: 新規に作り、メンバ複写シームを呼んで返す。
pub fn clone_fog<T: Default>(copy: impl FnOnce(&mut T)) -> T {
    let mut new_instance = T::default();
    copy(&mut new_instance);
    new_instance
}
