//! B038 下書き: 小規模な双子関数群の計算トレース移植。
//! 外部呼出は名前つきシーム（クロージャ）として明示する。

/// 書き込みストリームの最小モデル。書き込み関数は書いたバイト数を返す。
pub struct WriteStream {
    /// 現在位置。
    pub pos: usize,
    /// 累計カウント（もう一方の系統で使う）。
    pub cnt: usize,
}

/// 4 バイト書き込み保存: 基底保存シームの後、対象フィールドを 4 バイト書く。
pub fn save_with_base4(
    base_save: &mut dyn FnMut(),
    write: &mut dyn FnMut(&mut WriteStream, u32) -> usize,
    stream: &mut WriteStream,
    value: u32,
) {
    base_save();
    stream.pos += write(stream, value);
}

/// 2 バイト書き込み保存（カウント加算系統）: 基底シーム、2 バイト書き込み、
/// 末尾呼出シームの順。
pub fn save_with_base2_tail(
    base_save: &mut dyn FnMut(),
    write: &mut dyn FnMut(&mut WriteStream, u16) -> usize,
    tail: &mut dyn FnMut(),
    stream: &mut WriteStream,
    value: u16,
) {
    base_save();
    stream.cnt += write(stream, value);
    tail();
}

/// 等価判定: 基底等価が真のときだけ、相手フィールドへの等価シーム
/// （フィールドが無い場合は相手も無いことと等しい）と、スカラー一致を AND する。
pub fn twin_equals(
    base_equal: bool,
    self_field: Option<usize>,
    other_field: Option<usize>,
    field_equals: &mut dyn FnMut(usize, Option<usize>) -> bool,
    self_scalar: i32,
    other_scalar: i32,
) -> bool {
    let mut r = base_equal;
    if r {
        r = match self_field {
            Some(p) => field_equals(p, other_field),
            None => other_field.is_none(),
        };
        r &= self_scalar == other_scalar;
    }
    r
}

/// フラグディスパッチャ: バイト列のオフセット 0x0b の 0x20 ビットが
/// 立っているときだけ対応するシームを呼ぶ（3 つの同型関数の共通形）。
pub fn dispatch_on_flag_0x20(handler: &mut dyn FnMut(i32, &[u8]), a: i32, b: &[u8]) {
    if b[0xb] & 0x20 != 0 {
        handler(a, b);
    }
}

/// コード範囲判定: [0x1c4,0x1c7]、[0x231,0x234]、[0x284,0x287] の
/// いずれかに入れば真。
pub fn code_in_special_ranges(a: u32) -> bool {
    (0x1c4..=0x1c7).contains(&a) || (0x231..=0x234).contains(&a) || (0x284..=0x287).contains(&a)
}

/// 複合初期化: 検索シームで添字を得て、その要素を初期化シームに渡し、
/// 最後に本体シームを (a1, a2, a3) で呼ぶ。
pub fn composite_init(
    lookup: &mut dyn FnMut(i32, &mut i32),
    init_entry: &mut dyn FnMut(usize),
    body: &mut dyn FnMut(i32, i32, i32),
    key: i32,
    a2: i32,
    a3: i32,
) {
    let mut idx: i32 = 0;
    lookup(key, &mut idx);
    init_entry(idx as usize);
    body(key, a2, a3);
}

/// 構築: 部分オブジェクトを引数 5 で初期化するシームを呼び、
/// フィールドを 0 にし、既定テーブル参照を設定する。
pub fn construct_with_table(default_table: usize, init_sub: &mut dyn FnMut(i32)) -> (i32, usize) {
    init_sub(5);
    (0, default_table)
}

/// 文字列キー群を 3 つの部分オブジェクトへ設定し、2 回の測定シームを
/// 呼んだ後、常に偽を返す構築補助。
#[allow(clippy::too_many_arguments)]
pub fn build_keyed(
    set_a: &mut dyn FnMut(&str),
    set_b: &mut dyn FnMut(&str),
    set_c: &mut dyn FnMut(&str),
    measure: &mut dyn FnMut(u32, f32, f32, f32, f32),
    key_a: &str,
    key_b: &str,
    key_c: &str,
    m1: (f32, f32, f32, f32),
    m2: (f32, f32, f32, f32),
) -> bool {
    set_a(key_a);
    set_b(key_b);
    set_c(key_c);
    measure(1, m1.0, m1.1, m1.2, m1.3);
    measure(2, m2.0, m2.1, m2.2, m2.3);
    false
}

/// スクロール状態（整数系統）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollState {
    /// 位置 0x78。
    pub pos78: i32,
    /// 上限 0x7c。
    pub limit7c: i32,
    /// 周期 0x140。
    pub period140: i32,
    /// 折返しフラグ 0x174。
    pub wrapped174: bool,
    /// 蓄積 0x184。
    pub accum184: i32,
}

impl ScrollState {
    /// 減算方向の調整: 剰余を引き、折返しと上限クランプを適用する。
    pub fn adjust_down(&mut self, a: i32) {
        let n = self.period140;
        let r = a % n;
        self.limit7c -= r;
        let e = self.limit7c;
        if self.wrapped174 && e < 0 {
            self.pos78 += n;
            self.wrapped174 = false;
        }
        if !self.wrapped174 {
            let m = self.pos78;
            self.accum184 -= r;
            if e <= m {
                self.limit7c = m;
            }
        } else {
            self.accum184 -= r;
        }
    }

    /// 加算方向の調整: 剰余を足し、周期での折返しと上限クランプを適用する。
    pub fn adjust_up(&mut self, a: i32) {
        let n = self.period140;
        let r = a % n;
        self.pos78 += r;
        if self.wrapped174 && self.pos78 >= n {
            self.pos78 -= n;
            self.wrapped174 = false;
        }
        self.accum184 -= r;
        if !self.wrapped174 && self.pos78 >= self.limit7c {
            self.pos78 = self.limit7c;
        }
    }
}

/// スクロール状態（浮動小数系統）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatScrollState {
    /// 位置。
    pub pos78: i32,
    /// 上限。
    pub limit7c: i32,
    /// 周期。
    pub period140: i32,
    /// 折返しフラグ。
    pub wrapped174: bool,
    /// 蓄積（整数）。
    pub accum184: i32,
    /// 蓄積（浮動小数）。
    pub accum180: f32,
    /// 比率の分子。
    pub ratio_num188: i32,
    /// 比率の分母。
    pub ratio_den70: f32,
}

impl FloatScrollState {
    /// 浮動小数の積で進める調整: t=a*b を蓄積し、比率から整数段数を
    /// 求めて（最小 1）剰余分だけ位置を進める。
    pub fn adjust_float(&mut self, a: f32, b: f32) {
        let t = a * b;
        let mut n = (a * (self.ratio_num188 as f32 / self.ratio_den70)) as i32;
        if n <= 0 {
            n = 1;
        }
        let m = self.period140;
        let r = n % m;
        self.pos78 += r;
        if self.wrapped174 && self.pos78 >= m {
            self.pos78 -= m;
            self.wrapped174 = false;
        }
        if !self.wrapped174 && self.pos78 >= self.limit7c {
            self.pos78 = self.limit7c;
        }
        self.accum184 -= r;
        self.accum180 += t;
    }
}

/// 単純構築: テーブル参照を持ち、浮動小数は 0、真偽は偽。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleHolder {
    /// テーブル参照。
    pub table: usize,
    /// 浮動小数フィールド。
    pub value: f32,
    /// 真偽フィールド。
    pub flag: bool,
}

impl SimpleHolder {
    /// 既定テーブルで構築する。
    pub fn new(default_table: usize) -> Self {
        SimpleHolder { table: default_table, value: 0.0, flag: false }
    }
}

/// フィールド群のコピー元／先。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FieldSet {
    /// フィールド a。
    pub a: i32,
    /// フィールド b。
    pub b: i32,
    /// フィールド c。
    pub c: i32,
    /// フィールド f。
    pub f: f32,
    /// フィールド g。
    pub g: i32,
}

impl FieldSet {
    /// 基底コピーシームの後、自分の f を退避してから a,b,c,f,g を相手へ書く。
    pub fn copy_to(&self, base_copy: &mut dyn FnMut(), dest: &mut FieldSet) {
        base_copy();
        let t = self.f;
        dest.a = self.a;
        dest.b = self.b;
        dest.c = self.c;
        dest.f = t;
        dest.g = self.g;
    }
}

/// 型チェーン走査: 先頭ノード取得シームから鎖を辿り、目標 ID に
/// 一致するノードがあれば真。鎖が空なら偽。
pub fn chain_contains_type(
    first_node: &mut dyn FnMut() -> Option<usize>,
    next_of: &dyn Fn(usize) -> Option<usize>,
    target_id: usize,
) -> bool {
    let mut r = first_node();
    while let Some(node) = r {
        if node == target_id {
            return true;
        }
        r = next_of(node);
    }
    false
}

/// 条件付き更新の対象オブジェクトシーム。
pub trait ValueProbe {
    /// 判定シーム d4。
    fn probe_d4(&mut self) -> bool;
    /// 計測シーム 9c: 成功したら距離を書く。
    fn measure_9c(&mut self, value: f32, out: &mut f32) -> bool;
}

/// 条件付き更新の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConditionalValue {
    /// フラグワード。
    pub flags: u32,
    /// 現在値 0x28。
    pub value28: f32,
}

/// 条件付き更新: フラグのビット 5 が立てば既定値を採用する。そうでなく、
/// 特殊判定シームが真で、かつ対象が無いか対象の判定が偽なら早期リターン。
/// 対象があれば計測し、符号で定数を加えて整数化して出力へ書く。
#[allow(clippy::too_many_arguments)]
pub fn conditional_update(
    state: &mut ConditionalValue,
    input: f32,
    default_value: f32,
    pos_const: f32,
    neg_const: f32,
    is_special: &mut dyn FnMut(f32) -> bool,
    mut target: Option<&mut dyn ValueProbe>,
    result_int: &mut i32,
) {
    if (state.flags >> 5) as u8 & 1 != 0 {
        state.value28 = default_value;
    } else if is_special(input) {
        let blocked = match target.as_deref_mut() {
            None => true,
            Some(t) => !t.probe_d4(),
        };
        if blocked {
            return;
        }
    }
    if let Some(t) = target {
        let mut l = 0.0f32;
        if t.measure_9c(state.value28, &mut l) {
            l += if l > 0.0 { pos_const } else { neg_const };
            *result_int = l as i32;
        }
    }
}

/// 配列からの除去走査: 末尾から走査し、一致要素ごとに係数シーム相当の
/// 乗算（64bit 積の高位 32bit）を適用する。要素数をそのまま返す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovableArray {
    /// 要素群。
    pub items: Vec<usize>,
    /// 係数 1。
    pub coef1: i32,
    /// 係数 2。
    pub coef2: i32,
}

impl RemovableArray {
    /// 一致要素を走査し、戻り値は要素数。
    pub fn scan_remove(&mut self, target: usize) -> usize {
        let n = self.items.len() as i32;
        let mut i = n - 1;
        while i >= 0 {
            if target == self.items[i as usize] {
                self.coef1 = ((self.coef2 as i64 * self.coef1 as i64) >> 32) as i32;
            }
            i -= 1;
        }
        self.items.len()
    }
}

/// 構築: vtable を設定し、2 つの 3 要素配列をゼロ初期化する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriplePair {
    /// vtable 参照。
    pub vtable: usize,
    /// 配列 b58。
    pub first: [i32; 3],
    /// 配列 i5c。
    pub second: [i32; 3],
}

impl TriplePair {
    /// 構築する。
    pub fn new(vtable: usize) -> Self {
        TriplePair { vtable, first: [0; 3], second: [0; 3] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_ranges() {
        assert!(code_in_special_ranges(0x1c4));
        assert!(code_in_special_ranges(0x1c7));
        assert!(!code_in_special_ranges(0x1c8));
        assert!(code_in_special_ranges(0x233));
        assert!(code_in_special_ranges(0x287));
        assert!(!code_in_special_ranges(0x288));
    }

}
