//! ディスパッチ・クエリ転送の下書き（引数入替とデータ構築が中核、実呼び出し先はシーム）。

/// ディスパッチ用データの上限トークン（シーム: 実値はグローバル領域。ここでは識別トークンとして保持）。
pub const BOUND_TOKEN: u32 = 0x0104_da48;
/// ディスクリプタの識別トークン（シーム）。
pub const DESCRIPTOR_TOKEN: u32 = 0x010c_e7fc;
/// コレクタ用テーブルの識別トークン（シーム）。
pub const COLLECTOR_TABLE_TOKEN: u32 = 0x010c_e81c;

/// CPUディスパッチ用データ（値・上限・ディスクリプタの順）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CpuCallData {
    /// 第4引数の値。
    pub value: u32,
    /// 上限トークン。
    pub bound: u32,
    /// ディスクリプタトークン。
    pub descriptor: u32,
}

/// 標準のCPUディスパッチデータを構築する。
pub fn make_cpu_call_data(fourth: u32) -> CpuCallData {
    CpuCallData { value: fourth, bound: BOUND_TOKEN, descriptor: DESCRIPTOR_TOKEN }
}

/// 引数を (第2,第1,第3,データ) の順でディスパッチ先へ渡す共通形。
pub fn dispatch_cpu_swapped(
    first: usize,
    second: usize,
    third: u32,
    fourth: u32,
    sink: &mut dyn FnMut(usize, usize, u32, CpuCallData),
) {
    let data = make_cpu_call_data(fourth);
    sink(second, first, third, data);
}

/// コレクタ（値・フラグ・テーブル）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Collector {
    /// 値。
    pub value: u32,
    /// フラグ（0固定の形が多い）。
    pub flag: u8,
    /// テーブルトークン。
    pub table: u32,
}

/// 引数を (第2,第1,第3,コレクタ) の順で渡すコレクタ転送。
pub fn dispatch_collector_swapped(
    a1: usize,
    a2: usize,
    a3: usize,
    value: u32,
    sink: &mut dyn FnMut(usize, usize, usize, Collector),
) {
    let c = Collector { value, flag: 0, table: COLLECTOR_TABLE_TOKEN };
    sink(a2, a1, a3, c);
}

/// 2引数転送（第1引数は捨て、第2・第3をそのまま渡す）。
pub fn forward_two(_unused: i32, b: usize, c: usize, sink: &mut dyn FnMut(usize, usize)) {
    sink(b, c);
}

/// 4引数を (第2,第1,第3,第4) の順で転送する。
pub fn forward_swapped4(a: i32, b: i32, c: i32, d: i32, sink: &mut dyn FnMut(i32, i32, i32, i32)) {
    sink(b, a, c, d);
}

/// 符号反転コピー付き転送の入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec4Source {
    /// 4成分。
    pub v: [f32; 4],
}

/// クエリ引数オブジェクト。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueryArg {
    /// ディスクリプタトークン。
    pub descriptor: u32,
    /// テーブル/上限トークン。
    pub bound: u32,
    /// ベクトル。
    pub v: [f32; 4],
    /// 追加値。
    pub x: i32,
}

/// ベクトルを符号反転コピーし、クエリ引数を1つ（第5引数が0でない場合は2つ）構築して (b,a) 順で呼ぶ。
pub fn linear_cast_negated(
    a: i32,
    b: i32,
    src: &Vec4Source,
    d: i32,
    e: i32,
    sink: &mut dyn FnMut(i32, i32, [f32; 4], QueryArg, Option<QueryArg>),
) {
    let mut copy = src.v;
    for c in copy.iter_mut() {
        *c = -*c;
    }
    let qa = QueryArg { descriptor: DESCRIPTOR_TOKEN, bound: COLLECTOR_TABLE_TOKEN, v: src.v, x: d };
    if e != 0 {
        let qb = QueryArg { descriptor: DESCRIPTOR_TOKEN, bound: COLLECTOR_TABLE_TOKEN, v: src.v, x: e };
        sink(b, a, copy, qa, Some(qb));
    } else {
        sink(b, a, copy, qa, None);
    }
}

/// 検索オブジェクトの転送: 引数順を (arg1,arg0,arg2,arg3) に入替えて呼び結果を返す。
pub fn search_forward(
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    sink: &dyn Fn(i32, i32, i32, i32) -> u32,
) -> i32 {
    sink(arg1 as i32, arg0 as i32, arg2 as i32, arg3 as i32) as i32
}

/// コールバック状態（値・フラグ・整数テーブル参照）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CallbackState {
    /// 値。
    pub value: i32,
    /// フラグ（0固定）。
    pub flag: u8,
    /// テーブルトークン。
    pub table: u32,
}

/// 状態を構築し (b,a,c,状態) の順で呼ぶ。
pub fn holder_forward(a: i32, b: i32, c: i32, value: i32, sink: &mut dyn FnMut(i32, i32, i32, CallbackState)) {
    let s = CallbackState { value, flag: 0, table: COLLECTOR_TABLE_TOKEN };
    sink(b, a, c, s);
}

/// 更新対象の列挙転送: 非Noneの各対象へ (a,b,c) で更新を呼ぶ。
pub fn update_all_targets(targets: &[Option<usize>], a: f32, b: f32, c: i32, sink: &mut dyn FnMut(usize, f32, f32, i32)) {
    for t in targets {
        if let Some(id) = t {
            sink(*id, a, b, c);
        }
    }
}

/// ディスパッチャ経由で新規エージェントを得る転送（戻り値をそのまま返す）。
pub fn get_new_agent_via_dispatcher(
    dispatcher_result: usize,
) -> usize {
    dispatcher_result
}

/// 最接近点クエリ: クエリ構造体（ディスクリプタ・上限・フィルタ）を構築し (b,a,c,クエリ) で呼ぶ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClosestQuery {
    /// ディスクリプタ。
    pub descriptor: u32,
    /// 上限。
    pub bound: u32,
    /// フィルタ。
    pub filter: u32,
}

/// 最接近点クエリを実行する。
pub fn query_closest_points(a: usize, b: usize, c: usize, filter: u32, sink: &mut dyn FnMut(usize, usize, usize, ClosestQuery)) {
    let q = ClosestQuery { descriptor: DESCRIPTOR_TOKEN, bound: BOUND_TOKEN, filter };
    sink(b, a, c, q);
}

/// 生成バッファ（テーブル・値0・追加値）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpawnedBuffer {
    /// テーブルトークン。
    pub table: u32,
    /// ワード04（0固定）。
    pub word04: i32,
    /// 追加値。
    pub extra: i32,
}

/// バッファを構築し (b,a,c,バッファ) で呼ぶ。
pub fn init_spawned_buffer(a: i32, b: i32, c: i32, d: i32, sink: &mut dyn FnMut(i32, i32, i32, SpawnedBuffer)) {
    let buf = SpawnedBuffer { table: COLLECTOR_TABLE_TOKEN, word04: 0, extra: d };
    sink(b, a, c, buf);
}

/// 距離クエリ文脈（ポインタトークン・最大距離トークン・選択肢）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanceContext {
    /// ポインタトークン。
    pub pointer: u32,
    /// 最大距離トークン。
    pub max_distance: u32,
    /// 選択肢。
    pub option: i32,
}

/// 文脈を構築し (arg1,arg0,arg2,文脈) で呼ぶ。
pub fn distance_query_forward(arg0: i32, arg1: i32, arg2: i32, option: i32, sink: &mut dyn FnMut(i32, i32, i32, DistanceContext)) {
    let ctx = DistanceContext { pointer: DESCRIPTOR_TOKEN, max_distance: BOUND_TOKEN, option };
    sink(arg1, arg0, arg2, ctx);
}

/// 汎用構造体（末尾値・フラグ・テーブル）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GenericStruct {
    /// 末尾値。
    pub g: usize,
    /// フラグ（0固定）。
    pub f: i32,
    /// テーブルトークン。
    pub e: u32,
}

/// 構造体を構築し (b,a,c,構造体) で呼ぶ。
pub fn generic_struct_forward(a: usize, b: usize, c: usize, d: usize, sink: &mut dyn FnMut(usize, usize, usize, GenericStruct)) {
    let s = GenericStruct { g: d, f: 0, e: COLLECTOR_TABLE_TOKEN };
    sink(b, a, c, s);
}

/// 対称コレクタ包み（出力参照・フラグ・テーブル）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SymmetricCollector {
    /// テーブルトークン。
    pub table: u32,
    /// ワード04（0固定）。
    pub word04: i32,
    /// 出力参照。
    pub output: usize,
}

/// 対称転送: コレクタを構築し (b,a,入力,コレクタ) で呼ぶ。
pub fn symmetric_forward(a: usize, b: usize, input: usize, output: usize, sink: &mut dyn FnMut(usize, usize, usize, SymmetricCollector)) {
    let col = SymmetricCollector { table: COLLECTOR_TABLE_TOKEN, word04: 0, output };
    sink(b, a, input, col);
}

/// フィルタ付きコレクタを構築して (b,a,入力,コレクタ) で呼ぶ転送。
pub fn filtered_collector_forward(a: usize, b: usize, input: usize, filter: i32, sink: &mut dyn FnMut(usize, usize, usize, Collector)) {
    let col = Collector { value: filter as u32, flag: 0, table: COLLECTOR_TABLE_TOKEN };
    sink(b, a, input, col);
}

/// ラッパ転送: バッファ（追加値・0・テーブル）を構築し (b,a,c,バッファ) で呼ぶ。
pub fn wrapper_forward(a: i32, b: i32, c: i32, d: i32, sink: &mut dyn FnMut(i32, i32, i32, SpawnedBuffer)) {
    init_spawned_buffer(a, b, c, d, sink);
}

/// オブジェクト生成付き転送: 値で一時オブジェクトを構築し (b,a,c,オブジェクト) の結果を返す。
pub fn create_and_forward(a: usize, b: usize, c: usize, value: i32, sink: &dyn Fn(usize, usize, usize, i32) -> usize) -> usize {
    sink(b, a, c, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_data_fields() {
        let d = make_cpu_call_data(42);
        assert_eq!(d.value, 42);
        assert_eq!(d.bound, BOUND_TOKEN);
        assert_eq!(d.descriptor, DESCRIPTOR_TOKEN);
    }
    #[test]
    fn swapped_dispatch_order() {
        let mut got = Vec::new();
        dispatch_cpu_swapped(10, 20, 3, 4, &mut |s, f, t, d| got.push((s, f, t, d.value)));
        assert_eq!(got, vec![(20, 10, 3, 4)]);
    }
    #[test]
    fn negated_copy() {
        let src = Vec4Source { v: [1.0, -2.0, 3.0, -4.0] };
        let mut out = None;
        linear_cast_negated(1, 2, &src, 5, 0, &mut |b, a, copy, qa, qb| {
            assert_eq!((b, a), (2, 1));
            assert!(qb.is_none());
            assert_eq!(qa.x, 5);
            out = Some(copy);
        });
        assert_eq!(out, Some([-1.0, 2.0, -3.0, 4.0]));
    }
    #[test]
    fn search_swaps_first_two() {
        let r = search_forward(1, 2, 3, 4, &|a, b, c, d| {
            assert_eq!((a, b, c, d), (2, 1, 3, 4));
            99
        });
        assert_eq!(r, 99);
    }
}
