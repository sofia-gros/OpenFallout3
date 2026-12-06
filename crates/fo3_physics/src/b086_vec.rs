//! 4成分ベクトル・行列コピー・変換まわりの純計算の下書き。
//!
//! 各関数は台帳トレースの代入順序と符号反転の位置をそのまま写す。

/// 4成分ベクトル。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec4 {
    /// 成分列。
    pub v: [f32; 4],
}
impl Vec4 {
    /// 成分から作る。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { v: [x, y, z, w] } }
    /// 成分ごとの差。
    pub fn sub(self, o: Self) -> Self { Self::new(self.v[0]-o.v[0], self.v[1]-o.v[1], self.v[2]-o.v[2], self.v[3]-o.v[3]) }
    /// xyz 内積。
    pub fn dot3(self, o: Self) -> f32 { self.v[0]*o.v[0] + self.v[1]*o.v[1] + self.v[2]*o.v[2] }
    /// xyz 外積（w は 0）。
    pub fn cross(self, o: Self) -> Self { Self::new(self.v[1]*o.v[2]-self.v[2]*o.v[1], self.v[2]*o.v[0]-self.v[0]*o.v[2], self.v[0]*o.v[1]-self.v[1]*o.v[0], 0.0) }
    /// xyz 符号反転。
    pub fn neg_xyz(self) -> Self { Self::new(-self.v[0], -self.v[1], -self.v[2], self.v[3]) }
    /// xyz 二乗長。
    pub fn len_sq3(self) -> f32 { self.dot3(self) }
}

/// 3x3 相当の 9 成分＋予備 3 成分を持つ行列レコード（コピー対象）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct MatRecord {
    /// 連続成分（オフセット順）。
    pub f: [f32; 9],
}

/// 行列レコードを成分順に全コピーし、自身を返す対象への代入を表す（G031:89）。
pub fn copy_mat_record(dst: &mut MatRecord, src: &MatRecord) {
    for i in 0..9 { dst.f[i] = src.f[i]; }
}

/// 変換情報レコード。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TransformInfo {
    /// 交換される第1値。
    pub a: f32,
    /// 交換される第2値。
    pub b: f32,
    /// そのまま写す値。
    pub c: f32,
    /// そのまま写す値（d より先に代入される）。
    pub e: f32,
    /// そのまま写す値。
    pub d: f32,
    /// 符号反転される位置成分。
    pub pos: Vec4,
    /// 変換シームへ渡された回数・内容の記録用。
    pub transform_applied: u32,
}

/// 変換情報の写し：a/b 交換、c/e/d コピー、位置 xyz 反転、w 据置（G031:90）。
/// 変換適用そのものは呼び出し側シームが担い、ここでは記録だけ行う。
pub fn copy_transform_info(input: &TransformInfo, out: &mut TransformInfo) {
    out.a = input.b;
    out.b = input.a;
    out.c = input.c;
    out.e = input.e;
    out.d = input.d;
    out.pos = Vec4::new(-input.pos.v[0], -input.pos.v[1], -input.pos.v[2], input.pos.v[3]);
    out.transform_applied += 1;
}

/// 変換入力。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TransformInput {
    /// 第1ベクトル。
    pub first: Vec4,
    /// 第2ベクトル。
    pub second: Vec4,
    /// 位置。
    pub position: Vec4,
    /// 回転（w がスケール）。
    pub rotation: Vec4,
}

/// オフセット付き変換の出力組み立て（G031:93 の中核計算）。
/// first/second を交換し、位置は offset*rotation.w + position、回転は xyz 反転。
pub fn build_transformed(offset: Vec4, input: &TransformInput) -> TransformInput {
    let scale = input.rotation.v[3];
    TransformInput {
        first: input.second,
        second: input.first,
        position: Vec4::new(
            offset.v[0]*scale + input.position.v[0],
            offset.v[1]*scale + input.position.v[1],
            offset.v[2]*scale + input.position.v[2],
            offset.v[3]*scale + input.position.v[3],
        ),
        rotation: Vec4::new(-input.rotation.v[0], -input.rotation.v[1], -input.rotation.v[2], input.rotation.v[3]),
    }
}

/// 13成分オブジェクトのコピー（G031:94）。
pub fn copy_object13(dst: &mut [f32; 13], src: &[f32; 13]) {
    dst.copy_from_slice(src);
}

/// 支持方向に対する新旧点差の符号付き二乗量（G031:98）。
/// diff = new-old、dot = diff・support（xyz）、戻り値は dot * |dot|。
pub fn support_signed_square(support: Vec4, new_point: Vec4, old_point: Vec4) -> f32 {
    let diff = new_point.sub(old_point);
    let dot = diff.dot3(support);
    dot * dot.abs()
}

/// 差分を作り、src を dst へ全コピーし、コピー先 xyz と差分 xyz の内積を返す（G031:101）。
pub fn copy_and_dot(a: Vec4, b: Vec4, dst: &mut Vec4, src: Vec4) -> f32 {
    let d = a.sub(b);
    *dst = src;
    dst.dot3(d)
}

/// 辺どうしの支持ベクトル計算の結果。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct EdgeSupportOut {
    /// 支持ベクトル（w に距離を入れる）。
    pub support: Vec4,
    /// A 側最近点。
    pub point_a: Vec4,
}

/// 2直線の最近点シーム。
pub trait LineLineClosest {
    /// 直線 A（点＋辺）と直線 B（点＋辺）の最近点を返す。
    fn closest(&mut self, a0: Vec4, ea: Vec4, b0: Vec4, eb: Vec4) -> (Vec4, Vec4);
}

/// 辺×辺の支持ベクトル（G031:105 の中核）。
/// 支持長二乗が小さすぎる場合は主法線へフォールバックする。
pub fn edge_edge_support<S: LineLineClosest>(seam: &mut S, va: &[Vec4; 2], vb: &[Vec4; 2], master_normal: Vec4) -> EdgeSupportOut {
    let edge_a = va[1].sub(va[0]);
    let edge_b = vb[1].sub(vb[0]);
    let (pa, _pb) = seam.closest(va[0], edge_a, vb[0], edge_b);
    let mut support = edge_a.cross(edge_b);
    let sum_len_sq = {
        let a2 = Vec4::new(edge_a.v[0]*edge_a.v[0], edge_a.v[1]*edge_a.v[1], edge_a.v[2]*edge_a.v[2], edge_a.v[3]*edge_a.v[3]);
        let b2 = Vec4::new(edge_b.v[0]*edge_b.v[0], edge_b.v[1]*edge_b.v[1], edge_b.v[2]*edge_b.v[2], edge_b.v[3]*edge_b.v[3]);
        a2.v[0]+a2.v[1]+a2.v[2] + b2.v[0]+b2.v[1]+b2.v[2]
    };
    let support_len_sq = support.len_sq3();
    if support_len_sq * 0.001 > sum_len_sq * sum_len_sq {
        if support.dot3(master_normal) < 0.0 { support = support.neg_xyz(); support.v[3] = master_normal.v[3]; }
        let len = support.len_sq3().sqrt();
        if len != 0.0 { support = Vec4::new(support.v[0]/len, support.v[1]/len, support.v[2]/len, support.v[3]); }
    } else {
        support = master_normal;
    }
    let diff = va[0].sub(vb[0]);
    let dist = diff.dot3(support);
    support.v[3] = dist;
    EdgeSupportOut { support, point_a: pa }
}

/// 点‐辺の支持分岐モード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportMode { /// A 形式。
    A, /// B 形式。
    B }

/// 辺に対する点の支持計算（G031:107）。dim_b は分岐により減ることがある。
pub fn point_edge_support(va: &mut [Vec4; 6], vb: &mut [Vec4; 6], dim_b: &mut i32, support: &mut Vec4, mode: SupportMode) {
    let edge = vb[1].sub(vb[0]);
    let a = vb[1].sub(va[0]);
    let b = vb[0].sub(va[0]);
    let adot = a.dot3(edge);
    let bdot = b.dot3(edge);
    let aneg = adot < 0.0;
    let bneg = bdot < 0.0;
    if aneg != bneg {
        let len = edge.len_sq3().sqrt();
        let e = if len != 0.0 { Vec4::new(edge.v[0]/len, edge.v[1]/len, edge.v[2]/len, edge.v[3]) } else { edge };
        let c = a.cross(b);
        *support = if mode == SupportMode::A { e.cross(c) } else { c.cross(e) };
    } else {
        if aneg { vb[0] = vb[1]; vb[4] = vb[5]; }
        *dim_b -= 1;
        *support = if mode == SupportMode::A { va[0].sub(vb[0]) } else { vb[0].sub(va[0]) };
    }
}

/// 4頂点の辺交差判定（G031:119）。戻り値 0=交差あり、1=なし。
pub fn segment_segment_test(a: Vec4, b: Vec4, c: Vec4, d: Vec4, out_point_a: &mut Vec4, out_normal: &mut Vec4) -> i32 {
    let e0 = b.sub(a);
    let e1 = d.sub(c);
    let e2 = a.sub(c);
    let e3 = b.sub(d);
    let n = e0.cross(e1);
    let m1 = e0.cross(n);
    let m0 = e1.cross(n);
    let dots = [m0.dot3(e2), m1.dot3(e2), m0.dot3(e3), m1.dot3(e3)];
    let mask = (if dots[0] < 0.0 {8} else {0}) | (if dots[1] < 0.0 {4} else {0}) | (if dots[2] < 0.0 {2} else {0}) | (if dots[3] < 0.0 {1} else {0});
    if mask != 12 && mask != 3 { return 1; }
    let t0 = dots[0] / (dots[0] - dots[2]);
    *out_point_a = Vec4::new(a.v[0]+(b.v[0]-a.v[0])*t0, a.v[1]+(b.v[1]-a.v[1])*t0, a.v[2]+(b.v[2]-a.v[2])*t0, a.v[3]+(b.v[3]-a.v[3])*t0);
    let t1 = dots[1] / (dots[1] - dots[3]);
    let p = Vec4::new(c.v[0]+(d.v[0]-c.v[0])*t1, c.v[1]+(d.v[1]-c.v[1])*t1, c.v[2]+(d.v[2]-c.v[2])*t1, c.v[3]+(d.v[3]-c.v[3])*t1);
    *out_normal = out_point_a.sub(p);
    0
}

/// 辺の長さ上限チェック（G031:120）。上限超過なら 1、収まれば結果を埋めて 0。
pub fn edge_length_check(first: Vec4, second: Vec4, limit: f32, normal: Vec4, out: &mut (Vec4, Vec4, Vec4)) -> i32 {
    let delta = first.sub(second);
    if delta.len_sq3() > limit { return 1; }
    *out = (delta, normal, first);
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_square() {
        // support=(1,0,0), new-old=(2,0,0) -> dot=2 -> 2*|2|=4
        assert_eq!(support_signed_square(Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(3.0,0.0,0.0,0.0), Vec4::new(1.0,0.0,0.0,0.0)), 4.0);
        // dot=-3 -> -3*3=-9
        assert_eq!(support_signed_square(Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,0.0,0.0,0.0), Vec4::new(3.0,0.0,0.0,0.0)), -9.0);
    }
    #[test]
    fn copy_and_dot_case() {
        let mut dst = Vec4::default();
        // d=(1,2,3), dst=src=(1,1,1,9) -> dot=1+2+3=6
        let r = copy_and_dot(Vec4::new(2.0,3.0,4.0,0.0), Vec4::new(1.0,1.0,1.0,0.0), &mut dst, Vec4::new(1.0,1.0,1.0,9.0));
        assert_eq!(r, 6.0);
        assert_eq!(dst.v[3], 9.0);
    }
    #[test]
    fn transform_info_swap() {
        let input = TransformInfo { a: 1.0, b: 2.0, c: 3.0, e: 5.0, d: 4.0, pos: Vec4::new(1.0,-2.0,3.0,7.0), transform_applied: 0 };
        let mut out = TransformInfo::default();
        copy_transform_info(&input, &mut out);
        assert_eq!((out.a, out.b, out.c, out.e, out.d), (2.0, 1.0, 3.0, 5.0, 4.0));
        assert_eq!(out.pos, Vec4::new(-1.0, 2.0, -3.0, 7.0));
    }
    #[test]
    fn transformed_build() {
        let input = TransformInput { first: Vec4::new(1.0,0.0,0.0,0.0), second: Vec4::new(2.0,0.0,0.0,0.0), position: Vec4::new(10.0,20.0,30.0,40.0), rotation: Vec4::new(1.0,2.0,3.0,2.0) };
        let o = build_transformed(Vec4::new(1.0,1.0,1.0,1.0), &input);
        assert_eq!(o.first, input.second);
        assert_eq!(o.position, Vec4::new(12.0,22.0,32.0,42.0));
        assert_eq!(o.rotation, Vec4::new(-1.0,-2.0,-3.0,2.0));
    }
    #[test]
    fn segment_parallel_no_cross() {
        let mut pa = Vec4::default(); let mut n = Vec4::default();
        // parallel offset segments: e0=(1,0,0), e1=(1,0,0) -> n=0 -> dots 0 -> mask 0 -> 1
        assert_eq!(segment_segment_test(Vec4::new(0.0,0.0,0.0,0.0), Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,1.0,0.0,0.0), Vec4::new(1.0,1.0,0.0,0.0), &mut pa, &mut n), 1);
    }
    #[test]
    fn edge_limit() {
        let mut out = (Vec4::default(), Vec4::default(), Vec4::default());
        assert_eq!(edge_length_check(Vec4::new(3.0,0.0,0.0,0.0), Vec4::new(0.0,0.0,0.0,0.0), 4.0, Vec4::new(0.0,1.0,0.0,0.0), &mut out), 1);
        assert_eq!(edge_length_check(Vec4::new(1.0,0.0,0.0,0.0), Vec4::new(0.0,0.0,0.0,0.0), 4.0, Vec4::new(0.0,1.0,0.0,0.0), &mut out), 0);
    }
}
