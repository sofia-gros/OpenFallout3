//! リスト形状の要素アクセス、サンプリング高さ場の転送、最小値更新の下書き。

/// 16 バイト stride のレコード列から形状ポインタ相当の値を読む（レコード先頭フィールド）。
pub fn list_shape_at(records: &[[u64; 2]], index: usize) -> u64 {
    records[index][0]
}

/// 16 バイト stride のレコード列から要素値を読む（オフセット 4 相当のフィールド）。
pub fn list_element_at(records: &[[i32; 4]], index: usize) -> i32 {
    records[index][1]
}

/// 子形状テーブル（16 バイト stride、オフセット 4 相当）へ形状を書く。
pub fn set_child_shape(records: &mut [[u64; 2]], index: usize, shape: u64) {
    // トレースでは 2 番目のスロットへの代入として表れる。
    records[index][1] = shape;
}

/// レイキャスト入力。
pub struct ListRayInput<'a> {
    /// フィルタがあるかどうか。
    pub has_filter: bool,
    /// 子が有効かどうかを返すシーム。
    pub is_child_enabled: &'a dyn Fn(usize) -> bool,
    /// フィルタ判定シーム。
    pub filter_enabled: &'a dyn Fn(usize) -> bool,
    /// 子のレイキャストシーム（当たれば true）。
    pub raycast_child: &'a dyn Fn(usize) -> bool,
}

/// レイキャスト結果。
#[derive(Debug, PartialEq)]
pub struct ListRayOutput {
    /// 形状キー列。
    pub shape_keys: Vec<i32>,
    /// 形状キーインデックス（走査中は増減する）。
    pub shape_key_index: usize,
}

/// 子を順に試し、最後に当たった子の番号をキーへ記録する。当たれば true。
pub fn list_shape_raycast(
    child_count: usize,
    input: &ListRayInput<'_>,
    output: &mut ListRayOutput,
) -> bool {
    output.shape_key_index += 1;
    let mut hit_child: i32 = -1;
    for i in 0..child_count {
        if (input.is_child_enabled)(i) {
            let allowed = if !input.has_filter {
                true
            } else {
                (input.filter_enabled)(i)
            };
            if allowed && (input.raycast_child)(i) {
                hit_child = i as i32;
            }
        }
    }
    output.shape_key_index -= 1;
    if hit_child != -1 {
        let idx = output.shape_key_index;
        if output.shape_keys.len() <= idx {
            output.shape_keys.resize(idx + 1, 0);
        }
        output.shape_keys[idx] = hit_child;
    }
    hit_child != -1
}

/// 収集器つき転送で当たったかどうかを返す。
pub fn sampled_heightfield_cast(
    has_hit: bool,
    forward: &mut dyn FnMut(),
) -> bool {
    forward();
    has_hit
}

/// ローカル構造体（テーブル・第 2 フィールド・元引数参照）を組み立てて転送する。
#[derive(Debug, PartialEq)]
pub struct HeightfieldLocal<'a, Table, Arg> {
    /// テーブル（シーム）。
    pub table: Table,
    /// 元引数の第 2 フィールド。
    pub field: i32,
    /// 元引数への参照。
    pub arg: &'a Arg,
}

/// ローカル構造体で転送する。
pub fn forward_sampled_heightfield_local<Table, Arg>(
    a1: i32,
    a2: i32,
    field: i32,
    arg: &Arg,
    table: Table,
    forward: &mut dyn FnMut(i32, i32, &HeightfieldLocal<'_, Table, Arg>),
) {
    let local = HeightfieldLocal { table, field, arg };
    forward(a1, a2, &local);
}

/// レイ入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayData {
    /// 始点 Y。
    pub y: f32,
    /// 終点 Y。
    pub end_y: f32,
}

/// オフセットつきレイ転送入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffsetRayInput {
    /// 基本レイ。
    pub base: RayData,
    /// 符号反転の元になる値。
    pub offset: f32,
    /// 第 2 の値（そのまま転送）。
    pub second: f32,
    /// 閾値フィールド（0 より大きいとき符号反転）。
    pub threshold: f32,
}

/// 閾値が正ならオフセットの符号を反転し、始点・終点 Y に加えて転送する。
pub fn forward_offset_ray(
    input: &OffsetRayInput,
    forward: &mut dyn FnMut(RayData, f32),
) {
    let mut a = input.offset;
    let mut local = input.base;
    if input.threshold > 0.0 {
        a = -a;
    }
    local.y += a;
    local.end_y += a;
    forward(local, input.second);
}

/// 最小値保持スロット。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinValueSlot {
    /// 4 成分ベクトル。
    pub vector: [f32; 4],
    /// 比較値。
    pub value: f32,
    /// 付帯整数。
    pub extra: i32,
}

/// 最小値更新器。
#[derive(Debug, Clone, PartialEq)]
pub struct MinValueTracker {
    /// 現在の最小値。
    pub current_min: f32,
    /// 保持スロット。
    pub slot: MinValueSlot,
    /// スロット番号列。
    pub slots: Vec<i32>,
    /// 現在のスロット番号。
    pub slot_index: usize,
    /// 更新フラグ。
    pub updated: u8,
}

/// 候補の値が現在値より小さいときだけスロットへ複写し、番号を -1 にしてフラグを立てる。
pub fn update_min_value(tracker: &mut MinValueTracker, candidate: &MinValueSlot) {
    if candidate.value < tracker.current_min {
        tracker.current_min = candidate.value;
        tracker.slot.vector = candidate.vector;
        tracker.slot.value = candidate.value;
        tracker.slot.extra = candidate.extra;
        let idx = tracker.slot_index;
        tracker.slots[idx] = -1;
        tracker.updated = 1;
    }
}
