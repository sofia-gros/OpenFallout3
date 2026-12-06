//! 参照取得・解放・値の選択と計算の処理。
//! 条件の評価順序と解放の順序は正典どおりに保つ。

/// 内部オブジェクト（3 語 + 部分値）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InnerObject {
    /// 先頭 3 語。
    pub words: [i32; 3],
    /// オフセット 0x0c の部分値。
    pub sub_at_0x0c: i32,
}

/// 内部オブジェクトへの参照を持つ保持者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InnerHolder {
    /// 内部オブジェクト（なしは空）。
    pub inner: Option<InnerObject>,
}

impl InnerHolder {
    /// 内部オブジェクトがあれば、その部分値への参照を返す。
    pub fn sub_reference(&self) -> Option<&i32> {
        self.inner.as_ref().map(|inner| &inner.sub_at_0x0c)
    }
}

/// 候補が現在の対象か、もう一方の対象と同一かを判定する。
/// 候補が空なら偽。比較はポインタ同一性。
pub fn is_current_or_alternate(candidate: usize, current: usize, alternate: usize) -> bool {
    if candidate == 0 {
        return false;
    }
    candidate == current || candidate == alternate
}

/// 大域の現在値から自分の時刻フィールドを引いた差が、
/// 大域の基準値未満なら真。
pub fn difference_below_threshold(global_current: f32, own_time_field: f32, threshold: f32) -> bool {
    let difference = global_current - own_time_field;
    difference < threshold
}

/// 値フィールドと大域値を持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GlobalAssignRecord {
    /// オフセット 0x210 の小数。
    pub value_at_0x210: f32,
}

impl GlobalAssignRecord {
    /// 引数の値が 0 でなければ何もしない。0 なら大域値を書く。
    pub fn assign_global_when_zero(&mut self, value: u8, global_value: f32) {
        if value != 0 {
            return;
        }
        self.value_at_0x210 = global_value;
    }
}

/// ポインタフィールド（0x184）を持つ所有者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PointerOwner184 {
    /// オフセット 0x184 のポインタ値（0 は空）。
    pub pointer_at_0x184: usize,
}

impl PointerOwner184 {
    /// 保持ポインタを解放し、0 を書く。
    pub fn release_and_clear(&mut self, release: &mut dyn FnMut(usize)) {
        release(self.pointer_at_0x184);
        self.pointer_at_0x184 = 0;
    }
    /// 保持ポインタを解放し、新しいポインタを書く。
    pub fn release_and_replace(&mut self, new_pointer: usize, release: &mut dyn FnMut(usize)) {
        release(self.pointer_at_0x184);
        self.pointer_at_0x184 = new_pointer;
    }
}

/// 値フィールド（0xbc）を持つ所有者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValueOwnerBc {
    /// オフセット 0xbc の値。
    pub value_at_0xbc: i32,
}

impl ValueOwnerBc {
    /// 値をポインタとして解放し、0 を書く。
    pub fn release_value_and_clear(&mut self, release: &mut dyn FnMut(usize)) {
        release(self.value_at_0xbc as usize);
        self.value_at_0xbc = 0;
    }
}

/// 対応表引き: 行動者の識別子を 32 ビットへ切り詰めてキーにし、
/// 引けた場合は得た配列を返す。
pub fn lookup_target_array(
    actor_id: usize,
    lookup: &mut dyn FnMut(u32, &mut Option<usize>) -> bool,
) -> Option<usize> {
    let mut array: Option<usize> = None;
    if lookup(actor_id as u32, &mut array) {
        return array;
    }
    None
}

/// ビット表の適用: 記述子表のバイト（添字 × 8 の位置）が立っていれば
/// 語へビットを立てる。立っていなければビット番号そのものを書く。
pub fn apply_described_bit(words: &mut [i32], index: i32, bit: i32, table: &[u8]) {
    if table[(index * 8) as usize] != 0 {
        words[index as usize] |= 1 << bit;
    } else {
        words[index as usize] = bit;
    }
}

/// 記述子つきの値判定: 記述子が立っていればビットの有無を、
/// 落ちていれば値の一致を返す。
pub fn check_described_value(values: &[u32], index: i32, value: i32, descriptors: &[bool]) -> bool {
    if descriptors[index as usize] {
        (values[index as usize] & (1u32 << value)) != 0
    } else {
        values[index as usize] == value as u32
    }
}

/// 混合データ（フラグと下限・上限）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BlendData {
    /// オフセット 0x01 のフラグ。
    pub flag_at_0x01: u8,
    /// オフセット 0x18 の下限。
    pub low_at_0x18: f32,
    /// オフセット 0x1c の上限。
    pub high_at_0x1c: f32,
}

/// フラグが立っていれば上限 + 大域定数。落ちていれば
/// （上限 − 下限）× 0.75 + 下限。
pub fn blended_value(data: &BlendData, global_constant: f32) -> f32 {
    if data.flag_at_0x01 != 0 {
        return data.high_at_0x1c + global_constant;
    }
    (data.high_at_0x1c - data.low_at_0x18) * 0.75 + data.low_at_0x18
}

/// 種別フィールド（0x14）を持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KindRecord {
    /// オフセット 0x14 の種別。
    pub kind_at_0x14: i32,
}

/// レコードを得て、その種別が 15、6、0 のいずれでもなければ
/// 基準値 + 大域定数を返す。そうでなければ基準値。
pub fn value_with_kind_adjustment(
    obtain: &mut dyn FnMut() -> Option<KindRecord>,
    base_value: f32,
    global_constant: f32,
) -> f32 {
    if let Some(record) = obtain() {
        let kind = record.kind_at_0x14;
        if kind != 15 && kind != 6 && kind != 0 {
            return base_value + global_constant;
        }
    }
    base_value
}

/// 値ペア（0x18 と 0x1c）を持つデータ。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ValuePairData {
    /// オフセット 0x18 の値。
    pub value_at_0x18: f32,
    /// オフセット 0x1c の値。
    pub value_at_0x1c: f32,
}

/// 自分のフラグが立っていればデータの 0x1c を返す。
/// 落ちていれば、データがあれば 0x18 × 大域倍精度値を小数で、
/// なければ 0.0 を返す。
pub fn select_pair_value(
    data: Option<&ValuePairData>,
    global_factor: f64,
    own_flag: &mut dyn FnMut() -> bool,
) -> f32 {
    if own_flag() {
        return data.unwrap().value_at_0x1c;
    }
    match data {
        Some(data) => (data.value_at_0x18 as f64 * global_factor) as f32,
        None => 0.0,
    }
}

/// 角度チェック: 有効な場合、時刻 − 角度が制限（倍精度比較）を
/// 超えれば不成立。そうでなければ格納値を出力へ複写して成立。
/// 無効な場合は不成立。
pub fn check_angle_within(
    active: bool,
    angle: f32,
    stored: &[f32; 3],
    out: &mut [f32; 3],
    time_value: f32,
    limit: f64,
) -> bool {
    if active {
        let delta = time_value - angle;
        if (delta as f64) > limit {
            return false;
        }
        *out = *stored;
        return true;
    }
    false
}



#[cfg(test)]
mod tests {
    use super::*;
    use crate::wv_b19_queries3::*;

    #[test]
    fn sub_reference_and_identity() {
        let holder = InnerHolder { inner: Some(InnerObject { words: [1, 2, 3], sub_at_0x0c: 9 }) };
        assert_eq!(holder.sub_reference(), Some(&9));
        assert_eq!(InnerHolder::default().sub_reference(), None);
        assert!(!is_current_or_alternate(0, 0, 0));
        assert!(is_current_or_alternate(5, 5, 6));
        assert!(is_current_or_alternate(5, 6, 5));
        assert!(!is_current_or_alternate(5, 6, 7));
    }

    #[test]
    fn threshold_and_global_assign() {
        assert!(difference_below_threshold(10.0, 3.0, 8.0));
        assert!(!difference_below_threshold(10.0, 3.0, 7.0));
        let mut record = GlobalAssignRecord::default();
        record.assign_global_when_zero(1, 5.0);
        assert_eq!(record.value_at_0x210, 0.0);
        record.assign_global_when_zero(0, 5.0);
        assert_eq!(record.value_at_0x210, 5.0);
    }

    #[test]
    fn release_orders() {
        let mut released = Vec::new();
        let mut owner = PointerOwner184 { pointer_at_0x184: 77 };
        {
            let mut release = |pointer: usize| released.push(pointer);
            owner.release_and_clear(&mut release);
            assert_eq!(owner.pointer_at_0x184, 0);
            owner.pointer_at_0x184 = 88;
            owner.release_and_replace(99, &mut release);
            assert_eq!(owner.pointer_at_0x184, 99);
        }
        assert_eq!(released, vec![77, 88]);
        let mut value_owner = ValueOwnerBc { value_at_0xbc: 123 };
        let mut released2 = Vec::new();
        {
            let mut release = |pointer: usize| released2.push(pointer);
            value_owner.release_value_and_clear(&mut release);
        }
        assert_eq!(released2, vec![123]);
        assert_eq!(value_owner.value_at_0xbc, 0);
    }

    #[test]
    fn lookup_and_described_bits() {
        let mut lookup = |key: u32, out: &mut Option<usize>| { assert_eq!(key, 5u32); *out = Some(42); true };
        assert_eq!(lookup_target_array(0x1_0000_0005usize, &mut lookup), Some(42));
        let mut miss = |_: u32, _: &mut Option<usize>| false;
        assert_eq!(lookup_target_array(7, &mut miss), None);
        let mut words = [0i32; 2];
        let table = [1u8; 16];
        apply_described_bit(&mut words, 1, 3, &table);
        assert_eq!(words[1], 8);
        let zero_table = [0u8; 16];
        apply_described_bit(&mut words, 0, 3, &zero_table);
        assert_eq!(words[0], 3);
        assert!(check_described_value(&[0b100], 0, 2, &[true]));
        assert!(!check_described_value(&[0b100], 0, 1, &[true]));
        assert!(check_described_value(&[7], 0, 7, &[false]));
    }

    #[test]
    fn blend_and_kind_values() {
        let flagged = BlendData { flag_at_0x01: 1, low_at_0x18: 10.0, high_at_0x1c: 20.0 };
        assert_eq!(blended_value(&flagged, 0.5), 20.5);
        let plain = BlendData { flag_at_0x01: 0, low_at_0x18: 10.0, high_at_0x1c: 20.0 };
        assert_eq!(blended_value(&plain, 0.5), 17.5);
        let mut kind7 = || Some(KindRecord { kind_at_0x14: 7 });
        assert_eq!(value_with_kind_adjustment(&mut kind7, 10.0, 0.25), 10.25);
        let mut kind6 = || Some(KindRecord { kind_at_0x14: 6 });
        assert_eq!(value_with_kind_adjustment(&mut kind6, 10.0, 0.25), 10.0);
        let mut none = || None;
        assert_eq!(value_with_kind_adjustment(&mut none, 10.0, 0.25), 10.0);
    }

    #[test]
    fn select_pair_and_radius_and_write() {
        let data = ValuePairData { value_at_0x18: 4.0, value_at_0x1c: 9.0 };
        let mut flag_on = || true;
        assert_eq!(select_pair_value(Some(&data), 2.0, &mut flag_on), 9.0);
        let mut flag_off = || false;
        assert_eq!(select_pair_value(Some(&data), 2.0, &mut flag_off), 8.0);
        assert_eq!(select_pair_value(None, 2.0, &mut flag_off), 0.0);
        assert_eq!(combined_radius(3.0, None), 3.0);
        assert_eq!(combined_radius(3.0, Some(1.5)), 4.5);
        let mut written = Vec::new();
        {
            let mut write = |value: &f32, size: u32, _: i32| written.push((*value, size));
            write_adjusted_value(5.0, 10.0, 1.0, 2.0, &mut write);
            write_adjusted_value(50.0, 10.0, 1.0, 2.0, &mut write);
        }
        assert_eq!(written, vec![(3.0, 4), (50.0, 4)]);
    }

    #[test]
    fn scaled_value_branches() {
        let base = ScaledFields { flags: 0, value_at_0x64: 2.0, value_at_0x68: 3.0, value_at_0x6c: 7.0 };
        assert_eq!(scaled_value(&base, 4.0, 0.5), 16.0);
        assert_eq!(scaled_value(&base, 0.0, 0.5), 9.0);
        let flagged = ScaledFields { flags: 1, ..base };
        assert_eq!(scaled_value(&flagged, 4.0, 0.5), 7.0);
        let unit = ScaledFields { flags: 1 << 17, value_at_0x64: 0.0, ..base };
        assert_eq!(scaled_value(&unit, 4.0, 2.0), 8.0);
        let dead = ScaledFields { flags: 0, value_at_0x64: 0.0, ..base };
        assert_eq!(scaled_value(&dead, 4.0, 0.5), 7.0);
    }

    #[test]
    fn action_allowed_matrix() {
        let mut kind7 = || 7;
        let mut kind3 = || 3;
        assert!(is_action_allowed(1, 2, 0, None, &mut kind7));
        assert!(is_action_allowed(2, 2, 1, Some(&ActorMode { mode: 3 }), &mut kind7));
        assert!(!is_action_allowed(2, 2, 1, Some(&ActorMode { mode: 5 }), &mut kind7));
        assert!(is_action_allowed(2, 2, 1, Some(&ActorMode { mode: 5 }), &mut kind3));
        assert!(is_action_allowed(2, 2, 0, Some(&ActorMode { mode: 5 }), &mut kind7));
    }

    #[test]
    fn angle_check_and_callback_owner() {
        let mut out = [0.0; 3];
        assert!(check_angle_within(true, 1.0, &[5.0, 6.0, 7.0], &mut out, 2.0, 2.0));
        assert_eq!(out, [5.0, 6.0, 7.0]);
        assert!(!check_angle_within(true, 1.0, &[5.0, 6.0, 7.0], &mut out, 5.0, 2.0));
        assert!(!check_angle_within(false, 1.0, &[5.0, 6.0, 7.0], &mut out, 2.0, 2.0));
        let mut owner = CallbackOwner { entries: vec![CallbackEntry { value: 1 }, CallbackEntry { value: 2 }], count: 2, ..Default::default() };
        let events = std::cell::RefCell::new(Vec::new());
        {
            let mut enter = || events.borrow_mut().push("enter");
            let mut leave = || events.borrow_mut().push("leave");
            let mut apply = |id: usize, _: &mut CallbackOwner| events.borrow_mut().push(if id == 9 { "apply" } else { "?" });
            let mut value_of = |_: usize| 33;
            set_owner_callback(&mut owner, 9, &mut enter, &mut leave, &mut apply, &mut value_of, 4.5);
        }
        assert_eq!(*events.borrow(), vec!["enter", "apply", "leave"]);
        assert_eq!(owner.entries.iter().map(|e| e.value).collect::<Vec<_>>(), vec![0, 0]);
        assert_eq!((owner.value, owner.time, owner.active), (33, 4.5, true));
        let mut noop_enter = || panic!("no guard for empty");
        let mut noop_leave = || panic!("no guard for empty");
        let mut noop_apply = |_: usize, _: &mut CallbackOwner| panic!("no apply for empty");
        let mut noop_value = |_: usize| panic!("no value for empty");
        set_owner_callback(&mut owner, 0, &mut noop_enter, &mut noop_leave, &mut noop_apply, &mut noop_value, 0.0);
        assert!(!owner.active);
    }

    #[test]
    fn pool_distribution() {
        let mut count = 0u32;
        let records = [RecordSource { object: 1 }, RecordSource { object: 2 }, RecordSource { object: 3 }];
        let mut first_pool: Vec<PoolEntry> = Vec::new();
        let mut second_pool: Vec<PoolEntry> = Vec::new();
        {
            let mut info = |object: usize| match object {
                1 => (false, 1.0, 2.0),
                2 => (false, 3.0, 2.0),
                _ => (true, 0.0, 0.0),
            };
            let mut reserve_first = |pool: &mut Vec<PoolEntry>| { pool.push(PoolEntry::default()); pool.len() - 1 };
            let mut reserve_second = |pool: &mut Vec<PoolEntry>| { pool.push(PoolEntry::default()); pool.len() - 1 };
            distribute_records_to_pools(&mut count, &records, &mut first_pool, &mut second_pool, &mut info, &mut reserve_first, &mut reserve_second);
        }
        assert_eq!(count, 2);
        assert_eq!(first_pool, vec![PoolEntry { object: 1, index: 0 }]);
        assert_eq!(second_pool, vec![PoolEntry { object: 2, index: 1 }]);
    }
}
