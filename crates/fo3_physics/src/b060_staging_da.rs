//! ステージング領域 DA の下書き（基数ソート・掃引衝突・符号マスク・幾何補助）。
//! 配置先: crates/fo3_physics/src/b060_staging_da.rs

/// 衝突エントリ処理へ 2 引数を転送する（G350:148）。エントリ識別子はシーム。
pub fn forward_collision_entry(a: i32, b: i32, process: impl FnOnce(i32, i32)) {
    process(a, b);
}

/// 16 ビット引数から浮動小数を作る（G350:149 / G350:254）: 1.0 のビット列へ
/// (引数 & 0xFFFFFFF8) << 28 を OR する。
pub fn float_from_shifted_bits(arg: u16) -> f32 {
    let mut bits: u32 = 1.0f32.to_bits();
    bits |= ((arg as u32) & 0xffff_fff8) << 28;
    f32::from_bits(bits)
}

/// 委譲先の結果が非ゼロならそれを、ゼロなら 1 を返す（G350:177 / G350:197 共通形）。
pub fn fallback_one(result: i32) -> i32 {
    if result != 0 {
        result
    } else {
        1
    }
}

/// 6 個の符号なし整数を +0x08 から 4 バイト間隔で写す（G350:181）。
pub fn assign_from_source(dst: &mut [u32; 6], src: &[u32; 6]) {
    dst.copy_from_slice(src);
}

/// 6 個の符号なし整数を +0x20 側のフィールド群へ写す（G350:182）。表現は同じ配列で表す。
pub fn set_values(dst: &mut [u32; 6], src: &[u32; 6]) {
    dst.copy_from_slice(src);
}

/// 同じバイト値を +0x1C と +0x64 へ書く（G350:183）。
pub fn set_two_bytes(field1c: &mut u8, field64: &mut u8, value: u8) {
    *field1c = value;
    *field64 = value;
}

/// モード付き初期化の対象（G350:184）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModeInit {
    /// 仮想表識別子（シーム）。
    pub vtable_id: u32,
    /// +0x10（初期 5）。
    pub field10: i32,
    /// +0x0C（初期 5）。
    pub field0c: i32,
    /// +0x04（初期 1000）。
    pub field04: i32,
    /// +0x08（初期 10、モード 1 では 30）。
    pub field08: i32,
    /// +0x14（初期 1）。
    pub field14: i32,
}

/// モードで初期化する（G350:184）: 既定値を書き、モード 0/1 で仮想表と一部値を差し替える。
pub fn mode_init(mode: i32, default_id: u32, mode0_id: u32, mode1_id: u32) -> ModeInit {
    let mut s = ModeInit {
        vtable_id: default_id,
        field10: 5,
        field0c: 5,
        field04: 1000,
        field08: 10,
        field14: 1,
    };
    match mode {
        0 => s.vtable_id = mode0_id,
        1 => {
            s.vtable_id = mode1_id;
            s.field08 = 30;
        }
        _ => {}
    }
    s
}

/// 単位スケール初期化（G350:185）: 先頭 5 つを 1.0 にし、最後を定数シーム値にする。
pub fn unit_init(last: f32) -> [f32; 6] {
    [1.0, 1.0, 1.0, 1.0, 1.0, last]
}

/// 6 個の整数を写す（G350:186）。
pub fn copy_six_ints(dst: &mut [i32; 6], src: &[i32; 6]) {
    dst.copy_from_slice(src);
}

/// 整数配列から作る対象（G350:187）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FromInts {
    /// 有効フラグ（初期 1）。
    pub enabled: u8,
    /// 仮想表識別子（シーム）。
    pub vtable_id: u32,
    /// 単位スケール部（G350:185 で初期化）。
    pub component: [f32; 6],
    /// 写した 6 整数。
    pub values: [i32; 6],
}

/// 整数配列から作る（G350:187）: 有効化し、単位部を初期化してから 6 整数を写す。
pub fn from_ints(data: &[i32; 6], vtable_id: u32, last: f32) -> FromInts {
    let mut values = [0i32; 6];
    copy_six_ints(&mut values, data);
    FromInts {
        enabled: 1,
        vtable_id,
        component: unit_init(last),
        values,
    }
}

/// 基底生成を呼んで仮想表を差し替える対象（G350:191）。
pub fn construct_with_base(a: i32, base: impl FnOnce(i32, i32), vtable_id: u32) -> u32 {
    base(a, 0);
    vtable_id
}

/// 8/8 初期化（G350:193）。
pub fn size8_init() -> (i32, i32) {
    (8, 8)
}

/// 高速呼び出し規約の初期化対象（G350:194）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FastInit {
    /// +0x06 の値（初期 1）。
    pub flag6: u16,
    /// 仮想表識別子（シーム）。
    pub vtable_id: u32,
    /// +0x08 の値。
    pub field08: usize,
    /// +0x0C の値。
    pub field0c: usize,
    /// +0x10 の値（初期 0）。
    pub field10: u32,
}

/// 初期化する（G350:194）: フラグと仮想表を置き、元から 2 ワードを写し、+0x10 を 0 にする。
pub fn fast_init(src: &[usize; 2], vtable_id: u32) -> FastInit {
    FastInit {
        flag6: 1,
        vtable_id,
        field08: src[0],
        field0c: src[1],
        field10: 0,
    }
}

/// 基数ソートのレコード（キーと値）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct RadixRecord {
    /// ソートキー。
    pub key: u32,
    /// 付随値。
    pub value: u32,
}

/// 基数ソート（G350:206）。4 本のヒストグラムを作り、累積カーソルで 4 桁の安定振り分けを行う。
/// 作業領域は引数のスクラッチで、結果は元の配列へ戻る。
pub fn radix_sort(records: &mut [RadixRecord], scratch: &mut [RadixRecord]) {
    let count = records.len();
    if count == 0 {
        return;
    }
    let mut histograms = [[0u32; 256]; 4];
    for r in records.iter() {
        for (d, h) in histograms.iter_mut().enumerate() {
            h[((r.key >> (8 * d)) & 0xff) as usize] += 1;
        }
    }
    // 桁ごとの開始位置（累積）。
    let mut cursors = [[0usize; 256]; 4];
    for d in 0..4 {
        let mut acc = 0usize;
        for b in 0..256 {
            cursors[d][b] = acc;
            acc += histograms[d][b] as usize;
        }
    }
    // 偶数桁: records -> scratch、奇数桁: scratch -> records の交互振り分け（原典のカーソル初期配置と等価）。
    let mut src_is_records = true;
    for d in 0..4 {
        let shift = 8 * d;
        if src_is_records {
            let mut cur = cursors[d];
            for i in 0..count {
                let r = records[i];
                let b = ((r.key >> shift) & 0xff) as usize;
                scratch[cur[b]] = r;
                cur[b] += 1;
            }
        } else {
            let mut cur = cursors[d];
            for i in 0..count {
                let r = scratch[i];
                let b = ((r.key >> shift) & 0xff) as usize;
                records[cur[b]] = r;
                cur[b] += 1;
            }
        }
        src_is_records = !src_is_records;
    }
    // 4 桁終えた時点で結果は records 側にある（偶数回往復）。
}

/// 重複判定（G350:231）: 先頭 3 値のいずれかが重なれば 1、そうでなければ 0 を結果へ書いて返す。
pub fn check_duplicate_values(values: &[i32; 3]) -> u8 {
    if values[0] == values[1] || values[0] == values[2] || values[1] == values[2] {
        1
    } else {
        0
    }
}

fn shuffle4(v: [f32; 4], imm: u8) -> [f32; 4] {
    [
        v[(imm & 3) as usize],
        v[((imm >> 2) & 3) as usize],
        v[((imm >> 4) & 3) as usize],
        v[((imm >> 6) & 3) as usize],
    ]
}
fn mul4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn sub4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

/// 三角形レコード（頂点添字 3 つ）。
#[derive(Clone, Copy, Debug, Default)]
pub struct TriRecord {
    /// +0x00 の添字。
    pub i0: usize,
    /// +0x04 の添字。
    pub i4: usize,
    /// +0x08 の添字。
    pub i8: usize,
}

/// 三角形面積和（G350:232）: 各レコードについてシャッフル積の横和を累積し、除数シームで割る。
pub fn tri_area_sum(vertices: &[[f32; 4]], records: &[TriRecord], divisor: f32) -> f32 {
    let mut sum = 0.0f32;
    for rec in records {
        let a = vertices[rec.i8];
        let b = vertices[rec.i4];
        let c = vertices[rec.i0];
        let ad = shuffle4(a, 0xd2);
        let bc = shuffle4(b, 0xc9);
        let first = mul4(bc, ad);
        let ac = shuffle4(a, 0xc9);
        let bd = shuffle4(b, 0xd2);
        let second = mul4(ac, bd);
        let product = mul4(sub4(first, second), c);
        let value = product[2] + (product[1] + product[0]);
        sum += value;
    }
    sum / divisor
}

/// 3 次元ベクトル演算。
pub type V3 = [f32; 3];
fn vsub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn vcross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn vdot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn vnorm(v: V3) -> V3 {
    let l = vdot(v, v).sqrt();
    if l == 0.0 {
        return v;
    }
    [v[0] / l, v[1] / l, v[2] / l]
}
fn vneg(v: V3) -> V3 {
    [-v[0], -v[1], -v[2]]
}

/// 四角形から平面を作る（G350:248）: 点・法線を出し、符号マスクで法線を反転し ~mask & 7 を返す。
pub fn plane_from_quad(rows: &[V3; 4], separating: V3) -> (V3, V3, i32) {
    let (a, b, c, d) = (rows[0], rows[1], rows[2], rows[3]);
    let point = a;
    let u = vsub(d, c);
    let v = vsub(b, d);
    let w = vsub(c, b);
    let mut n = vnorm(vcross(u, v));
    let ac = vsub(a, c);
    let ad = vsub(a, d);
    let ab = vsub(a, b);
    let p = vcross(ac, u);
    let q = vcross(ad, v);
    let r = vcross(ab, w);
    let dots = [vdot(p, separating), vdot(q, separating), vdot(r, separating), vdot(n, separating)];
    let mut mask = 0i32;
    for (i, dval) in dots.iter().enumerate() {
        if *dval < 0.0 {
            mask |= 1 << i;
        }
    }
    if mask & 8 != 0 {
        n = vneg(n);
    }
    (point, n, !mask & 7)
}

/// 頂点ブロックから平面を作る（G350:249）: 原点・方向・法線を出し、同様にマスクを返す。
/// 原点は方向と法線の内積ぶん法線方向へずらす。
pub fn plane_from_vertices(a: V3, b: V3, c: V3, d: V3, block_dir: V3) -> (V3, V3, V3, i32) {
    let mut origin = a;
    let direction = vsub(b, a);
    let e0 = vsub(d, c);
    let e1 = vsub(b, d);
    let e2 = vsub(c, b);
    let mut normal = vnorm(vcross(e0, e1));
    let a0 = vsub(a, c);
    let a1 = vsub(a, d);
    let a2 = vsub(a, b);
    let pt0 = vcross(a0, e0);
    let pt1 = vcross(a1, e1);
    let pt2 = vcross(a2, e2);
    let dots = [
        vdot(normal, block_dir),
        vdot(pt0, block_dir),
        vdot(pt1, block_dir),
        vdot(pt2, block_dir),
    ];
    // 原典の fourDots は (normal, pt0, pt1, pt2) の順で符号を見る。
    let dist = vdot(direction, normal);
    origin = [
        origin[0] + dist * normal[0],
        origin[1] + dist * normal[1],
        origin[2] + dist * normal[2],
    ];
    let mut mask = 0i32;
    for (i, dval) in dots.iter().enumerate() {
        if *dval < 0.0 {
            mask |= 1 << i;
        }
    }
    if mask & 8 != 0 {
        normal = vneg(normal);
    }
    (origin, direction, normal, !mask & 7)
}

