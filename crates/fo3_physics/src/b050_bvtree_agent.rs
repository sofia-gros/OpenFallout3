//! BV ツリー流れエージェントの受け渡しラッパ群。
//!
//! 本体処理は名前つきシームとして受け取り、引数の入れ替え・コレクタの
//! 組み立て・生成サイズなどの要素列をここで再現する。

/// オブジェクトを指す識別子（元のポインタの代わり）。
pub type ObjectId = usize;

/// 反転フラグ付きコレクタ。元の受け口と反転値 0 を持つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlipCollector {
    /// 元のコレクタ
    pub collector: ObjectId,
    /// 反転フラグ（常に 0 で組み立てる）
    pub flip: u8,
}

/// 本体へ (第2, 第1, 第3, 反転コレクタ) の順で渡す。
pub fn dispatch_flipped(
    process: &mut dyn FnMut(ObjectId, ObjectId, ObjectId, &FlipCollector),
    body_a: ObjectId,
    body_b: ObjectId,
    arg3: ObjectId,
    original_collector: ObjectId,
) {
    let collector = FlipCollector { collector: original_collector, flip: 0 };
    process(body_b, body_a, arg3, &collector);
}

/// ペイロード付き反転コレクタで本体へ (第2, 第1, 第3, コレクタ) の順で渡す。
pub fn dispatch_flipped_with_payload(
    process: &mut dyn FnMut(ObjectId, ObjectId, ObjectId, ObjectId),
    a1: ObjectId,
    a2: ObjectId,
    a3: ObjectId,
    payload: ObjectId,
) {
    let _collector_payload = payload;
    process(a2, a1, a3, payload);
}

/// 5 引数をそのまま後段へ転送するアダプタ。
pub fn adapter_forward_five(
    target: &mut dyn FnMut(ObjectId, ObjectId, ObjectId, ObjectId, ObjectId),
    a: ObjectId,
    b: ObjectId,
    c: ObjectId,
    d: ObjectId,
    e: ObjectId,
) {
    target(a, b, c, d, e);
}

/// 内部状態 (+0x30 相当) を使う演算を呼び、最後に終了処理へ 1 を渡す。
pub fn run_operation_then_finish(
    run: &mut dyn FnMut(i32, i32, i32),
    finish: &mut dyn FnMut(i32),
    field_at_0c: i32,
    field_at_08: i32,
    value: i32,
) {
    run(field_at_0c, field_at_08, value);
    finish(1);
}

/// 内部状態へ整数値を渡す。
pub fn set_value_on_inner_state(target: &mut dyn FnMut(i32), value: i32) {
    target(value);
}

/// 内部状態へ (実数, 実数, オブジェクト) を渡す。
pub fn set_pair_on_inner_state(target: &mut dyn FnMut(f32, f32, ObjectId), a: f32, b: f32, c: ObjectId) {
    target(a, b, c);
}

/// エージェント生成のシーム群。
pub struct AgentFactorySeams<'a> {
    /// (第2, 第1, 文脈) から種別 0/1/2 を返す分類シーム
    pub classify: &'a dyn Fn(ObjectId, ObjectId, ObjectId) -> i32,
    /// 56 バイト級オブジェクトを生成して初期化するシーム（サイズ, 第2, 第1, 文脈, フラグ）
    pub make56: &'a mut dyn FnMut(usize, ObjectId, ObjectId, ObjectId, u32) -> ObjectId,
    /// 64 バイト級オブジェクトを生成して初期化するシーム
    pub make64: &'a mut dyn FnMut(usize, ObjectId, ObjectId, ObjectId, u32) -> ObjectId,
}

/// フラグがある場合は分類結果で生成種別を選び、無い場合は 64 バイト級をフラグ 0 で生成する。
/// 分類 1 ではサイズ 0x38、それ以外 (0, 2) では 0x40 を使い、未知の分類では 0 を返す。
pub fn create_agent_classified(
    seams: &mut AgentFactorySeams,
    second: ObjectId,
    first: ObjectId,
    context: ObjectId,
    flags: ObjectId,
) -> ObjectId {
    if flags != 0 {
        match (seams.classify)(second, first, context) {
            1 => return (seams.make56)(0x38, second, first, context, flags as u32),
            0 | 2 => return (seams.make64)(0x40, second, first, context, flags as u32),
            _ => return 0,
        }
    }
    (seams.make64)(0x40, first, second, context, 0)
}

/// ヘルパ経由の生成。分類 1 では 56 バイト級、それ以外 (0, 2) では 64 バイト級、
/// 未知の分類では 0、フラグ無しでは (第2, 第1) の順のまま 64 バイト級をフラグ 0 で作る。
pub fn create_agent_classified_via_helpers(
    seams: &mut AgentFactorySeams,
    first: ObjectId,
    second: ObjectId,
    context: ObjectId,
    flags: u32,
) -> ObjectId {
    if flags != 0 {
        match (seams.classify)(second, first, context) {
            1 => return (seams.make56)(0x38, second, first, context, flags),
            0 | 2 => return (seams.make64)(0x40, second, first, context, flags),
            _ => return 0,
        }
    }
    (seams.make64)(0x40, second, first, context, 0)
}

/// データ付きコレクタを組み立て、(第2, 第1, 第3) の順で本体へ渡す。
pub fn dispatch_with_data_collector(
    process: &mut dyn FnMut(i32, i32, i32, i32),
    arg1: i32,
    arg2: i32,
    arg3: i32,
    collector_data: i32,
) {
    process(arg2, arg1, arg3, collector_data);
}

/// フィールド入れ替え対象の状態。
#[derive(Clone, Debug, PartialEq)]
pub struct FieldSwapState {
    /// ニブルの低位側
    pub nibble_low: u8,
    /// ニブルの高位側
    pub nibble_high: u8,
    /// 第8バイト
    pub byte08: u8,
    /// 第9バイト
    pub byte09: u8,
    /// 16 ビット要素列
    pub words: Vec<u16>,
}

impl FieldSwapState {
    /// ニブル対、バイト対、添字位置の要素対を入れ替え、条件を満たせば第1・第2要素も入れ替える。
    pub fn swap_fields(&mut self) {
        std::mem::swap(&mut self.nibble_low, &mut self.nibble_high);
        std::mem::swap(&mut self.byte08, &mut self.byte09);
        let index = self.byte08 as usize + self.byte09 as usize - 1;
        self.words.swap(0, index);
        if (self.byte08 & self.byte09) == 2 && self.words.len() > 2 {
            self.words.swap(1, 2);
        }
    }
}

/// フラグ 0 の一時データ付きで本体へ (第2, 第1, 第3, 一時データ) の順で渡す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlaggedDispatchData {
    /// 引き渡す第4値
    pub value: u32,
    /// フラグ（常に 0）
    pub flag: u8,
}

/// 一時データを組み立てて転送する。
pub fn dispatch_with_flag(
    target: &mut dyn FnMut(ObjectId, ObjectId, ObjectId, &FlaggedDispatchData),
    a1: ObjectId,
    a2: ObjectId,
    a3: ObjectId,
    a4: u32,
) {
    let data = FlaggedDispatchData { value: a4, flag: 0 };
    target(a2, a1, a3, &data);
}

/// 結合データ付き呼び出しのデータ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundCallData {
    /// 第4引数の値
    pub value: u32,
    /// 結合先の値（外部グローバルの内容。名前つきシームとして引数で受ける）
    pub bound: u32,
    /// 記述子の番地
    pub descriptor: usize,
}

/// 結合データを組み立て、(第2, 第1, 第3, データ) の順で転送する。
pub fn dispatch_with_bound_data(
    target: &mut dyn FnMut(ObjectId, ObjectId, u32, &BoundCallData),
    first: ObjectId,
    second: ObjectId,
    third: u32,
    fourth: u32,
    bound_value: u32,
) {
    let data = BoundCallData { value: fourth, bound: bound_value, descriptor: 0x010c_e7fc };
    target(second, first, third, &data);
}

/// 対象の呼び出しを (第2, 第1, 第3, 第4) の順序へ入れ替えて実行し、結果を返す。
pub fn call_target_swapped(
    target: &mut dyn FnMut(i32, i32, i32, i32) -> u32,
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
) -> i32 {
    target(arg1 as i32, arg0 as i32, arg2 as i32, arg3 as i32) as i32
}

/// 閾値つきコレクタを組み立て、(第2, 第1, 第3, コレクタ) の順で転送する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThresholdCollector {
    /// 閾値（外部グローバルの内容。名前つきシームとして引数で受ける）
    pub threshold: u32,
    /// 第4引数のオブジェクト
    pub object: ObjectId,
}

/// 閾値つきコレクタ転送。
pub fn dispatch_with_threshold_collector(
    target: &mut dyn FnMut(ObjectId, ObjectId, ObjectId, &ThresholdCollector),
    first: ObjectId,
    second: ObjectId,
    third: ObjectId,
    fourth: ObjectId,
    threshold_value: u32,
) {
    let collector = ThresholdCollector { threshold: threshold_value, object: fourth };
    target(second, first, third, &collector);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_fields_basic() {
        let mut s = FieldSwapState { nibble_low: 1, nibble_high: 2, byte08: 1, byte09: 1, words: vec![10, 20, 30] };
        s.swap_fields();
        assert_eq!((s.nibble_low, s.nibble_high), (2, 1));
        // 添字 = 1+1-1 = 1 のため words[0] と words[1] が入れ替わる。
        assert_eq!(s.words[0], 20);
    }

    #[test]
    fn call_target_swaps_first_two() {
        let mut seen = (0, 0);
        let r = call_target_swapped(&mut |a, b, _, _| { seen = (a, b); 7 }, 10, 20, 30, 40);
        assert_eq!(seen, (20, 10));
        assert_eq!(r, 7);
    }
}
