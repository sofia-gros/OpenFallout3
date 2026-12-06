//! ステージング領域 DC の下書き（制約スキーマ・三重対角分解・ベクトル混合・形状生成）。
//! 配置先: crates/fo3_physics/src/b060_staging_dc.rs

/// メンバへ委譲して自分を返す対象（G350:166）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Delegating {
    /// 委譲回数（シーム呼び出しの記録用ではない、状態として保持する値）。
    pub last_arg: i32,
}

/// メンバの仮想スロット 4 を (引数, 1) で呼び、自分を返す（G350:166）。委譲先はシーム。
pub fn call_v4_and_self(obj: &mut Delegating, arg: i32, delegate: impl FnOnce(i32, i32)) -> &Delegating {
    delegate(arg, 1);
    obj.last_arg = arg;
    obj
}

/// 対象 A（G350:178）。
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjA {
    /// 種別（+0x08 相当、1 始まりで分岐）。
    pub kind: i32,
    /// +0x0C。
    pub f0c: f32,
    /// +0x10。
    pub f10: f32,
    /// +0x14 の共用部（値または関数）。
    pub u14: f32,
    /// +0x14 を関数として使うか（種別 4 のとき）。
    pub u14_is_fn: bool,
    /// +0x18。
    pub f18: f32,
    /// +0x1C。
    pub f1c: f32,
    /// +0x1C の先頭バイト。
    pub f1c_byte: u8,
    /// +0x20。
    pub f20: f32,
}

/// 対象 B（G350:178）。
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjB {
    /// +0x00。
    pub f00: f32,
    /// +0x0C。
    pub f0c: f32,
    /// +0x10。
    pub f10: f32,
    /// +0x14。
    pub f14: f32,
    /// 参照先の +0x00 と +0x0C と +0x10。
    pub p4: [f32; 3],
}

fn clamp01(x: f32) -> f32 {
    if x < 0.0 {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

/// 種別で分岐する 6 値の計算（G350:178）。種別 4 は関数シームへ委譲し、範囲外は何も書かない。
/// 出力順は [sC, s4, s8, s10, t18, s0]。
pub fn compute_six_values(
    a: &ObjA,
    b: &ObjB,
    out: &mut [f32; 6],
    delegate: &dyn Fn(&ObjA, &ObjB, &mut [f32; 6]),
) {
    let (s0, s4, s8, sc, s10, mut t18);
    match a.kind - 1 {
        0 => {
            let bf = b.f10;
            t18 = b.f14;
            let xyz = a.f1c * t18 * b.p4[1];
            let d = t18 - xyz;
            let wz = a.f20 * b.p4[1];
            let mut t = if d.abs() > wz {
                xyz + if d > 0.0 { wz } else { -wz }
            } else {
                t18
            };
            let ab = t18.abs();
            t = t.clamp(ab - b.f0c, -ab - b.f0c);
            s4 = (t + bf) * b.p4[2];
            sc = b.f0c;
            s8 = a.f10;
            s10 = -s8;
            t18 = a.u14;
            s0 = a.f18;
        }
        1 => {
            if a.f1c_byte != 0 {
                s4 = (b.f14 + b.f10) * b.p4[2];
            } else {
                s4 = a.f18;
            }
            sc = b.f0c;
            t18 = a.u14;
            s0 = a.u14;
            s8 = a.f10;
            s10 = a.f0c;
        }
        2 => {
            s4 = 0.0;
            sc = b.f10 + b.f14;
            let recip = 1.0 / b.f00;
            let p = b.p4[0];
            t18 = clamp01(a.u14 * p * p * recip);
            s0 = clamp01(p * a.f18 * recip);
            s8 = a.f10;
            s10 = a.f0c;
        }
        3 => {
            delegate(a, b, out);
            return;
        }
        _ => return,
    }
    out[1] = s4;
    out[0] = sc;
    out[2] = s8;
    out[3] = s10;
    out[4] = t18;
    out[5] = s0;
}

/// 三重対角の 1 行分（G350:180 / G350:302 共通）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Triple {
    /// 下成分。
    pub lower: f32,
    /// 対角成分。
    pub diag: f32,
    /// 上成分。
    pub upper: f32,
}

/// 三重対角分解（G350:302）。対角・非対角の取得はシーム。
pub fn factor_tridiagonal(
    num: i32,
    cfm: f32,
    diag_of: &dyn Fn(i32) -> f32,
    non_diag_of: &dyn Fn(i32) -> f32,
) -> Vec<Triple> {
    let mut prev_non_diag = 0.0f32;
    let mut prev_upper = 0.0f32;
    let mut out = Vec::new();
    for row in 0..num {
        let diag = diag_of(row) + cfm;
        let non_diag = if row < num - 1 { non_diag_of(row) } else { 0.0 };
        let mut triple = Triple {
            lower: prev_non_diag,
            diag: diag - prev_non_diag * prev_upper,
            upper: 0.0,
        };
        triple.diag = triple.diag.max(1.192_092_9e-7);
        triple.upper = non_diag / triple.diag;
        prev_non_diag = non_diag;
        prev_upper = triple.upper;
        out.push(triple);
    }
    out
}

/// スキーマの大きさの部品寸法。
#[derive(Clone, Copy, Debug, Default)]
pub struct SchemaSizes {
    /// ヤコビアン 1 個の大きさ。
    pub jacobian: usize,
    /// 三重 1 個の大きさ。
    pub triple: usize,
    /// 浮動小数 1 個の大きさ。
    pub float_size: usize,
    /// 累積オフセット 1 個の大きさ。
    pub accumulator_offset: usize,
    /// スキーマ自体の大きさ。
    pub schema: usize,
}

/// スキーマ初期化と分解の結果（G350:180、部分着地: tau/damping は名前つきシーム）。
#[derive(Clone, Debug, PartialEq)]
pub struct SchemaResult {
    /// 先頭値（初期値 + 1.1920928955078125e-07）。
    pub first: f32,
    /// tau(a)。
    pub tau: f32,
    /// damping(b)。
    pub damping: f32,
    /// スキーマ大きさ（16 境界へ切り上げ）。
    pub schema_size: usize,
    /// 種別（0x1A）。
    pub kind: u32,
    /// 制約数。
    pub num_constraints: u16,
    /// 写した累積オフセット群。
    pub accumulators: Vec<i32>,
    /// 分解結果。
    pub triples: Vec<Triple>,
    /// 前進量（スキーマ大きさ）。
    pub advance: usize,
}

/// スキーマを初期化し累積を写して分解する（G350:180）。
#[allow(clippy::too_many_arguments)]
pub fn build_schema(
    n: i32,
    a: f32,
    b: f32,
    c: f32,
    first0: f32,
    sizes: SchemaSizes,
    src_accumulators: &[i32],
    tau: impl FnOnce(f32) -> f32,
    damping: impl FnOnce(f32) -> f32,
    diag_of: &dyn Fn(i32) -> f32,
    non_diag_of: &dyn Fn(i32) -> f32,
) -> SchemaResult {
    let schema_size = (((n as u16 as usize)
        * (sizes.jacobian + sizes.triple + sizes.float_size + sizes.accumulator_offset))
        + sizes.schema
        + sizes.float_size
        + sizes.accumulator_offset
        + 15)
        & !15;
    let accumulators: Vec<i32> = src_accumulators.iter().take((n + 1) as usize).copied().collect();
    let triples = factor_tridiagonal(n, c, diag_of, non_diag_of);
    SchemaResult {
        first: first0 + 1.192_092_9e-7,
        tau: tau(a),
        damping: damping(b),
        schema_size,
        kind: 0x1a,
        num_constraints: n as u16,
        accumulators,
        triples,
        advance: schema_size,
    }
}

/// 4 成分ベクトル。
pub type V4 = [f32; 4];

fn add4(a: V4, b: V4) -> V4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn mul4(a: V4, b: V4) -> V4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn select4(mask: V4, value: V4, old: V4) -> V4 {
    let mut out = [0.0; 4];
    for i in 0..4 {
        out[i] = f32::from_bits((mask[i].to_bits() & value[i].to_bits()) | (!mask[i].to_bits() & old[i].to_bits()));
    }
    out
}

/// マスク付き混合（G350:303）: 3 行について value = B*D + A*E を作り、
/// 第 1 マスクで C へ、第 2 マスクで O へ選択的に混ぜ、O を返す。
#[allow(clippy::too_many_arguments)]
pub fn blend_rows(
    b_rows: &[V4; 3],
    a_rows: &[V4; 3],
    c_rows: &mut [V4; 3],
    o_rows: &mut [V4; 3],
    e: V4,
    d: V4,
    m1: V4,
    m2: V4,
) {
    for i in 0..3 {
        let value = add4(mul4(b_rows[i], d), mul4(a_rows[i], e));
        c_rows[i] = select4(m1, value, c_rows[i]);
        o_rows[i] = select4(m2, value, o_rows[i]);
    }
}

fn dot4(v: V4) -> f32 {
    v[0] + v[1] + v[2] + v[3]
}

/// 比較マスク（G350:304、部分着地: choose は名前つきシーム）。
/// self < other のマスクで av を切り、2 つの内積のスプラットを比較する。
pub fn compare_dot_mask(
    self_v: V4,
    other: V4,
    av: V4,
    k: V4,
    choose: &dyn Fn(V4, V4, V4) -> V4,
) -> i32 {
    let zero = [0.0; 4];
    let mut m = [0.0f32; 4];
    for i in 0..4 {
        m[i] = if self_v[i] < other[i] { f32::from_bits(0xffff_ffff) } else { 0.0 };
    }
    let mut t0 = [0.0f32; 4];
    for i in 0..4 {
        t0[i] = f32::from_bits(m[i].to_bits() & av[i].to_bits());
    }
    let s2 = dot4(mul4(choose(av, k, zero), k));
    let y3 = dot4(mul4(choose(t0, k, zero), k));
    let b = y3 + y3;
    let mut mask = 0i32;
    if s2 <= b {
        mask |= 1;
    }
    // movemask 相当: 全成分が同じスプラット値のため下位ビットは一様になる。
    if s2 <= b {
        mask = 0b1111;
    }
    mask
}

/// 形状を持つ対象（G350:322）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeHolder {
    /// フラグ。
    pub flag: u8,
    /// 形状の 3 引数（最後は固定で 2）。
    pub shape: (i32, i32, i32),
}

/// 形状付きで作る（G350:322）: フラグを置き、(a, b, 2) の形状を作る。
pub fn shape_holder(a: i32, b: i32, flag: u8) -> ShapeHolder {
    ShapeHolder {
        flag,
        shape: (a, b, 2),
    }
}
