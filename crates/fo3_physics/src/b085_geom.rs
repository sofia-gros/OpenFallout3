//! 形状の表示ジオメトリ生成（箱の辺線・頂点・三角形）と基本コピー群。

use crate::{Vec4, ZERO4};

/// 点を設定する小さな型（x,y,z）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}
impl Point3 {
    /// 3成分を設定する。
    pub fn set(&mut self, x: f32, y: f32, z: f32) {
        self.x = x;
        self.y = y;
        self.z = z;
    }
}

/// 三角形の頂点添字。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tri {
    /// 第1頂点。
    pub a: u32,
    /// 第2頂点。
    pub b: u32,
    /// 第3頂点。
    pub c: u32,
}
impl Tri {
    /// 添字を設定する。
    pub fn set(&mut self, a: u32, b: u32, c: u32) {
        self.a = a;
        self.b = b;
        self.c = c;
    }
}

/// 2つの4成分ベクトルを保持フィールドへコピーする。
#[derive(Clone, Copy, Debug, Default)]
pub struct TwoVectors {
    /// 第1ベクトル。
    pub first: Vec4,
    /// 第2ベクトル。
    pub second: Vec4,
}
impl TwoVectors {
    /// 2ベクトルをコピーする。
    pub fn copy_from(&mut self, first: &Vec4, second: &Vec4) {
        self.first = *first;
        self.second = *second;
    }
}

/// 基底初期化シーム（種別番号を記録）。
pub fn base_init(kind: u32) -> u32 {
    kind
}

/// 種別3の基底で初期化し、2ベクトルをコピーする生成。
pub fn make_two_vectors(a: &Vec4, b: &Vec4) -> (u32, TwoVectors) {
    let kind = base_init(3);
    (kind, TwoVectors { first: *a, second: *b })
}

/// 8浮動小数フィールドをゼロ初期化する表示オブジェクト（種別3基底）。
#[derive(Clone, Copy, Debug)]
pub struct ZeroDisplay {
    /// 基底種別。
    pub base_kind: u32,
    /// フィールド群（f60..f7c 相当を順に格納）。
    pub fields: [f32; 8],
}
/// ゼロ表示オブジェクトを生成する。
pub fn make_zero_display() -> ZeroDisplay {
    ZeroDisplay { base_kind: base_init(3), fields: [0.0; 8] }
}

/// 箱の辺線24点を生成する。容量不足時は必要容量24まで拡張する
/// （拡張実体は Vec が担い、トレースの「倍化して24以上」規則で予約する）。
pub fn box_edge_lines(minimum: &Point3, maximum: &Point3, out: &mut Vec<Point3>) {
    let capacity = out.capacity();
    if capacity < 24 {
        let doubled = capacity + capacity;
        let target = if doubled > 24 { doubled } else { 24 };
        out.reserve(target - capacity);
    }
    out.clear();
    let (mn, mx) = (minimum, maximum);
    let pts: [(f32, f32, f32); 24] = [
        (mn.x, mn.y, mn.z), (mn.x, mx.y, mn.z), (mn.x, mn.y, mn.z), (mn.x, mn.y, mx.z),
        (mn.x, mn.y, mn.z), (mx.x, mn.y, mn.z), (mx.x, mx.y, mx.z), (mx.x, mx.y, mn.z),
        (mx.x, mx.y, mx.z), (mn.x, mx.y, mx.z), (mx.x, mx.y, mx.z), (mx.x, mn.y, mx.z),
        (mn.x, mx.y, mn.z), (mx.x, mx.y, mn.z), (mn.x, mx.y, mn.z), (mn.x, mx.y, mx.z),
        (mx.x, mx.y, mn.z), (mx.x, mn.y, mn.z), (mn.x, mx.y, mx.z), (mn.x, mn.y, mx.z),
        (mn.x, mn.y, mx.z), (mx.x, mn.y, mx.z), (mx.x, mn.y, mx.z), (mx.x, mn.y, mn.z),
    ];
    for (x, y, z) in pts {
        let mut p = Point3::default();
        p.set(x, y, z);
        out.push(p);
    }
}

/// 箱の表示ジオメトリ（8頂点・12三角形）を最小／最大点から生成する。
pub fn box_geometry(minimum: &Point3, maximum: &Point3) -> (Vec<Point3>, Vec<Tri>) {
    let (mn, mx) = (minimum, maximum);
    let mut verts = Vec::new();
    for (x, y, z) in [
        (mn.x, mn.y, mn.z), (mn.x, mn.y, mx.z), (mx.x, mn.y, mx.z), (mx.x, mn.y, mn.z),
        (mn.x, mx.y, mn.z), (mn.x, mx.y, mx.z), (mx.x, mx.y, mx.z), (mx.x, mx.y, mn.z),
    ] {
        let mut p = Point3::default();
        p.set(x, y, z);
        verts.push(p);
    }
    let mut tris = Vec::new();
    for (a, b, c) in [
        (0, 3, 1), (1, 3, 2), (2, 6, 5), (5, 1, 2), (5, 6, 4), (4, 6, 7),
        (7, 3, 0), (0, 4, 7), (0, 1, 4), (4, 1, 5), (2, 3, 6), (6, 3, 7),
    ] {
        let mut t = Tri::default();
        t.set(a, b, c);
        tris.push(t);
    }
    (verts, tris)
}

/// 半径（半分サイズ）と変換で箱ジオメトリを生成する版。
/// 変換は点適用シーム `transform` で与える（トレースの頂点変換呼び出し）。
pub fn box_geometry_transformed(
    half: &Point3,
    transform: &dyn Fn(&Point3) -> Point3,
) -> (Vec<Point3>, Vec<Tri>) {
    let h = half;
    let mut verts = Vec::new();
    for (x, y, z) in [
        (-h.x, h.y, h.z), (h.x, h.y, h.z), (h.x, -h.y, h.z), (-h.x, -h.y, h.z),
        (-h.x, h.y, -h.z), (h.x, h.y, -h.z), (h.x, -h.y, -h.z), (-h.x, -h.y, -h.z),
    ] {
        let mut p = Point3::default();
        p.set(x, y, z);
        verts.push(p);
    }
    for v in verts.iter_mut() {
        *v = transform(v);
    }
    let mut tris = Vec::new();
    for (a, b, c) in [
        (3, 2, 1), (3, 1, 0), (6, 7, 4), (6, 4, 5), (4, 7, 3), (4, 3, 0),
        (2, 6, 5), (2, 5, 1), (7, 6, 2), (7, 2, 3), (1, 5, 4), (1, 4, 0),
    ] {
        let mut t = Tri::default();
        t.set(a, b, c);
        tris.push(t);
    }
    (verts, tris)
}

/// 三角形群から辺線（各三角形 a-b, a-c, b-c）を逆順に積む。
pub fn triangle_edge_lines(vertices: &[Vec4], triangles: &[Tri], out: &mut Vec<Vec4>) {
    for i in (0..triangles.len() as i32).rev() {
        let tri = triangles[i as usize];
        out.push(vertices[tri.a as usize]);
        out.push(vertices[tri.b as usize]);
        out.push(vertices[tri.a as usize]);
        out.push(vertices[tri.c as usize]);
        out.push(vertices[tri.b as usize]);
        out.push(vertices[tri.c as usize]);
    }
}

/// 値つき生成（種別6基底）: 値を保持し、識別タグを返す。
pub fn make_value_object(value: i32) -> (u32, i32) {
    let _kind = base_init(6);
    (0x00e8_6f44, value)
}

/// 境界コピー: 4浮動小数を境界の最小側へコピーし、識別子で更新シームを呼ぶ。
pub struct Bounds {
    /// 最小側4成分。
    pub min4: Vec4,
}
/// 境界更新シームの記録。
pub fn bounds_set(bounds: &mut Bounds, values: &[f32], id: i32, seam_log: &mut Vec<i32>) {
    bounds.min4 = [values[0], values[1], values[2], values[3]];
    seam_log.push(id);
}

/// サポート余裕: 平面群と点群の最大符号付き距離。
/// 初期値 `initial_best` は外部定数シーム（原典の初期定数）。
pub fn support_margin(planes: &[Vec4], points: &[Vec4], initial_best: f32) -> f32 {
    let mut best = initial_best;
    for p in points {
        for pl in planes {
            let mut distance = pl[0] * p[0] + pl[1] * p[1] + pl[2] * p[2];
            distance += pl[3];
            if distance > best {
                best = distance;
            }
        }
    }
    best
}

/// ゼロ初期化される4浮動小数オブジェクト（種別2基底）。
pub fn make_zero4() -> (u32, [f32; 4]) {
    (base_init(2), [0.0; 4])
}

/// ソースベクトルのビットパターンと値の両ビューをコピーする。
pub fn copy_vec4_views(src: &Vec4) -> Vec4 {
    *src
}

/// 既定値オブジェクト: c=0.5, count=0x18, b=3, a=5, d=1.5, e=f=2。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefaultParams {
    /// 係数 a。
    pub a: f32,
    /// 係数 b。
    pub b: f32,
    /// 係数 c。
    pub c: f32,
    /// 係数 d。
    pub d: f32,
    /// 係数 e。
    pub e: f32,
    /// 係数 f。
    pub f: f32,
    /// 個数。
    pub count: u32,
}
/// 既定値で生成する。
pub fn default_params() -> DefaultParams {
    DefaultParams { a: 5.0, b: 3.0, c: 0.5, d: 1.5, e: 2.0, f: 2.0, count: 0x18 }
}

/// ゼロベクトル定数への参照（未使用警告回避用ではなく形の保持）。
pub const ZERO_REF: Vec4 = ZERO4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_edges_24_points() {
        let mn = Point3 { x: 0.0, y: 0.0, z: 0.0 };
        let mx = Point3 { x: 1.0, y: 2.0, z: 3.0 };
        let mut out = Vec::new();
        box_edge_lines(&mn, &mx, &mut out);
        assert_eq!(out.len(), 24);
        assert_eq!(out[5], Point3 { x: 1.0, y: 0.0, z: 0.0 });
        assert_eq!(out[23], Point3 { x: 1.0, y: 0.0, z: 0.0 });
    }

    #[test]
    fn box_geometry_counts() {
        let mn = Point3::default();
        let mx = Point3 { x: 1.0, y: 1.0, z: 1.0 };
        let (v, t) = box_geometry(&mn, &mx);
        assert_eq!(v.len(), 8);
        assert_eq!(t.len(), 12);
        assert_eq!(t[0], Tri { a: 0, b: 3, c: 1 });
        assert_eq!(t[11], Tri { a: 6, b: 3, c: 7 });
    }

    #[test]
    fn support_margin_picks_max() {
        let planes = vec![[1.0, 0.0, 0.0, 0.5]];
        let points = vec![[2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]];
        assert_eq!(support_margin(&planes, &points, -1.0e30), 2.5);
    }

    #[test]
    fn defaults_match() {
        let d = default_params();
        assert_eq!((d.a, d.b, d.c, d.d, d.count), (5.0, 3.0, 0.5, 1.5, 0x18));
    }
}
