//! 時刻つき追加、刻印の格納、設定ペアの更新。
//! 呼び出しの順序は正典どおりに保つ。
/// 時刻つきエントリ。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TimedEntry {
    /// 対象の識別子（0 は空）。
    pub object: usize,
    /// 時刻。
    pub time: f32,
}

/// 値が空でなければスロットを確保し、対象と時刻を書き込む。
pub fn append_timed_entry(
    entries: &mut Vec<TimedEntry>,
    value_id: usize,
    time_value: f32,
    reserve_slot: &mut dyn FnMut(&mut Vec<TimedEntry>) -> usize,
) {
    if value_id != 0 {
        let index = reserve_slot(entries);
        entries[index].object = value_id;
        entries[index].time = time_value;
    }
}

/// 刻印つきレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StampedRecord {
    /// ビット列 4 語。
    pub bits: [u32; 4],
    /// 末尾の時刻。
    pub tail: f32,
}

/// 継ぎ目で添字を得て、その位置へビット列と時刻を書き込む。
pub fn store_stamped_record(
    records: &mut [StampedRecord],
    value: &[u32; 4],
    time_value: f32,
    index_of: &mut dyn FnMut() -> usize,
) {
    let index = index_of();
    records[index].bits = *value;
    records[index].tail = time_value;
}

/// 設定ペアの保持者。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SettingPair {
    /// オフセット 0x50 の値。
    pub value_at_0x50: f32,
    /// オフセット 0x5c の値。
    pub value_at_0x5c: f32,
}

impl SettingPair {
    /// 0x5c が 0x50 未満なら 0x5c へ 0x50 を書き、大域ペアを設定する。
    /// その後、常にもう一方の処理を呼ぶ。
    pub fn update_pair(
        &mut self,
        time_value: f32,
        pair_global: f32,
        set_pair: &mut dyn FnMut(f32, f32),
        follow_up: &mut dyn FnMut(),
    ) {
        if self.value_at_0x5c < self.value_at_0x50 {
            self.value_at_0x5c = self.value_at_0x50;
            set_pair(time_value, pair_global);
        }
        follow_up();
    }
}

/// バイト 2 つを持つ小レコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ByteRecord {
    /// オフセット 0x00 のバイト。
    pub byte_at_0x00: u8,
    /// オフセット 0x01 のバイト。
    pub byte_at_0x01: u8,
}

/// レコードがあり、その第 2 バイトが立っていれば管理側へ通知する。
pub fn notify_if_second_byte_set(record: Option<&ByteRecord>, value: i32, call: &mut dyn FnMut(i32, &ByteRecord)) {
    if let Some(record) = record {
        if record.byte_at_0x01 != 0 {
            call(value, record);
        }
    }
}

/// レコードがあり、その第 2 バイトが落ちていれば管理側へ問い合わせ、
/// 結果を返す。そうでなければ 1 を返す。
pub fn query_if_second_byte_clear(record: Option<&ByteRecord>, value: i32, call: &mut dyn FnMut(i32, &ByteRecord) -> i8) -> i8 {
    if let Some(record) = record {
        if record.byte_at_0x01 == 0 {
            return call(value, record);
        }
    }
    1
}

/// 項目があり、その第 2 バイトが落ちていればキーと項目を通知する。
pub fn notify_if_item_not_flagged(item: Option<&ByteRecord>, key: usize, call: &mut dyn FnMut(usize, &ByteRecord)) {
    if let Some(item) = item {
        if item.byte_at_0x01 == 0 {
            call(key, item);
        }
    }
}

/// 完了フラグを持つエントリ。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CompletionEntry {
    /// 完了フラグ。
    pub done: bool,
}

/// 2 つのエントリが未完了なら、それぞれの処理を 0 で呼ぶ。
pub fn run_pending_entries(
    first: Option<&CompletionEntry>,
    second: Option<&CompletionEntry>,
    run_first: &mut dyn FnMut(i32),
    run_second: &mut dyn FnMut(i32),
) {
    if let Some(entry) = first {
        if !entry.done {
            run_first(0);
        }
    }
    if let Some(entry) = second {
        if !entry.done {
            run_second(0);
        }
    }
}
