//! コールバックの設定とレコードのプール配分。
//! 評価と書き込みの順序は正典どおりに保つ。
/// コールバック所有者のエントリ値。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CallbackEntry {
    /// 値（オフセット 0x04）。
    pub value: i32,
}

/// コールバック所有者。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CallbackOwner {
    /// エントリ群。
    pub entries: Vec<CallbackEntry>,
    /// 件数。
    pub count: u32,
    /// コールバックの識別子（0 は空）。
    pub callback: usize,
    /// 値。
    pub value: i32,
    /// 時刻。
    pub time: f32,
    /// 有効フラグ。
    pub active: bool,
}

/// コールバックの設定: 識別子を書き、有効な場合は局所ガードの
/// 内側で全エントリの値を 0 にし（件数を後減算するループ）、
/// 適用し、値と時刻を取り、有効フラグを立てる。
/// 空の場合は有効フラグを落とすだけ。
#[allow(clippy::too_many_arguments)]
pub fn set_owner_callback(
    owner: &mut CallbackOwner,
    callback_id: usize,
    guard_enter: &mut dyn FnMut(),
    guard_leave: &mut dyn FnMut(),
    apply: &mut dyn FnMut(usize, &mut CallbackOwner),
    value_of: &mut dyn FnMut(usize) -> i32,
    time_value: f32,
) {
    owner.callback = callback_id;
    if callback_id != 0 {
        guard_enter();
        let mut remaining = owner.count;
        if remaining > 0 {
            let mut index: usize = 0;
            loop {
                owner.entries[index].value = 0;
                index += 1;
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        apply(callback_id, owner);
        owner.value = value_of(callback_id);
        owner.time = time_value;
        owner.active = true;
        guard_leave();
    } else {
        owner.active = false;
    }
}

/// 配分プールのエントリ。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PoolEntry {
    /// 対象の識別子（0 は空）。
    pub object: usize,
    /// 元の添字。
    pub index: u32,
}

/// レコード供給元。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RecordSource {
    /// 対象の識別子。
    pub object: usize,
}

/// レコード群を 2 つのプールへ配分する: 除外でないレコードごとに
/// 所有者の件数を増やし、詳細値 a が b より大なら第 2 プール、
/// そうでなければ第 1 プールへ、対象と添字を書き込む。
#[allow(clippy::too_many_arguments)]
pub fn distribute_records_to_pools(
    owner_count: &mut u32,
    records: &[RecordSource],
    first_pool: &mut Vec<PoolEntry>,
    second_pool: &mut Vec<PoolEntry>,
    info_of: &mut dyn FnMut(usize) -> (bool, f32, f32),
    reserve_first: &mut dyn FnMut(&mut Vec<PoolEntry>) -> usize,
    reserve_second: &mut dyn FnMut(&mut Vec<PoolEntry>) -> usize,
) {
    for i in 0..records.len() {
        let object = records[i].object;
        let (excluded, detail_a, detail_b) = info_of(object);
        if !excluded {
            *owner_count += 1;
            if detail_a > detail_b {
                let slot = reserve_second(second_pool);
                second_pool[slot].object = object;
                second_pool[slot].index = i as u32;
            } else {
                let slot = reserve_first(first_pool);
                first_pool[slot].object = object;
                first_pool[slot].index = i as u32;
            }
        }
    }
}

/// 拡縮対象のフィールド一式。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScaledFields {
    /// フラグビット群。
    pub flags: u32,
    /// オフセット 0x64 の値。
    pub value_at_0x64: f32,
    /// オフセット 0x68 の値。
    pub value_at_0x68: f32,
    /// オフセット 0x6c の値。
    pub value_at_0x6c: f32,
}

/// 拡縮値の計算: フラグ bit0 が立っていれば 0x6c を返す。
/// そうでなければ分母 d（bit17 が立っていれば 1.0、そうでなければ
/// 0x64 で、0 以下なら 0x6c を返す）を大域倍率で拡縮し、
/// 引数 v が 0 なら 0x68 で置き換えて v × v ÷ d を返す。
pub fn scaled_value(fields: &ScaledFields, value: f32, global_factor: f32) -> f32 {
    let result = fields.value_at_0x6c;
    if fields.flags & 1 != 0 {
        return result;
    }
    let mut denominator: f32;
    if (fields.flags >> 17) & 1 != 0 {
        denominator = 1.0;
    } else {
        denominator = fields.value_at_0x64;
        if denominator <= 0.0 {
            return result;
        }
    }
    denominator = global_factor * denominator;
    let mut value = value;
    if value == 0.0 {
        value = fields.value_at_0x68;
    }
    value * value / denominator
}

/// 行動者のモード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActorMode {
    /// モード値。
    pub mode: i32,
}

/// 許可判定: 値とキーが違えば即座に許可。等しく、件数が正で、
/// 関連行動者の種別が 7 で、そのモードが 3 でも 4 でもない場合だけ
/// 不許可になる。
pub fn is_action_allowed(
    value: u32,
    key: u32,
    count: u32,
    actor: Option<&ActorMode>,
    kind_of_actor: &mut dyn FnMut() -> i32,
) -> bool {
    if value != key {
        return true;
    }
    let mut allowed = true;
    if count > 0 {
        if let Some(actor) = actor {
            if kind_of_actor() == 7 {
                let mode = actor.mode;
                if mode != 3 && mode != 4 {
                    allowed = false;
                }
            }
        }
    }
    allowed
}

/// 2 つの半径の合成: 1 つ目を取り、2 つ目があればその半径を加える。
pub fn combined_radius(first_radius: f32, second_radius: Option<f32>) -> f32 {
    let mut radius = first_radius;
    if let Some(second) = second_radius {
        radius += second;
    }
    radius
}

/// 値の書き出し: 値が上限未満かつ下限より大なら大域時刻を引いた
/// 値を、そうでなければ値そのものを、4 バイトで書き出す。
/// 比較は倍精度で行う。
pub fn write_adjusted_value(
    value: f32,
    upper: f64,
    lower: f64,
    time_value: f32,
    write: &mut dyn FnMut(&f32, u32, i32),
) {
    let mut output = value;
    if (value as f64) < upper && (value as f64) > lower {
        output -= time_value;
    }
    write(&output, 4, 0);
}
