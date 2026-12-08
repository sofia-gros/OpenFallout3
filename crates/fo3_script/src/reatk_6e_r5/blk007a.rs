//! REATK-R5: f3blk_007a0000 系 9 行の下書き。

/// 007a2e20 の要素。
#[derive(Clone, Copy, Default)]
pub struct Entry7a {
    /// 4 値組
    pub s: (i32, i32, i32, i32),
    /// 大域 (origin 0x0108cba0) から写す値
    pub t: f32,
    /// 整数引数
    pub n: i32,
    /// 小数引数
    pub f: f32,
}

/// 追加 007a2e20: 添字取得 (seam) の位置へ、組・大域値・2 引数を順に書く。
pub fn append_7a2e20(
    entries: &mut [Entry7a],
    next_index: &mut dyn FnMut() -> usize,
    s: (i32, i32, i32, i32),
    f: f32,
    n: i32,
    global_value: f32,
) {
    let idx = next_index();
    entries[idx].s = s;
    entries[idx].t = global_value;
    entries[idx].n = n;
    entries[idx].f = f;
}

/// 排出 007a9c90: 大域 (origin 0x0108c988) の文脈キューに次がある間、
/// 取り出し (どちらも seam) を繰り返す。
pub fn drain_7a9c90(has_next: &mut dyn FnMut() -> bool, pop_next: &mut dyn FnMut()) {
    while has_next() {
        pop_next();
    }
}

/// 廃棄配列 (成長量 1024) の構築結果。
#[derive(Clone, Copy, Default)]
pub struct ScrapArray {
    /// ヒープ取得 (大域 origin 0x01090a78、seam) の結果
    pub allocator: usize,
    /// データ有無 (構築時は無し)
    pub has_data: bool,
    /// 件数
    pub size: u32,
    /// 容量
    pub capacity: u32,
}

fn scrap_array(get_allocator: &mut dyn FnMut() -> usize) -> ScrapArray {
    let allocator = get_allocator();
    ScrapArray { allocator, has_data: false, size: 0, capacity: 0 }
}

/// 構築 007aa200 (ノード要素版)。
pub fn construct_7aa200(get_allocator: &mut dyn FnMut() -> usize) -> ScrapArray { scrap_array(get_allocator) }
/// 構築 007aa390 (リンク要素版)。
pub fn construct_7aa390(get_allocator: &mut dyn FnMut() -> usize) -> ScrapArray { scrap_array(get_allocator) }

/// 007aa320 の構築結果。
#[derive(Clone, Copy, Default)]
pub struct ListCtor {
    /// ヒープ取得 (seam) の結果
    pub allocator_result: i32,
    /// 基底フィールド a
    pub a: i32,
    /// 基底フィールド b
    pub b: i32,
    /// 基底フィールド c
    pub c: i32,
}

/// 構築 007aa320: ヒープ取得結果を入れ、基底 3 フィールドを 0 にする。
pub fn construct_7aa320(get_allocator: &mut dyn FnMut() -> i32) -> ListCtor {
    let mut s = ListCtor::default();
    s.allocator_result = get_allocator();
    s.a = 0;
    s.b = 0;
    s.c = 0;
    s
}

/// 距離二乗の上限 (origin 0x00e1a780 の定数)。
pub const SQ_LIMIT_7AD680: f32 = 4194304.0;

/// 範囲内判定 007ad680: 各点について差の二乗長が上限を超えないときだけ
/// 検査 (seam) を呼び、真なら即座に true。全点で偽なら false。
pub fn any_in_range_7ad680(
    pos: (f32, f32, f32),
    points: &[(f32, f32, f32)],
    check: &mut dyn FnMut(&(f32, f32, f32)) -> bool,
) -> bool {
    for v in points {
        let diff = (v.0 - pos.0, v.1 - pos.1, v.2 - pos.2);
        let d = diff.0 * diff.0 + diff.1 * diff.1 + diff.2 * diff.2;
        if !(d > SQ_LIMIT_7AD680) {
            if check(v) {
                return true;
            }
        }
    }
    false
}

/// 条件付き適用 007bbdb0: フィールドが 0 で取得 (seam) が成功したとき、
/// 大域量 (origin 0x0106caf8、引数で受ける) と真偽 5 つ
/// (真,偽,偽,偽,偽) の選択肢を作って適用 (seam) する。取得は 2 回呼ばれる
/// 本体の形を、seam の 1 回呼びに畳む (named seam: get-twice)。
pub fn maybe_apply_7bbdb0(
    flag_field: i32,
    global_amount: f32,
    get: &mut dyn FnMut() -> Option<usize>,
    apply: &mut dyn FnMut(usize, f32, [bool; 5]),
) {
    if flag_field == 0 {
        if let Some(target) = get() {
            apply(target, global_amount, [true, false, false, false, false]);
        }
    }
}

/// 倍率 007bbf30: フラグのビット 0 が立っていれば値をそのまま、
/// 無ければ係数 (データ大域 origin 0x00f61004 の値フィールド、seam) 倍。
pub fn scaled_7bbf30(value: f32, flags: i32, factor: f32) -> f32 {
    if flags & 1 != 0 { value } else { value * factor }
}

/// 解放 007bdac0: 容量フラグの最上位ビットが無いときだけ、TLS 取得
/// (インポート、seam) で得たヒープへ、容量×8 バイトをタグ 23 で解放する
/// (seam)。TLS 添字の大域は origin 0x010f3170。
pub fn free_7bdac0(
    capacity_flags: u32,
    data_id: usize,
    tls_get: &mut dyn FnMut(u32) -> usize,
    free: &mut dyn FnMut(usize, u32, i32),
) {
    let _ = data_id;
    if capacity_flags & 0x8000_0000 == 0 {
        let capacity = capacity_flags & 0x3fff_ffff;
        let heap = tls_get(0);
        free(heap, capacity * 8, 23);
    }
}
