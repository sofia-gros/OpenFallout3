//! 中核計算の下書き: 値コピー・補間・並べ替え・高さ場サンプル・計数ソート等。
//!
//! 一致基準は計算トレース（評価順・反復順・代入順・定数）。外部呼び出しが
//! 必要な箇所は名前つきシーム（クロージャ）として受け取る。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// ゼロ／イチの短い印と 2 つのゼロ初期化ベクトルを持つレコードを生成する。
#[derive(Debug, PartialEq)]
pub struct ZeroOneRecord {
    /// 常に 0。
    pub zero: u16,
    /// 常に 1。
    pub one: u16,
    /// ゼロ初期化ベクトルその 1。
    pub first_vec: Vec4,
    /// ゼロ初期化ベクトルその 2。
    pub second_vec: Vec4,
}

/// レコードを生成する（印は 0 と 1、ベクトルは共に全成分 0）。
pub fn new_zero_one_record() -> ZeroOneRecord {
    ZeroOneRecord { zero: 0, one: 1, first_vec: [0.0; 4], second_vec: [0.0; 4] }
}

/// 2 つの対象へ、それぞれ自分の係数を掛けて内側処理へも渡す対象。
#[derive(Debug, PartialEq)]
pub struct ScalableTarget {
    /// 係数が掛かる値。
    pub scale_value: f32,
    /// 内側処理へ渡された係数の記録（シーム呼び出しの観測用）。
    pub inner_received: Vec<f32>,
}

/// 自分の 2 係数で 2 対象を順に拡大する（第 1 対象に第 1 係数、第 2 対象に第 2 係数）。
pub fn scale_two_targets(factors: [f32; 2], first: &mut ScalableTarget, second: &mut ScalableTarget) {
    let x = factors[0];
    let y = factors[1];
    first.scale_value *= x;
    first.inner_received.push(x);
    second.scale_value *= y;
    second.inner_received.push(y);
}

/// 16 個の全域ブレンド状態（2 つの 8 成分ソースから書き込む）。
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct BlendState {
    /// 16 成分の状態値。
    pub values: [f32; 16],
}

impl BlendState {
    /// 全て 0 で生成する。
    pub fn new() -> Self {
        Self { values: [0.0; 16] }
    }
    /// 第 1 ソースを前半 8 成分へ、第 2 ソースを後半 8 成分へ順に書き込む。
    pub fn store_sources(&mut self, src1: &[f32; 8], src2: &[f32; 8]) {
        for i in 0..8 {
            self.values[i] = src1[i];
        }
        for i in 0..8 {
            self.values[8 + i] = src2[i];
        }
    }
    /// 自分の係数で 2 つの 8 成分列を全域状態とブレンドする。
    /// 各 4 成分ブロックは `d = d * t + o * (1 - t)` を成分順に適用する。
    pub fn blend_with_state(&self, factor: f32, first: &mut [f32; 8], second: &mut [f32; 8]) {
        fn blend_block(dst: &mut [f32; 4], other: &[f32], t: f32) {
            let s = 1.0 - t;
            for i in 0..4 {
                dst[i] = dst[i] * t + other[i] * s;
            }
        }
        let mut block = [first[0], first[1], first[2], first[3]];
        blend_block(&mut block, &self.values[0..4], factor);
        first[0..4].copy_from_slice(&block);
        let mut block = [first[4], first[5], first[6], first[7]];
        blend_block(&mut block, &self.values[4..8], factor);
        first[4..8].copy_from_slice(&block);
        let mut block = [second[0], second[1], second[2], second[3]];
        blend_block(&mut block, &self.values[8..12], factor);
        second[0..4].copy_from_slice(&block);
        let mut block = [second[4], second[5], second[6], second[7]];
        blend_block(&mut block, &self.values[12..16], factor);
        second[4..8].copy_from_slice(&block);
    }
}

impl Default for BlendState {
    fn default() -> Self {
        Self::new()
    }
}

/// インデックスで引いた頂点の出力レコード（最後の成分はタグで上書きされる）。
#[derive(Debug, PartialEq)]
pub struct GatheredVertex {
    /// 元データの先頭 3 成分。
    pub xyz: [f32; 3],
    /// タグ（インデックスと 0x3f000000 の OR）のビット列。
    pub tag_bits: u32,
}

/// バイト列データから、インデックス列の順に頂点を集める。
/// 反復は count-1 から 0 へ数えるが、読み書きは共に前方向へ進む。
/// 各頂点の 4 番目は元の値で埋めた後にタグで上書きされる。
pub fn gather_vertices(data: &[u8], indices: &[u16], count: i32) -> Vec<GatheredVertex> {
    let mut out = Vec::new();
    let mut read = 0usize;
    let mut i = count - 1;
    while i >= 0 {
        let idx = indices[read] as usize;
        read += 1;
        let base = idx;
        let mut comp = [0.0f32; 4];
        for (k, c) in comp.iter_mut().enumerate() {
            let off = base + k * 4;
            *c = f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
        }
        let _initial_w = comp[3];
        out.push(GatheredVertex { xyz: [comp[0], comp[1], comp[2]], tag_bits: (idx as u32) | 0x3f00_0000 });
        i -= 1;
    }
    out
}

/// 2 ベクトルの和を出し、各成分へ 0.5 を順に掛ける（中点）。
pub fn midpoint_of_sum(a: Vec4, b: Vec4) -> Vec4 {
    let mut out = [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]];
    out[0] *= 0.5;
    out[1] *= 0.5;
    out[2] *= 0.5;
    out[3] *= 0.5;
    out
}

/// 自分の 4 成分をそのまま出力へコピーする。
pub fn copy_vec4_out(source: Vec4) -> Vec4 {
    source
}

/// 自分の 8 成分をそのまま出力へコピーする。
pub fn copy_vec8_out(source: [f32; 8]) -> [f32; 8] {
    source
}

/// ソート対象オブジェクト（優先度と 3 成分位置を持つ）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SortObject {
    /// 優先度。
    pub priority: i32,
    /// 位置 3 成分。
    pub position: [f32; 3],
}

impl SortObject {
    /// 位置の二乗長（x*x + y*y + z*z の順）。
    pub fn length_squared(&self) -> f32 {
        self.position[0] * self.position[0] + self.position[1] * self.position[1] + self.position[2] * self.position[2]
    }
}

/// エントリ列を二重ループで並べ替える。
/// 先行側の優先度が小さい場合は次へ進み、同点かつ先行側の二乗長が小さい場合も次へ進む。
/// それ以外は 2 エントリを入れ替える。
pub fn sort_entries<T: Copy>(entries: &mut [T], object_of: &dyn Fn(&T) -> SortObject) {
    let n = entries.len() as i32;
    for i in 0..(n - 1) {
        for j in (i + 1)..n {
            let a = object_of(&entries[i as usize]);
            let b = object_of(&entries[j as usize]);
            if a.priority < b.priority {
                continue;
            }
            if a.priority == b.priority && a.length_squared() < b.length_squared() {
                continue;
            }
            entries.swap(i as usize, j as usize);
        }
    }
}

/// 高さ場のサンプル結果。
#[derive(Debug, PartialEq)]
pub struct TerrainSample {
    /// 法線 4 成分（初期値 1 で、0 番と 2 番だけ差分で上書きされる）。
    pub normal: [f32; 4],
    /// 補間された高さ。
    pub height: f32,
    /// どちらの三角形を使ったか（1 または 0）。
    pub flag: i32,
}

/// 高さ取得シームを使って 1 セル分をサンプルする。
/// fx + fy が 1 より大きい場合は対角側の三角形、そうでなければ原点側を使う。
pub fn sample_terrain_cell(x: i32, y: i32, fx: f32, fy: f32, get_h: &mut dyn FnMut(i32, i32) -> f32) -> TerrainSample {
    let mut normal = [1.0f32; 4];
    let h10 = get_h(x + 1, y);
    let h01 = get_h(x, y + 1);
    if fx + fy > 1.0 {
        let h11 = get_h(x + 1, y + 1);
        let dx = h11 - h01;
        let dy = h11 - h10;
        let height = h10 + dy * fy + dx * (fx - 1.0);
        normal[0] = -dx;
        normal[2] = -dy;
        TerrainSample { normal, height, flag: 1 }
    } else {
        let h00 = get_h(x, y);
        let dx = h10 - h00;
        let dy = h01 - h00;
        let height = h00 + dy * fy + dx * fx;
        normal[0] = -dx;
        normal[2] = -dy;
        TerrainSample { normal, height, flag: 0 }
    }
}

/// 2 ベクトルの二乗長から t*t*第二 + 第一 を返すメトリクス。
pub fn metric_t_squared(first: Vec4, second: Vec4, t: f32) -> f32 {
    let second_len = second[0] * second[0] + second[1] * second[1] + second[2] * second[2];
    let first_len = first[0] * first[0] + first[1] * first[1] + first[2] * first[2];
    t * t * second_len + first_len
}

/// キー列を計数ソートで並べ替えたインデックス列を作る。
/// 出力サイズを先に確保し、個数が 0 以下なら何もしない。
/// 累積開始位置を作ってから、キー順に元の位置番号を詰める。
pub fn counting_sort_indices(keys: &[i32], counts: &[i32]) -> Vec<i32> {
    let mut out = vec![0i32; keys.len()];
    let nb = counts.len() as i32;
    if nb <= 0 {
        return out;
    }
    let mut offs = vec![0i32; nb as usize];
    let mut sum = 0i32;
    for i in 0..nb {
        offs[i as usize] = sum;
        sum += counts[i as usize];
    }
    for (i, &k) in keys.iter().enumerate() {
        let idx = offs[k as usize];
        offs[k as usize] = idx + 1;
        out[idx as usize] = i as i32;
    }
    out
}

/// 値ブロック（スカラー 8 個・整数 6 個・係数 12 個）。
#[derive(Debug, Clone, PartialEq)]
pub struct ValueBlock {
    /// 先頭の浮動小数 8 個。
    pub floats: [f32; 8],
    /// 係数の前の浮動小数 1 個。
    pub mid_float: f32,
    /// 整数その 1。
    pub alpha: i32,
    /// 整数その 2。
    pub beta: i32,
    /// コピーされない隙間その 1。
    pub gap_a: i32,
    /// コピーされない隙間その 2。
    pub gap_b: i32,
    /// 整数その 3。
    pub gamma: i32,
    /// 整数その 4。
    pub delta: i32,
    /// 整数その 5。
    pub epsilon: i32,
    /// 整数その 6。
    pub zeta: i32,
    /// 末尾の浮動小数 2 個。
    pub tail_floats: [f32; 2],
    /// 係数 12 個（48 バイト分をまとめてコピーする）。
    pub coefficients: [i32; 12],
}

impl ValueBlock {
    /// 全て 0 で生成する。
    pub fn new() -> Self {
        Self { floats: [0.0; 8], mid_float: 0.0, alpha: 0, beta: 0, gap_a: 0, gap_b: 0, gamma: 0, delta: 0, epsilon: 0, zeta: 0, tail_floats: [0.0; 2], coefficients: [0; 12] }
    }
    /// ソースから指定フィールドを順にコピーする（隙間 2 個はコピーしない）。
    /// 中間値と末尾の浮動小数 2 個もコピー対象であり、コピー前に保持者が
    /// 書き込んだ値はこのコピーで上書きされる。
    pub fn copy_from_block(&mut self, source: &ValueBlock) {
        for i in 0..8 {
            self.floats[i] = source.floats[i];
        }
        self.mid_float = source.mid_float;
        self.alpha = source.alpha;
        self.beta = source.beta;
        self.gamma = source.gamma;
        self.delta = source.delta;
        self.epsilon = source.epsilon;
        self.zeta = source.zeta;
        // 末尾領域のまとめてのコピーは末尾の浮動小数 2 個も含むため上書きされる。
        self.tail_floats = source.tail_floats;
        self.coefficients = source.coefficients;
    }
}

impl Default for ValueBlock {
    fn default() -> Self {
        Self::new()
    }
}

/// パック済みレコードからブロック保持者へ移す際の入力。
#[derive(Debug)]
pub struct PackedRecordView<'a> {
    /// 先頭の整数。
    pub head: i32,
    /// 内蔵ブロック。
    pub block: &'a ValueBlock,
    /// 追加バッファ（あれば 0x1008 バイトをコピーする）。
    pub extra: Option<&'a [u8]>,
}

/// ブロック保持者。
#[derive(Debug, PartialEq)]
pub struct BlockHolder {
    /// 先頭の整数。
    pub head: i32,
    /// 追加バッファのコピー先。
    pub buffer: Vec<u8>,
    /// 内蔵ブロック。
    pub block: ValueBlock,
}

/// レコードから保持者を組み立てる。
/// 手順: ブロックの中間値を最大値で初期化し、保持者の先頭へレコード先頭を入れ、
/// ブロック末尾の 2 浮動小数を 0 にし、ブロック全体をコピーし、
/// 追加バッファがあれば 0x1008 バイトをコピーする。
/// 最大値と 0 の事前書込みはどちらも続くコピーで上書きされるため、
/// 最終状態の中間値と末尾の浮動小数はレコード側ブロックの値になる。
pub fn build_block_holder(record: &PackedRecordView<'_>) -> BlockHolder {
    let mut block = ValueBlock::new();
    block.mid_float = f32::MAX;
    let head = record.head;
    block.tail_floats = [0.0, 0.0];
    block.copy_from_block(record.block);
    // 事前に書いた最大値と 0 はコピーで上書き済み（最終値はレコード側の値）。
    let mut buffer = Vec::new();
    if let Some(extra) = record.extra {
        buffer = extra[..0x1008].to_vec();
    }
    BlockHolder { head, buffer, block }
}

/// フラグ付きアイテムに対する出力先決定。
/// フラグバイトに 0x20 が立っていれば委譲シームを呼び、そうでなければ
/// 番兵ベクトルをコピーした上で最後の成分を -1.70141001e38 で上書きする。
pub fn resolve_flagged_output(
    flag_byte: u8,
    sentinel: Vec4,
    delegate: &mut dyn FnMut(&mut Vec4),
) -> Vec4 {
    if flag_byte & 0x20 != 0 {
        let mut out = [0.0; 4];
        delegate(&mut out);
        return out;
    }
    let mut out = sentinel;
    out[3] = -1.70141001e38;
    out
}
