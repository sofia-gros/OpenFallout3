//! B062 twins系：小さな初期化・転送・アクセサ群（保持行2件は含まない）。

/// テーブル参照を持つレコードの初期化値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TwinRecordInit {
    /// 主テーブル参照トークン。
    pub table: u32,
    /// 副テーブル参照トークン。
    pub table2: u32,
    /// ゼロ化されるフィールド群。
    pub zeros: [i32; 5],
    /// 名前テーブル参照トークン群。
    pub names: [u32; 4],
    /// 末尾フラグ。
    pub tail_flag: u8,
}

/// レコードを初期化する：参照トークンの並びとゼロ化の順序を再現する。
pub fn init_twin_record(tokens: [u32; 6]) -> TwinRecordInit {
    TwinRecordInit {
        table: tokens[0],
        table2: tokens[1],
        zeros: [0; 5],
        names: [tokens[2], tokens[3], tokens[4], tokens[5]],
        tail_flag: 1,
    }
}

/// 生成オブジェクトの初期化順序を表す操作ログ。
#[derive(Clone, Debug, Default)]
pub struct InitLog {
    /// 実行された操作名の列。
    pub ops: Vec<&'static str>,
}

/// 基底初期化→テーブル設定→名前登録4件、の順序で初期化する。
pub fn construct_with_registrations(register: &mut dyn FnMut(u32)) -> InitLog {
    let mut log = InitLog::default();
    log.ops.push("base_init");
    log.ops.push("set_table");
    for _ in 0..4 {
        register(0);
        log.ops.push("register_name");
    }
    log
}

/// 2つの内部値を保持して転送関数へ渡す転送ラッパー。
pub fn forward_with_members(a1: i32, f: f32, c: i32, member_a: i32, member_b: i32, sink: &mut dyn FnMut(i32, i32, i32, f32, i32)) {
    sink(a1, member_b, member_a, f, c);
}

/// ビューアの初期化値：テーブル参照群は後から上書きされ、数値3つが残る。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewerInit {
    /// フィールド30。
    pub f30: i32,
    /// フィールド34。
    pub f34: i32,
    /// フィールド38（符号付き最上位ビット値）。
    pub f38: i32,
}

/// ビューア初期化の数値部。
pub fn viewer_init_values() -> ViewerInit {
    ViewerInit { f30: 0, f34: 0, f38: i32::MIN }
}

/// 参照先ポインタへ固定トークンを書き込む（ヌルのときは何もしない）。
pub fn set_table_pointer(slot: Option<&mut u32>, token: u32) {
    if let Some(s) = slot {
        *s = token;
    }
}

/// オフセット先オブジェクトへ（値, 0）で転送する。
pub fn forward_at_offset(value: i32, sink: &mut dyn FnMut(i32, i32)) {
    sink(value, 0);
}

/// 12バイトブロック内の2組のバイト対を入れ替える。
pub fn swap_byte_pairs(p: &mut [u8; 12]) {
    p.swap(4, 7);
    p.swap(5, 6);
    p.swap(8, 11);
    p.swap(9, 10);
}

/// 状態オブジェクトの差し替え：基底へ値を渡し、保持値を-1へ戻して旧値を後段へ渡す。
pub struct ReplaceState {
    /// 保持値。
    pub held: i32,
}

impl ReplaceState {
    /// 差し替えを実行する。
    pub fn replace(&mut self, value: i32, base: &mut dyn FnMut(i32), tail: &mut dyn FnMut(i32)) {
        base(value);
        let t = self.held;
        self.held = -1;
        tail(t);
    }
}

/// 単一値の転送。
pub fn forward_value(v: i32, sink: &mut dyn FnMut(i32)) {
    sink(v);
}

/// グローバル経由の呼び出し結果をそのまま返す転送。
pub fn call_global_target(sink: &mut dyn FnMut() -> i32) -> i32 {
    sink()
}

/// 仮想テーブル上の連続2スロットを順に呼ぶ。
pub fn call_two_slots(slots: &[&dyn Fn()], first: usize) {
    slots[first]();
    slots[first + 1]();
}

/// 逆数とゼロを書き込むグローバル対。
#[derive(Clone, Copy, Debug, Default)]
pub struct ReciprocalPair {
    /// 逆数。
    pub reciprocal: f32,
    /// ゼロ。
    pub zero: f32,
}

/// 除数から逆数ペアを作る。
pub fn reciprocal_pair(divisor: f32) -> ReciprocalPair {
    ReciprocalPair { reciprocal: 1.0 / divisor, zero: 0.0 }
}

/// 条件付きで比率を計算する：有効フラグがあるときだけ（分子/定数*定数*入力）を返す。
pub fn scaled_ratio(enabled: bool, numerator: f32, denom: f32, factor: f32, input: f32) -> Option<f32> {
    if enabled {
        Some(numerator / denom * factor * input)
    } else {
        None
    }
}

/// 2フィールドの単純保持。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairHolder {
    /// 整数値。
    pub a: i32,
    /// バイト値。
    pub b: i8,
}

/// 保持値を設定する。
pub fn set_pair(a: i32, b: i8) -> PairHolder {
    PairHolder { a, b }
}

/// 優先順位つき選択：第一条件→フィールド70相当、ビット条件→74相当、次ビット→78相当、既定→6C相当。
pub fn select_priority(first_flag: i32, other_flags: u32, values: [i32; 4]) -> i32 {
    if first_flag != 0 {
        return values[0];
    }
    if other_flags & 0x1000 > 0 {
        return values[1];
    }
    if other_flags & 0x4000 > 0 {
        return values[2];
    }
    values[3]
}

/// 要素サイズ8の確保要求へ（個数×8）で転送する。
pub fn allocate_scaled(count: u32, sink: &mut dyn FnMut(u32) -> i32) -> i32 {
    sink(count * 8)
}

/// フィールド値をインポート関数へ渡す。
pub fn call_import(value: i32, sink: &mut dyn FnMut(i32)) {
    sink(value);
}

/// グローバル対象へ（値, 0）で転送する。
pub fn forward_global(value: i32, sink: &mut dyn FnMut(i32, i32)) {
    sink(value, 0);
}

/// 5要素の掃除：正の残量がある要素だけを処理し、値を移してゼロ化する。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepEntry {
    /// 値A。
    pub f4: i32,
    /// 値B。
    pub f8: i32,
    /// 保持先。
    pub fc: i32,
    /// 残量。
    pub f10: i32,
}

/// 5要素を順に掃除し、末尾フィールドを0にする。
pub fn sweep_entries(entries: &mut [SweepEntry; 5], process: &mut dyn FnMut(&mut SweepEntry)) -> i32 {
    for e in entries.iter_mut() {
        if e.f10 > 0 {
            process(e);
            e.fc = e.f4;
            e.f4 = 0;
            e.f8 = 0;
            e.f10 = 0;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swaps() {
        let mut p: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        swap_byte_pairs(&mut p);
        assert_eq!(p, [0, 1, 2, 3, 7, 6, 5, 4, 11, 10, 9, 8]);
    }
    #[test]
    fn priority_order() {
        assert_eq!(select_priority(1, 0x5000, [70, 74, 78, 6]), 70);
        assert_eq!(select_priority(0, 0x1000, [70, 74, 78, 6]), 74);
        assert_eq!(select_priority(0, 0x4000, [70, 74, 78, 6]), 78);
        assert_eq!(select_priority(0, 0, [70, 74, 78, 6]), 6);
        // ヌル相当（フラグ無し）でも 0x4000 判定へ進む経路を確認する。
        assert_eq!(select_priority(0, 0x4000, [1, 2, 3, 4]), 3);
    }
    #[test]
    fn reciprocal() {
        assert_eq!(reciprocal_pair(4.0).reciprocal, 0.25);
        assert_eq!(viewer_init_values().f38, i32::MIN);
    }
    #[test]
    fn sweep_only_positive() {
        let mut es = [SweepEntry { f4: 5, f8: 6, fc: 0, f10: 2 }; 5];
        es[1].f10 = 0;
        let mut n = 0;
        sweep_entries(&mut es, &mut |_| n += 1);
        assert_eq!(n, 4);
        assert_eq!(es[0].fc, 5);
        assert_eq!(es[1].f4, 5);
    }
}
