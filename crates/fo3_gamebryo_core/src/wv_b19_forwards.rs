//! 継ぎ目への転送・連鎖呼び出し・ループ適用の処理。
//! 呼び出しの順序、引数の順序、短絡は正典どおりに保ち、
//! 未確定の呼び先はクロージャの継ぎ目として受ける。

/// 大域コールバックへ (値, 自分) の順で転送する。
pub fn call_global_callback(value: i32, this_id: usize, callback: &mut dyn FnMut(i32, usize)) {
    callback(value, this_id);
}

/// 部分オブジェクトを持つ保持者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubHolder {
    /// 部分オブジェクトの語。
    pub sub_word: i32,
}

impl SubHolder {
    /// 部分オブジェクトへの参照と 4 を渡して継ぎ目を呼ぶ。
    pub fn forward_sub_with_four(&self, call: &mut dyn FnMut(&SubHolder, i32)) {
        call(self, 4);
    }
    /// 部分オブジェクトへの参照と 4、0 を渡して継ぎ目を呼ぶ。
    pub fn forward_sub_with_four_and_zero(&self, call: &mut dyn FnMut(&SubHolder, i32, i32)) {
        call(self, 4, 0);
    }
}

/// 値を 1 つ持つ部分オブジェクト。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubWithValue {
    /// 部分オブジェクトの値。
    pub value: i32,
}

/// 値を 0 にしてから部分オブジェクト自身の処理を呼ぶ。
pub fn clear_sub_value_then_call(sub: &mut SubWithValue, call: &mut dyn FnMut(&mut SubWithValue)) {
    sub.value = 0;
    call(sub);
}

/// 提供者の 2 段連鎖: まず第 1 の呼び出しを自分の識別子で実行し、
/// その結果を第 2 の呼び出しへ渡す。どちらも提供者が受ける。
pub fn chained_provider_call(
    provider_id: usize,
    this_id: usize,
    first: &mut dyn FnMut(usize, usize) -> i32,
    second: &mut dyn FnMut(usize, i32) -> i32,
) -> i32 {
    second(provider_id, first(provider_id, this_id))
}

/// データ 4 語と供給元を持つ所有者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SourcedData {
    /// データ 4 語。
    pub data: [i32; 4],
    /// 供給元の識別子（0 は空）。
    pub source: usize,
}

impl SourcedData {
    /// 供給元を先に記録し、次に引数の供給元からデータを得る。
    pub fn assign_from_source(&mut self, source_id: usize, obtain: &mut dyn FnMut(usize) -> [i32; 4]) {
        self.source = source_id;
        self.data = obtain(source_id);
    }
}

/// 位置 4 語と参照を持つ保持者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LocationHolder {
    /// 位置 4 語。
    pub location: [u32; 4],
    /// 参照の識別子（なしは空）。
    pub reference: Option<usize>,
}

impl LocationHolder {
    /// 参照があれば、その位置を得て保持する。
    pub fn refresh_location(&mut self, obtain: &mut dyn FnMut(usize) -> [u32; 4]) {
        if let Some(reference) = self.reference {
            self.location = obtain(reference);
        }
    }
}

/// 2 つの述語の短絡和: 第 1 が真なら第 2 を呼ばず 1 を返す。
pub fn either_predicate(first: &mut dyn FnMut() -> u8, second: &mut dyn FnMut() -> u8) -> i8 {
    if first() != 0 {
        return 1;
    }
    (second() != 0) as i8
}

/// 対象の位置を取り、高さ分だけ z を足して返す。
pub fn position_with_height(position: [f32; 3], object_id: usize, argument: i32, height_of: &mut dyn FnMut(usize, i32, i32) -> f32) -> [f32; 3] {
    let mut result = position;
    result[2] += height_of(object_id, argument, 0);
    result
}

/// 問い合わせレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct QueryRecord {
    /// 位置。
    pub position: [f32; 3],
    /// 引数。
    pub argument: i32,
}

/// 位置と引数から問い合わせを組み立て、2 つの引数を添えて転送する。
pub fn dispatch_query(position: [f32; 3], argument: i32, first: i32, second: i32, call: &mut dyn FnMut(&QueryRecord, i32, i32)) {
    let query = QueryRecord { position, argument };
    call(&query, first, second);
}

/// 半径を得て範囲計算へ転送する。
#[allow(clippy::too_many_arguments)]
pub fn forward_bounds_by_radius(
    actor_id: usize,
    position: &[f32; 3],
    bounds_id: usize,
    minimum: &mut [f32; 3],
    maximum: &mut [f32; 3],
    radius_of: &mut dyn FnMut(usize) -> f32,
    forward: &mut dyn FnMut(f32, &[f32; 3], usize, &mut [f32; 3], &mut [f32; 3]),
) {
    let radius = radius_of(actor_id);
    forward(radius, position, bounds_id, minimum, maximum);
}

/// 構成要素から拡縮を得て、対象の 2 フィールドへの参照つきで転送する。
/// フィールド参照は対象識別子 + 0x14 と + 0x70 で表す。
#[allow(clippy::too_many_arguments)]
pub fn forward_bounds_by_scale(
    component_id: usize,
    object_id: usize,
    first_out: &mut [f32; 3],
    second_out: &mut [f32; 3],
    scale_of: &mut dyn FnMut(usize) -> f32,
    forward: &mut dyn FnMut(f32, usize, usize, &mut [f32; 3], &mut [f32; 3]),
) {
    let scale = scale_of(component_id);
    forward(scale, object_id + 0x14, object_id + 0x70, first_out, second_out);
}

/// 大域ベクトルを差し込んで大きな転送先へ渡し、出力先をそのまま返す。
#[allow(clippy::too_many_arguments)]
pub fn forward_with_global_vector<'a>(
    out: &'a mut [f32; 3],
    mode: i32,
    first: [f32; 3],
    global_vector: [f32; 3],
    direction: &mut [f32; 3],
    settings_id: usize,
    amount: f32,
    flags: u8,
    call: &mut dyn FnMut(&mut [f32; 3], i32, [f32; 3], [f32; 3], &mut [f32; 3], usize, f32, u8),
) -> &'a mut [f32; 3] {
    call(out, mode, first, global_vector, direction, settings_id, amount, flags);
    out
}

/// 項目一覧へ値を順に適用し（空の項目は飛ばす）、最後に
/// もう一方の対象へ同じ値を適用する。
pub fn apply_value_to_items(
    items: &[Option<usize>],
    count: u16,
    other_id: usize,
    value_id: usize,
    apply: &mut dyn FnMut(usize, usize),
    finish: &mut dyn FnMut(usize, usize),
) {
    for i in 0..count {
        if let Some(item) = items[i as usize] {
            apply(item, value_id);
        }
    }
    finish(other_id, value_id);
}

/// 大域ポインタ表の 4 要素を順に解放する。
/// 表はバイトオフセット 0、4、8、12 の位置にある 4 つの値。
pub fn release_global_pointers(pointers: &[usize; 4], release: &mut dyn FnMut(usize)) {
    for offset in (0..0x10usize).step_by(4) {
        release(pointers[offset / 4]);
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use crate::wv_b19_forwards2::*;

    #[test]
    fn callback_and_sub_forwards() {
        let mut seen = Vec::new();
        {
            let mut callback = |value: i32, this_id: usize| seen.push((value, this_id));
            call_global_callback(3, 99, &mut callback);
        }
        assert_eq!(seen, vec![(3, 99)]);
        let holder = SubHolder { sub_word: 1 };
        let mut args = Vec::new();
        {
            let mut call = |_: &SubHolder, n: i32| args.push(n);
            holder.forward_sub_with_four(&mut call);
            let mut call2 = |_: &SubHolder, n: i32, z: i32| { args.push(n); args.push(z); };
            holder.forward_sub_with_four_and_zero(&mut call2);
        }
        assert_eq!(args, vec![4, 4, 0]);
    }

    #[test]
    fn sub_value_cleared_before_call() {
        let mut sub = SubWithValue { value: 42 };
        let mut observed = 0;
        {
            let mut call = |sub: &mut SubWithValue| observed = sub.value;
            clear_sub_value_then_call(&mut sub, &mut call);
        }
        assert_eq!(observed, 0);
    }

    #[test]
    fn chained_and_sourced_assignments() {
        let mut first = |provider: usize, this_id: usize| (provider + this_id) as i32;
        let mut second = |provider: usize, value: i32| provider as i32 * 100 + value;
        assert_eq!(chained_provider_call(2, 3, &mut first, &mut second), 205);
        let mut data = SourcedData::default();
        let mut obtain = |id: usize| [id as i32; 4];
        data.assign_from_source(9, &mut obtain);
        assert_eq!(data, SourcedData { data: [9; 4], source: 9 });
        let mut holder = LocationHolder { location: [0; 4], reference: Some(5) };
        let mut obtain2 = |id: usize| [id as u32; 4];
        holder.refresh_location(&mut obtain2);
        assert_eq!(holder.location, [5; 4]);
        let mut empty = LocationHolder::default();
        empty.refresh_location(&mut obtain2);
        assert_eq!(empty.location, [0; 4]);
    }

    #[test]
    fn either_predicate_short_circuits() {
        let mut second_calls = 0;
        let mut first = || 1u8;
        let mut second = || { second_calls += 1; 0u8 };
        assert_eq!(either_predicate(&mut first, &mut second), 1);
        assert_eq!(second_calls, 0);
        let mut first0 = || 0u8;
        let mut second1 = || { second_calls += 1; 5u8 };
        assert_eq!(either_predicate(&mut first0, &mut second1), 1);
        assert_eq!(second_calls, 1);
    }

    #[test]
    fn byte_record_notifications() {
        let flagged = ByteRecord { byte_at_0x00: 0, byte_at_0x01: 2 };
        let clear = ByteRecord { byte_at_0x00: 0, byte_at_0x01: 0 };
        let mut notified = Vec::new();
        {
            let mut call = |value: i32, _: &ByteRecord| notified.push(value);
            notify_if_second_byte_set(Some(&flagged), 1, &mut call);
            notify_if_second_byte_set(Some(&clear), 2, &mut call);
            notify_if_second_byte_set(None, 3, &mut call);
        }
        assert_eq!(notified, vec![1]);
        let mut query = |value: i32, _: &ByteRecord| value as i8 + 10;
        assert_eq!(query_if_second_byte_clear(Some(&clear), 5, &mut query), 15);
        assert_eq!(query_if_second_byte_clear(Some(&flagged), 5, &mut query), 1);
        assert_eq!(query_if_second_byte_clear(None, 5, &mut query), 1);
        let mut notified2 = Vec::new();
        {
            let mut call = |key: usize, _: &ByteRecord| notified2.push(key);
            notify_if_item_not_flagged(Some(&clear), 7, &mut call);
            notify_if_item_not_flagged(Some(&flagged), 8, &mut call);
        }
        assert_eq!(notified2, vec![7]);
    }

    #[test]
    fn position_height_and_query_dispatch() {
        let mut height = |_: usize, arg: i32, zero: i32| (arg + zero) as f32 * 0.5;
        assert_eq!(position_with_height([1.0, 2.0, 3.0], 0, 4, &mut height), [1.0, 2.0, 5.0]);
        let mut seen = None;
        {
            let mut call = |query: &QueryRecord, a: i32, b: i32| seen = Some((query.position, query.argument, a, b));
            dispatch_query([1.0, 2.0, 3.0], 7, 8, 9, &mut call);
        }
        assert_eq!(seen, Some(([1.0, 2.0, 3.0], 7, 8, 9)));
    }

    #[test]
    fn bounds_forwards_pass_computed_scalars() {
        let mut radius_of = |_: usize| 2.5f32;
        let mut captured = 0.0f32;
        {
            let mut forward = |radius: f32, _: &[f32; 3], _: usize, _: &mut [f32; 3], _: &mut [f32; 3]| captured = radius;
            forward_bounds_by_radius(1, &[0.0; 3], 2, &mut [0.0; 3], &mut [0.0; 3], &mut radius_of, &mut forward);
        }
        assert_eq!(captured, 2.5);
        let mut scale_of = |_: usize| 3.5f32;
        let mut captured2 = (0.0f32, 0usize, 0usize);
        {
            let mut forward = |scale: f32, a: usize, b: usize, _: &mut [f32; 3], _: &mut [f32; 3]| captured2 = (scale, a, b);
            forward_bounds_by_scale(0, 100, &mut [0.0; 3], &mut [0.0; 3], &mut scale_of, &mut forward);
        }
        assert_eq!(captured2, (3.5, 100 + 0x14, 100 + 0x70));
    }

    #[test]
    fn global_vector_forward_returns_out() {
        let mut out = [0.0; 3];
        let mut direction = [1.0; 3];
        let mut call = |out: &mut [f32; 3], _: i32, first: [f32; 3], global: [f32; 3], _: &mut [f32; 3], _: usize, _: f32, _: u8| {
            out[0] = first[0] + global[0];
        };
        let result = forward_with_global_vector(&mut out, 0, [1.0, 0.0, 0.0], [10.0, 0.0, 0.0], &mut direction, 0, 0.0, 0, &mut call);
        assert_eq!(*result, [11.0, 0.0, 0.0]);
    }

    #[test]
    fn apply_items_and_pending_entries() {
        let order = std::cell::RefCell::new(Vec::new());
        {
            let mut apply = |item: usize, _: usize| order.borrow_mut().push(item);
            let mut finish = |other: usize, _: usize| order.borrow_mut().push(other);
            apply_value_to_items(&[Some(1), None, Some(3)], 3, 9, 0, &mut apply, &mut finish);
        }
        assert_eq!(*order.borrow(), vec![1, 3, 9]);
        let runs = std::cell::RefCell::new(Vec::new());
        {
            let mut run_first = |value: i32| runs.borrow_mut().push(("a", value));
            let mut run_second = |value: i32| runs.borrow_mut().push(("b", value));
            run_pending_entries(Some(&CompletionEntry { done: false }), Some(&CompletionEntry { done: true }), &mut run_first, &mut run_second);
        }
        assert_eq!(*runs.borrow(), vec![("a", 0)]);
    }

    #[test]
    fn release_pointers_and_timed_append() {
        let mut released = Vec::new();
        {
            let mut release = |pointer: usize| released.push(pointer);
            release_global_pointers(&[10, 20, 30, 40], &mut release);
        }
        assert_eq!(released, vec![10, 20, 30, 40]);
        let mut entries: Vec<TimedEntry> = Vec::new();
        let mut reserve = |entries: &mut Vec<TimedEntry>| { entries.push(TimedEntry::default()); entries.len() - 1 };
        append_timed_entry(&mut entries, 0, 1.0, &mut reserve);
        assert!(entries.is_empty());
        append_timed_entry(&mut entries, 55, 2.0, &mut reserve);
        assert_eq!(entries, vec![TimedEntry { object: 55, time: 2.0 }]);
    }

    #[test]
    fn stamped_store_and_setting_pair() {
        let mut records = [StampedRecord::default(); 2];
        let mut index_of = || 1usize;
        store_stamped_record(&mut records, &[1, 2, 3, 4], 9.0, &mut index_of);
        assert_eq!(records[1], StampedRecord { bits: [1, 2, 3, 4], tail: 9.0 });
        let mut pair = SettingPair { value_at_0x50: 5.0, value_at_0x5c: 3.0 };
        let events = std::cell::RefCell::new(Vec::new());
        {
            let mut set_pair = |a: f32, b: f32| events.borrow_mut().push((a, b));
            let mut follow = || events.borrow_mut().push((0.0, 0.0));
            pair.update_pair(1.0, 2.0, &mut set_pair, &mut follow);
        }
        assert_eq!(pair.value_at_0x5c, 5.0);
        assert_eq!(*events.borrow(), vec![(1.0, 2.0), (0.0, 0.0)]);
        let mut pair2 = SettingPair { value_at_0x50: 5.0, value_at_0x5c: 9.0 };
        let mut follow_calls = 0;
        {
            let mut set_pair = |_: f32, _: f32| panic!("must not be called");
            let mut follow = || follow_calls += 1;
            pair2.update_pair(1.0, 2.0, &mut set_pair, &mut follow);
        }
        assert_eq!(follow_calls, 1);
    }
}
