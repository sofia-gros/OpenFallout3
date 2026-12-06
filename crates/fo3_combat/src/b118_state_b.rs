//! B118 下書き: 0x00580000 台ブロックの状態操作・補助群 (その2)。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。未モデル化の callee・グローバルは名前つきシーム
//! (クロージャ引数・Option) として分離し、計算順序と副作用の順序は
//! トレースどおりに再現する。下書き段階であり検証は後段。

/// 原典 0x0058a990: count 要素を 0 埋め、または f32 最大値で埋める。
/// 対象スライスが空 (原典の null/0 件相当) のときは何もしない。
pub fn va_0058a990_fill(values: &mut [f32], zero: bool) {
    if values.is_empty() {
        return;
    }
    if zero {
        values.fill(0.0);
    } else {
        values.fill(f32::MAX);
    }
}

/// 原典 0x0058a9d0: count 要素を 0 埋めする。
pub fn va_0058a9d0_zero(values: &mut [f32]) {
    if values.is_empty() {
        return;
    }
    values.fill(0.0);
}

/// 原典 0x00589e80: 自分の配列を 0x0058a9d0 へ委譲して 0 埋めする。
pub fn va_00589e80_zero(values: &mut [f32]) {
    va_0058a9d0_zero(values);
}

/// 原典 0x00589a40 の対象: 値フィールドを持つ所有者。
pub struct VaSetterF32 {
    /// 現在値
    pub value: f32,
}

impl VaSetterF32 {
    /// 原典 0x00589a40: 値が変わるときだけ代入し、変化を返す。
    pub fn va_00589a40_set(&mut self, next: f32) -> bool {
        if next != self.value {
            self.value = next;
            return true;
        }
        false
    }
}

/// 原典 0x00589a20 の対象: 整数フィールド (+4) を持つ所有者。
pub struct VaSetterI32 {
    /// 対象フィールド
    pub field04: i32,
}

impl VaSetterI32 {
    /// 原典 0x00589a20: 値が変わるときだけ代入し、変化を返す。
    pub fn va_00589a20_set(&mut self, value: i32) -> bool {
        if value != self.field04 {
            self.field04 = value;
            return true;
        }
        false
    }
}

/// 原典 0x0058ab90: begin が無ければ 0、あれば要素数を返す。
pub fn va_0058ab90_count<T>(entries: Option<&[T]>) -> i32 {
    match entries {
        None => 0,
        Some(slice) => slice.len() as i32,
    }
}

/// 原典 0x0058ab10: 別エントリ型に対する同形の要素数。
pub fn va_0058ab10_count<T>(entries: Option<&[T]>) -> i32 {
    match entries {
        None => 0,
        Some(slice) => slice.len() as i32,
    }
}

/// 原典 0x0058cd90: 全要素へ scale を掛ける (インプレース)。
pub fn va_0058cd90_scale_all(values: &mut [f32], scale: f32) {
    for v in values.iter_mut() {
        *v *= scale;
    }
}

/// 原典 0x0058dd90: scale を掛けた複製を作る。
/// 部分: 結果側の要素数は原典では構築子側の事情に依存するため、
/// ここでは入力と同数として写す (シームとして明示)。
pub fn va_0058dd90_scaled_copy(values: &[f32], scale: f32) -> Vec<f32> {
    let mut result = Vec::with_capacity(values.len());
    for v in values.iter() {
        result.push(*v * scale);
    }
    result
}

/// 原典 0x00593770: 小要素数から始め、大要素群の指定フィールドの最小で更新する。
pub fn va_00593770_min_count(small_count: u32, large_fields: &[u32]) -> u32 {
    let mut result = small_count;
    for field in large_fields.iter() {
        if *field < result {
            result = *field;
        }
    }
    result
}

/// 原典 0x00585b00: 範囲内かつ値が違うときだけ書き込み、成否を返す。
pub fn va_00585b00_set(data: &mut [f32], index: u32, value: f32) -> bool {
    let idx = index as usize;
    if idx < data.len() && data[idx] != value {
        data[idx] = value;
        return true;
    }
    false
}

/// 原典 0x00587f70: index < 16 のときだけ書き込む。
/// 負 index は原典では未定義動作のため対象外 (ここでは無視する)。
pub fn va_00587f70_store(values: &mut [f32], index: i32, value: f32) {
    if index < 16 && index >= 0 {
        values[index as usize] = value;
    }
}

/// 原典 0x00587fd0: index < 1 のときだけ書き込む。負 index は対象外。
pub fn va_00587fd0_store(values: &mut [f32], index: i32, value: f32) {
    if index < 1 && index >= 0 {
        values[index as usize] = value;
    }
}

/// 原典 0x0058a080: index が範囲内で、値が [0, 1] に収まるか。
pub fn va_0058a080_in_unit_range(values: &[f32], index: u32) -> bool {
    let idx = index as usize;
    idx < values.len() && values[idx] >= 0.0 && values[idx] <= 1.0
}

/// 原典 0x00593290 の対象: 2 つの整数フィールドを持つ所有者。
pub struct VaPickI32 {
    /// flag=0 側のフィールド (+0x10)
    pub field10: i32,
    /// flag!=0 側のフィールド (+0x14)
    pub field14: i32,
}

impl VaPickI32 {
    /// 原典 0x00593290: flag でフィールドを選ぶ。
    pub fn va_00593290_pick(&self, flag: u8) -> i32 {
        if flag != 0 {
            return self.field14;
        }
        self.field10
    }
}

/// 原典 0x00593420 の対象: 始点/終点フィールドを持つ所有者。
pub struct VaSpanI32 {
    /// 始点 (+4)
    pub field04: i32,
    /// 終点 (+8)
    pub field08: i32,
}

impl VaSpanI32 {
    /// 原典 0x00593420: 始点が 0 なら 0、そうでなければ差を 64 で割る (算術シフト)。
    pub fn va_00593420_units(&self) -> i32 {
        if self.field04 == 0 {
            return 0;
        }
        (self.field08 - self.field04) >> 6
    }
}

/// 原典 0x0059b350: value を自分の剰余フィールドで割った余り。
pub fn va_0059b350_modulo(value: u32, modulus: u32) -> u32 {
    value % modulus
}

/// 原典 0x0059b360: 先頭から順に test し、true が出た時点で止める。
/// test は (index, value) を受ける仮想呼び出しシーム。
pub fn va_0059b360_any(count: u32, value: i32, test: &mut dyn FnMut(u32, i32) -> bool) -> bool {
    let mut result = false;
    let mut i = 0u32;
    while i < count && !result {
        result = test(i, value);
        i += 1;
    }
    result
}

/// 原典 0x005992d0: 15 個の供給元を順に調べ、重みが (0, 1] のものだけ送る。
/// 初回送信前にだけ初期化 (init) を 1 回行う。weight_at/init/send はシーム。
/// 戻り値は初期化済みフラグの最終値。
pub fn va_005992d0_dispatch(
    mut ready: bool,
    weight_at: &mut dyn FnMut(i32) -> f32,
    init: &mut dyn FnMut(),
    send: &mut dyn FnMut(i32, f32),
) -> bool {
    for i in 0..15i32 {
        let weight = weight_at(i);
        if weight > 0.0 && weight <= 1.0 {
            if !ready {
                init();
                ready = true;
            }
            send(i, weight);
        }
    }
    ready
}

/// 原典 0x005874c0 の対象: 有効フラグとリセット仮想呼び出しを持つ所有者。
pub struct VaToggle {
    /// 有効フラグ
    pub enabled: bool,
}

impl VaToggle {
    /// 原典 0x005874c0: 値が変わるときだけ処理し、有効化のときだけ
    /// reset シームを (0, 1, 1, 1, 1) で呼ぶ。代入は呼び出しの後。
    pub fn va_005874c0_set(&mut self, value: bool, reset: &mut dyn FnMut(f32, i32, i32, i32, i32)) {
        if value != self.enabled {
            if value {
                reset(0.0, 1, 1, 1, 1);
            }
            self.enabled = value;
        }
    }
}

/// 原典 0x0059fb90: 対象が無ければ false。無効化で flag bit0 を立て、
/// 有効化で落とす。成否は対象の有無のみで決まる。
pub fn va_0059fb90_set_culled(flags: Option<&mut u32>, enabled: bool) -> bool {
    let flags = match flags {
        None => return false,
        Some(f) => f,
    };
    if !enabled {
        *flags |= 1;
        return true;
    }
    *flags &= !1u32;
    true
}

/// 原典 0x0059fc20 の対象レコード: フラグと任意の追加値。
pub struct VaRecord {
    /// フラグ群
    pub flags: u32,
    /// 追加データの値 (存在しない場合は None)
    pub extra_value: Option<u8>,
}

/// 原典 0x0059fc20: レコードが無ければ false。value==0xff なら flag bit0 を
/// 立てて即 true、それ以外は bit0 を落としてから追加値へ書き込む。
pub fn va_0059fc20_apply(record: Option<&mut VaRecord>, value: u8) -> bool {
    let record = match record {
        None => return false,
        Some(r) => r,
    };
    if value == 0xff {
        record.flags |= 1;
        return true;
    }
    record.flags &= !1u32;
    if let Some(extra) = record.extra_value.as_mut() {
        *extra = value;
    }
    true
}

/// 原典 0x00588090 の対象: 位置と有効フラグを持つ所有者。
pub struct VaPositionOwner {
    /// 位置 (3 成分)
    pub position: [f32; 3],
    /// 有効フラグ
    pub enabled: bool,
}

impl VaPositionOwner {
    /// 原典 0x00588090: 位置を基準値 (シーム) で置き換え、有効フラグを設定する。
    pub fn va_00588090_reset(&mut self, base_position: [f32; 3], state: bool) {
        self.position = base_position;
        self.enabled = state;
    }
}

/// 原典 0x00587580 の対象: 現在値と状態フィールドを持つ所有者。
pub struct VaPositionTracker {
    /// 現在の位置 (+0x124)
    pub current: [f32; 3],
    /// 状態フィールド (+0x174)
    pub field174: i32,
    /// 経過フィールド (+0x178)
    pub field178: f32,
    /// 更新フラグ (+0x189)
    pub field189: u8,
}

impl VaPositionTracker {
    /// 原典 0x00587580: 基準値 (シーム) との一致で状態を更新し、
    /// 最後に現在値を差し替えてフラグを立てる。equals_base は
    /// 値そのものに対する述語シーム (原典の内部判定)。
    pub fn va_00587580_update(
        &mut self,
        value: [f32; 3],
        base: [f32; 3],
        equals_base: &dyn Fn([f32; 3]) -> bool,
    ) {
        if self.current == base && equals_base(value) {
            self.field174 = 1;
            self.field178 = 0.0;
        }
        if value == base {
            self.field174 = 0;
        }
        self.current = value;
        self.field189 = 1;
    }
}

