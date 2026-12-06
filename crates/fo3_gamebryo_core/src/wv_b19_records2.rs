//! タイマ、大域ビット、キーペア、ハンドル消去の処理。
//! 代入と消去の順序は正典どおりに保つ。

pub struct TimerRecord {
    /// オフセット 0x94 の語（時刻のビットパターン）。
    pub word_at_0x94: u32,
    /// オフセット 0x9c の小数。
    pub value_at_0x9c: f32,
}

impl TimerRecord {
    /// 時刻値のビットを 0x94 へ書き、0x9c が基準値と等しければ
    /// 時刻値で置き換える。基準値は倍精度で比べる。
    pub fn stamp_with_time(&mut self, time_value: f32, threshold: f64) {
        self.word_at_0x94 = time_value.to_bits();
        if (self.value_at_0x9c as f64) == threshold {
            self.value_at_0x9c = time_value;
        }
    }
}

/// 大域の小数値をビットのまま格納するレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GlobalBitsRecord {
    /// オフセット 0x94 の語。
    pub word_at_0x94: u32,
}

impl GlobalBitsRecord {
    /// 大域値を読み、そのビットパターンを 0x94 へ書く。
    pub fn store_global_bits(&mut self, global_value: f32) {
        self.word_at_0x94 = global_value.to_bits();
    }
}

/// キー 2 つとペア 2 組を持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct KeyedPairRecord {
    /// キーの配列。
    pub keys: [i32; 2],
    /// ペアの配列（時刻と既定値）。
    pub pairs: [(f32, f32); 2],
}

impl KeyedPairRecord {
    /// キーに一致するペアへ時刻と既定値を書く。
    /// 既定値は種別（添字 + 0x11）が 0x11／0x12 のときの大域値で、
    /// それ以外は 0.0。
    pub fn apply_key(&mut self, key: i32, time_value: f32, default_global: f32) {
        for i in 0..2usize {
            if self.keys[i] == key {
                let kind = i as i32 + 0x11;
                let value = match kind {
                    0x11 => default_global,
                    0x12 => default_global,
                    _ => 0.0,
                };
                self.pairs[i].0 = time_value;
                self.pairs[i].1 = value;
                return;
            }
        }
    }
}

/// ハンドルの状態（中身は継ぎ目の操作側が持つ）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HandleState {
    /// 状態語 3 つ。
    pub words: [u32; 3],
}

/// ハンドル消去の継ぎ目操作一式。
pub struct HandleClearOps<'a> {
    /// 有効判定。
    pub is_valid: &'a mut dyn FnMut(&HandleState) -> bool,
    /// 1 つ目の解放。
    pub release_first: &'a mut dyn FnMut(&mut HandleState),
    /// 2 つ目の解放。
    pub release_second: &'a mut dyn FnMut(&mut HandleState),
}

/// ハンドルを消去する: 有効なら 1 つ目を解放し、再度有効なら
/// 2 つ目を解放する。
pub fn clear_handle(handle: &mut HandleState, ops: &mut HandleClearOps) {
    if (ops.is_valid)(handle) {
        (ops.release_first)(handle);
        if (ops.is_valid)(handle) {
            (ops.release_second)(handle);
        }
    }
}

/// 2 つのハンドルを持つ所有者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DualHandleOwner {
    /// 1 つ目のハンドル。
    pub first: HandleState,
    /// 2 つ目のハンドル。
    pub second: HandleState,
}

impl DualHandleOwner {
    /// 1 つ目、2 つ目の順にハンドルを消去する。
    pub fn clear_both(&mut self, first_ops: &mut HandleClearOps, second_ops: &mut HandleClearOps) {
        clear_handle(&mut self.first, first_ops);
        clear_handle(&mut self.second, second_ops);
    }
}
