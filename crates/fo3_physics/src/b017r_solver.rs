//! チャンネル値コピー、ヤコビアン配置計算、スカラー演算、制約・作用まわりの下書き。

/// チャンネル値の元データ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelSource {
    /// モードビット列。
    pub modes: u32,
    /// チャンネルごとの 2 値。
    pub channels: [[f32; 2]; 4],
}

/// チャンネル値の行き先。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ChannelDest {
    /// チャンネルごとの値。
    pub values: [f32; 4],
}

/// モードの 2 ビットが 1 のとき第 1 値、それ以外は第 2 値をコピーする。
pub fn copy_channel_value(index: usize, channel: usize, sources: &[ChannelSource], dests: &mut [ChannelDest]) {
    let source = &sources[index];
    let mode = (source.modes >> (channel * 2)) & 3;
    let value = if mode == 1 {
        source.channels[channel][0]
    } else {
        source.channels[channel][1]
    };
    dests[index].values[channel] = value;
}

/// 要素数から 16 を加えた配置サイズを返す。
pub fn jacobian_schema_size(arg: u32) -> i32 {
    (arg + 16) as i32
}

/// オブジェクトのデータ先頭への参照を返す。
pub fn jacobian_data_ptr<T>(object: &T) -> &T {
    object
}

/// 基準位置から要素番号ぶんずらした位置を返す（要素ピッチ 144 バイト相当を要素数で表す）。
pub fn jacobian_element_offset(index: i32) -> usize {
    0x20 + ((index * 9) << 4) as usize
}

/// 基準位置そのもの（先頭オフセット 0x20）を返す。
pub fn jacobian_base_offset() -> usize {
    0x20
}

/// 1 バイトをコピーして行き先を返す。
pub fn copy_one_byte(dst: &mut u8, src: u8) -> &mut u8 {
    *dst = src;
    dst
}

/// 符号付きインデックスでテーブルを引く。
pub fn solver_table_lookup(table: &[i32; 256], index: i8) -> i32 {
    table[index as u8 as usize]
}

/// スカラー減算（最下位成分だけを引き、他成分は左辺のまま）。
pub fn subtract_scalar(left: [f32; 4], right: [f32; 4]) -> [f32; 4] {
    [left[0] - right[0], left[1], left[2], left[3]]
}

/// スカラー加算（最下位成分だけを足し、他成分は左辺のまま）。
pub fn add_scalar(left: [f32; 4], right: [f32; 4]) -> [f32; 4] {
    [left[0] + right[0], left[1], left[2], left[3]]
}

/// エンティティ参照を持つ単項作用ヘルパー。
pub struct UnaryActionHelper<'a, E, W> {
    /// 現在のエンティティ。
    pub entity: Option<E>,
    /// 所属ワールド（シーム）。
    pub world: Option<&'a mut W>,
    /// ワールドから外すシーム。
    pub remove_from_world: &'a dyn Fn(&mut W, &E),
    /// ワールドへ加えるシーム。
    pub add_to_world: &'a dyn Fn(&mut W, &E),
    /// 参照を解放するシーム。
    pub release: &'a dyn Fn(&E),
    /// 参照を保持するシーム。
    pub retain: &'a dyn Fn(&E),
}

/// エンティティ差し替え: 旧を外して解放し、新を保持して加える。
pub fn set_unary_action_entity<E, W>(helper: &mut UnaryActionHelper<'_, E, W>, entity: E) {
    if let Some(old) = helper.entity.take() {
        if let Some(world) = helper.world.as_deref_mut() {
            (helper.remove_from_world)(world, &old);
        }
        (helper.release)(&old);
        helper.entity = None;
    }
    (helper.retain)(&entity);
    helper.entity = Some(entity);
    if let (Some(world), Some(current)) = (helper.world.as_deref_mut(), helper.entity.as_ref()) {
        (helper.add_to_world)(world, current);
    }
}

/// 対象があれば処理シームを呼ぶ（エンティティ除去コールバック）。
pub fn entity_removed_callback<T>(target: Option<&T>, process: &dyn Fn(&T)) {
    if let Some(target) = target {
        process(target);
    }
}

/// 全要素を順に走査し、存在するものだけ処理する。
pub fn iterate_all_elements<T>(elements: &[Option<T>], process: &dyn Fn(&T)) {
    for element in elements {
        if let Some(element) = element {
            process(element);
        }
    }
}

/// 2 つの回転が直交かを epsilon 0.001 で判定し、両方の論理積を返す。
pub fn rotational_is_valid(
    is_orthonormal_a: &dyn Fn(f32) -> bool,
    is_orthonormal_b: &dyn Fn(f32) -> bool,
) -> bool {
    is_orthonormal_a(0.001) && is_orthonormal_b(0.001)
}

/// bool を 4 ビット左シフトしたバイトとして書く（ラグドール制限のフラグ）。
pub fn ragdoll_set_flag_byte(value: bool) -> u8 {
    ((if value { 1u8 } else { 0u8 }) << 4) as u8
}

/// ラグドール制限の妥当性チェック入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RagdollValidityInput {
    /// 回転 A が直交か。
    pub rotation_a_orthonormal: bool,
    /// 回転 B が直交か。
    pub rotation_b_orthonormal: bool,
    /// 円錐最小角。
    pub cone_min: f32,
    /// 円錐最小角の期待定数（シーム）。
    pub cone_min_expected: f32,
    /// 円錐最大角。
    pub cone_max: f32,
    /// 円錐最大角の上限定数（シーム）。
    pub cone_max_limit: f32,
    /// 平面最小角。
    pub plane_min: f32,
    /// 平面最大角。
    pub plane_max: f32,
    /// ねじれ最小角。
    pub twist_min: f32,
    /// ねじれ最大角。
    pub twist_max: f32,
}

/// 短絡評価の順序を保って妥当性を組み立てる。
pub fn ragdoll_is_valid(input: &RagdollValidityInput) -> bool {
    let mut out = input.rotation_a_orthonormal;
    out = out && input.rotation_b_orthonormal;
    out = out && (input.cone_min == input.cone_min_expected);
    out = out && (input.cone_max >= 0.0);
    out = out && (input.cone_max < input.cone_max_limit);
    out = out && (input.plane_min <= input.plane_max);
    out = out && (input.twist_min <= input.twist_max);
    out
}

/// 空配列の後方走査でゼロ要素を取り除く。
pub fn cleanup_null_entries(array: &mut Vec<i32>) {
    let mut i = array.len() as i32 - 1;
    while i >= 0 {
        if array[i as usize] == 0 {
            array.remove(i as usize);
        }
        i -= 1;
    }
}

/// モードで分岐するディスパッチ。
pub fn dispatch_by_mode(
    mode: u32,
    call_default: &mut dyn FnMut(i32, i32, i32),
    call_owner: &mut dyn FnMut(),
) {
    match mode {
        0 | 1 => call_default(7, 1, 0),
        2 => call_owner(),
        _ => {}
    }
}

/// カウンタを増やして値を書く。
#[derive(Debug, PartialEq, Default)]
pub struct ConstraintCounter {
    /// カウンタ。
    pub count: i32,
    /// 値。
    pub value: i32,
}

/// 増やして書く。
pub fn update_constraint(counter: &mut ConstraintCounter, v: i32) {
    counter.count += 1;
    counter.value = v;
}

/// 減らして書く。
pub fn decrement_constraint(counter: &mut ConstraintCounter, v: i32) {
    counter.count -= 1;
    counter.value = v;
}

/// フラグ書き込み: 対象があればそのフラグへ、なければ自身のフラグへ書く。
pub fn set_island_flags(
    target_flags: Option<&mut u8>,
    own_flags: &mut u32,
    flags: u32,
) {
    if let Some(target) = target_flags {
        *target |= flags as u8;
    } else {
        *own_flags |= flags;
    }
}

/// ノードが未使用かつ有効なら 2 つのプール要素を解放してゼロにする。
pub fn free_mopp_item(
    flag: bool,
    enabled: bool,
    first: &mut u64,
    second: &mut u64,
    free: &mut dyn FnMut(u64),
) {
    if !flag && enabled {
        free(*first);
        free(*second);
        *first = 0;
        *second = 0;
    }
}

/// 終了処理: 本体破棄シームを呼び、フラグ 1 のときだけ解放シームを呼んで自身を返す。
pub fn destroy_with_flag(flag: u32, destroy: &mut dyn FnMut(), release: &mut dyn FnMut()) -> bool {
    destroy();
    if flag & 1 != 0 {
        release();
    }
    true
}

/// 整数配列のコピー（容量不足時はシームで確保し直してから要素を複写する）。
pub fn copy_int_array(
    dest_data: &mut Vec<i32>,
    dest_capacity_state: &mut u32,
    source: &[i32],
    alloc: &mut dyn FnMut(usize) -> Vec<i32>,
) {
    let capacity = *dest_capacity_state & 0x3FFF_FFFF;
    if (capacity as usize) < source.len() {
        if *dest_capacity_state & 0x8000_0000 == 0 {
            // 解放は確保シーム側の責務とする。
        }
        let bytes = source.len() * 4;
        *dest_data = alloc(bytes);
        *dest_capacity_state = (bytes / 4) as u32;
    }
    dest_data.clear();
    dest_data.extend_from_slice(source);
}
