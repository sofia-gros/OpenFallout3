//! 三角形分割と辺リンクの張り替え。
//!
//! 既存三角形の中に新しい頂点を作り、三角形を 3 つに割り直す処理。
//! 頂点の割り当て順序と辺リンクの結合順序は原典の手順に合わせる。

use crate::b053_geometry::{add4, sub4, Vec4f};

/// 衝突頂点。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitVertex {
    /// ヒット法線。
    pub hit_normal: Vec4f,
    /// 接触位置。
    pub contact_position: Vec4f,
}

/// 三角形。頂点番号と辺リンク（相手三角形番号×4＋辺番号、無しは None）を保持する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitTriangle {
    /// 3 頂点の番号。
    pub vertices: [usize; 3],
    /// 3 辺のリンク先。
    pub links: [Option<u32>; 3],
}

/// 辺リンクの識別子を作る。三角形番号を 4 倍し辺番号を加える。
pub fn edge_uid(triangle: usize, edge: usize) -> u32 {
    (triangle as u32) * 4 + edge as u32
}

/// 識別子から三角形番号と辺番号を取り出す。
pub fn edge_parts(uid: u32) -> (usize, usize) {
    ((uid >> 2) as usize, (uid & 3) as usize)
}

/// 頂点と三角形の arena。
#[derive(Clone, Debug, Default)]
pub struct SplitMesh {
    /// 頂点一覧。
    pub vertices: Vec<SplitVertex>,
    /// 三角形一覧。
    pub triangles: Vec<SplitTriangle>,
}

impl SplitMesh {
    fn bind(&mut self, a: (usize, usize), b: (usize, usize)) {
        self.triangles[a.0].links[a.1] = Some(edge_uid(b.0, b.1));
        self.triangles[b.0].links[b.1] = Some(edge_uid(a.0, a.1));
    }
    fn bind_safe(&mut self, a: (usize, usize), other: Option<u32>) {
        self.triangles[a.0].links[a.1] = other;
        if let Some(uid) = other {
            let (t, e) = edge_parts(uid);
            if t < self.triangles.len() {
                self.triangles[t].links[e] = Some(edge_uid(a.0, a.1));
            }
        }
    }
    /// 三角形 ap_triangle を、新しい頂点 contact_position で 3 分割する。
    /// initial_hit_normal は新しい頂点の初期法線（名前付きシームとして渡す）。
    /// 未使用引数 unused は原典のシグネチャ互換のために受ける。
    pub fn split_triangle(
        &mut self,
        ap_triangle: usize,
        contact_position: Vec4f,
        initial_hit_normal: Vec4f,
        _unused: i32,
    ) -> usize {
        // 新頂点を作る（保留ブロックの -1, -1 初期化は頂点生成シーム内部の話）。
        let v = self.vertices.len();
        self.vertices.push(SplitVertex {
            hit_normal: initial_hit_normal,
            contact_position,
        });
        // 元三角形を 2 回複製して新しい三角形を 2 つ得る。
        let original = self.triangles[ap_triangle];
        let t1 = self.triangles.len();
        self.triangles.push(original);
        let t2 = self.triangles.len();
        self.triangles.push(original);
        // 頂点割り当て: 元は頂点0、複製1は頂点1、複製2は頂点2 を新頂点にする。
        self.triangles[ap_triangle].vertices[0] = v;
        self.triangles[t1].vertices[1] = v;
        self.triangles[t2].vertices[2] = v;
        // 辺リンクの張り替え。順序は原典通り。
        let link_a2 = self.triangles[ap_triangle].links[2];
        self.bind_safe((t1, 2), link_a2);
        let link_a0 = self.triangles[ap_triangle].links[0];
        self.bind_safe((t2, 0), link_a0);
        self.bind((ap_triangle, 0), (t2, 1));
        self.bind((t1, 0), (t2, 2));
        self.bind((t1, 1), (ap_triangle, 2));
        v
    }
}

/// 軸平行ボックス。lower と upper で表す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubeBox {
    /// 最小コーナー。
    pub lower: Vec4f,
    /// 最大コーナー。
    pub upper: Vec4f,
}

fn longest_axis(v: Vec4f) -> usize {
    let x = v[0].abs();
    let y = v[1].abs();
    let z = v[2].abs();
    if x < y {
        if y < z { 2 } else { 1 }
    } else if x < z {
        2
    } else {
        0
    }
}

/// ボックスを、最も長い辺に合わせた立方体へ作り替える。
/// 中心は保ち、全辺を最長辺の半分の半径で張り直す。
pub fn cube_from_box(b: &mut CubeBox) {
    let extent = [
        (b.upper[0] - b.lower[0]) * 0.5,
        (b.upper[1] - b.lower[1]) * 0.5,
        (b.upper[2] - b.lower[2]) * 0.5,
        (b.upper[3] - b.lower[3]) * 0.5,
    ];
    let center = [
        (b.lower[0] + b.upper[0]) * 0.5,
        (b.lower[1] + b.upper[1]) * 0.5,
        (b.lower[2] + b.upper[2]) * 0.5,
        (b.lower[3] + b.upper[3]) * 0.5,
    ];
    let size = extent[longest_axis(extent)];
    let radius = [size, size, size, 0.0];
    b.lower = sub4(center, radius);
    b.upper = add4(center, radius);
}

/// 転置済み 4 点グループ。各成分ごとに 4 点分をまとめて保持する。
pub type TransposedPoints = [Vec4f; 3];

/// 方向との内積が最大の頂点を探し、支持頂点と頂点番号を返す。
/// 戻り値の第 4 成分には頂点番号をビットパターンとして埋め込む。
pub fn supporting_vertex(groups: &[TransposedPoints], direction: Vec4f) -> Vec4f {
    let mut best_dot = [f32::MIN; 4];
    let mut cur_indices = [0.0f32, 1.0, 2.0, 3.0];
    let mut best_indices = [0.0f32; 4];
    let dir_x = [direction[0]; 4];
    let dir_y = [direction[1]; 4];
    let dir_z = [direction[2]; 4];
    for group in groups {
        let mut dot = [0.0f32; 4];
        for i in 0..4 {
            dot[i] = dir_x[i] * group[0][i] + dir_y[i] * group[1][i];
            dot[i] += dir_z[i] * group[2][i];
        }
        for i in 0..4 {
            if best_dot[i] < dot[i] {
                best_dot[i] = dot[i];
                best_indices[i] = cur_indices[i];
            }
        }
        cur_indices = [
            cur_indices[0] + 4.0,
            cur_indices[1] + 4.0,
            cur_indices[2] + 4.0,
            cur_indices[3] + 4.0,
        ];
    }
    let a = if best_dot[0] > best_dot[1] { 0 } else { 1 };
    let b = if best_dot[2] > best_dot[3] { 2 } else { 3 };
    let best = if best_dot[a] > best_dot[b] { a } else { b };
    let vertex_id = best_indices[best] as i32;
    let f = &groups[(vertex_id as u32 >> 2) as usize];
    let c = (vertex_id & 3) as usize;
    let mut out = [f[0][c], f[1][c], f[2][c], 0.0];
    out[3] = f32::from_bits((vertex_id as u32) | 0x3f00_0000);
    out
}

/// 最も近いペアを追跡する状態。
#[derive(Clone, Debug)]
pub struct NearestPairTracker {
    /// 基準点。
    pub reference: Vec4f,
    /// 現在の最小二乗距離。
    pub best_distance_squared: f32,
    /// 最も近いペアの識別子。
    pub best_pair: Option<usize>,
}

impl NearestPairTracker {
    /// ペアの中点までの二乗距離を求め、小さければ記録を更新する。
    /// 常に 1.0 を返す。
    pub fn update_nearest_distance(&mut self, pair: (Vec4f, Vec4f), pair_id: usize) -> f32 {
        let midpoint = [
            (pair.0[0] + pair.1[0]) * 0.5,
            (pair.0[1] + pair.1[1]) * 0.5,
            (pair.0[2] + pair.1[2]) * 0.5,
            (pair.0[3] + pair.1[3]) * 0.5,
        ];
        let d = sub4(self.reference, midpoint);
        let squared = [d[0] * d[0], d[1] * d[1], d[2] * d[2], d[3] * d[3]];
        let dist_sq = (squared[1] + squared[0]) + squared[2];
        if dist_sq < self.best_distance_squared {
            self.best_distance_squared = dist_sq;
            self.best_pair = Some(pair_id);
        }
        1.0
    }
}

/// 4 引数をそのまま渡し、末尾に 0, 0 を付けて幾何処理の実体を呼ぶ転送。
/// 実体は名前付きシームとして呼び出し側が渡す。
pub fn forward_geometry_request(
    seam: &mut dyn FnMut(usize, usize, usize, usize, i32, i32),
    first: usize,
    second: usize,
    third: usize,
    fourth: usize,
) {
    seam(first, second, third, fourth, 0, 0);
}

/// オフセット 4 に置かれた浮動小数点フィールドを持つオブジェクト。
#[derive(Clone, Copy, Debug, Default)]
pub struct FloatFieldObject {
    /// 先頭フィールド（未使用）。
    pub head: i32,
    /// 取得対象の浮動小数点フィールド。
    pub value: f32,
}

impl FloatFieldObject {
    /// フラグ引数に依らず、保持している浮動小数点フィールドを返す。
    pub fn stored_value(&self, _test_flag: i32) -> f32 {
        self.value
    }
}

/// 破棄可能なオブジェクト。破棄時に仮想テーブル設定済み印を立て、
/// フラグの bit0 があればアロケータシーム経由で 0x40 バイトを解放する。
#[derive(Clone, Debug, Default)]
pub struct DestructibleObject {
    /// 仮想テーブルが設定済みかどうか。
    pub vtable_set: bool,
    /// 解放済みかどうか。
    pub freed: bool,
}

impl DestructibleObject {
    /// 破棄処理。解放は名前付きシーム経由で行う。
    pub fn destroy(&mut self, flags: u8, free_seam: &mut dyn FnMut(usize)) {
        self.vtable_set = true;
        if flags & 1 != 0 {
            free_seam(0x40);
            self.freed = true;
        }
    }
}
