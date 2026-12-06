//! 三角形の共有頂点判定、平面集合に対する点の内側判定、球面細分化、
//! プロファイル木のブレンド合成、描画レイアウトの座標計算の下書き。

/// 3 次元点。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Point3 {
    /// x 成分。
    pub x: f32, /// y 成分。
    pub y: f32, /// z 成分。
    pub z: f32,
}
impl Point3 {
    /// 成分から作る。
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    /// 和。
    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    /// 差。
    pub fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    /// 内積。
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    /// 長さが radius になるよう正規化する（和を作ってから呼ぶ前提の補助）。
    pub fn normalized_to(self, radius: f32) -> Self {
        let len = self.dot(self).sqrt();
        if len == 0.0 { return self; }
        let s = radius / len;
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}

/// 平面（法線と原点からの距離式は呼び出し側の距離関数で表す）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Plane {
    /// 法線。
    pub normal: Point3,
    /// 定数項。距離 = normal・p + constant。
    pub constant: f32,
}
impl Plane {
    /// 点までの符号付き距離。
    pub fn distance(&self, p: Point3) -> f32 { self.normal.dot(p) + self.constant }
}

/// 頂点参照の三角形（頂点そのものへのポインタを添字で表す）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VertexTri {
    /// 頂点 0 の識別値。
    pub v0: i32, /// 頂点 1 の識別値。
    pub v1: i32, /// 頂点 2 の識別値。
    pub v2: i32,
}

fn mark(unique: &mut bool, edge: &mut bool) { *unique = false; *edge = true; }

/// 二つの三角形の共有状況を調べる（G032:314）。
/// unique は最初に true へ戻され、共有辺が見つかるごとに false になり対応する辺フラグが立つ。
pub fn compare_triangles(a: &VertexTri, b: &VertexTri, unique: &mut bool, e0: &mut bool, e1: &mut bool, e2: &mut bool) {
    *unique = true;
    let (a0, a1, a2) = (a.v0, a.v1, a.v2);
    let (b0, b1, b2) = (b.v0, b.v1, b.v2);
    if a0 == b0 {
        if a1 == b1 || a1 == b2 { mark(unique, e0); }
        if a2 == b1 || a2 == b2 { mark(unique, e1); }
    }
    if a0 == b1 {
        if a1 == b2 { mark(unique, e0); }
        if a2 == b2 { mark(unique, e1); }
    }
    if (a1 == b0 && (a2 == b1 || a2 == b2)) || (a1 == b1 && a2 == b2) { mark(unique, e2); }
}

/// 全点が全平面の内側（距離 < epsilon）にあるか（G032:315）。
/// 一つでも外側があれば即座に false で止まる。
pub fn all_points_below_planes(first: &[Point3], second: &[Point3], planes: &[Plane], epsilon: f32) -> bool {
    let mut result = true;
    for plane in planes {
        if !result { break; }
        for point in first {
            if !result { break; }
            result = plane.distance(*point) < epsilon;
        }
        for point in second {
            if !result { break; }
            result = plane.distance(*point) < epsilon;
        }
    }
    result
}

/// 記録アイテム: 三角形の組。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TriRecord {
    /// 第一三角形。
    pub first: VertexTri,
    /// 第二三角形（比較相手として使われる側は走査側で決まる）。
    pub second: VertexTri,
}

/// 全アイテム同士の固有性チェック（G032:316）。
/// まず第一・第二点列が平面集合の内側にあるかを見て、次に各アイテムについて
/// 他の全アイテムとの共有辺が三辺とも無いことを確かめる。
pub fn all_triangles_unique(
    first_points: &[Point3],
    second_points: &[Point3],
    planes: &[Plane],
    items: &[VertexTri],
    epsilon: f32,
) -> bool {
    let mut result = all_points_below_planes(first_points, second_points, planes, epsilon);
    let count = items.len();
    for i in 0..count {
        let (mut f, mut s, mut t) = (false, false, false);
        for j in 0..count {
            if j != i {
                let mut unique = false;
                compare_triangles(&items[i], &items[j], &mut unique, &mut f, &mut s, &mut t);
            }
        }
        result = result && f && s && t;
    }
    result
}

/// 四元数を持つレコード（G032:319）。基底値 1 と四元数、2 つの符号なし値を保持する。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct QuaternionRecord {
    /// 基底初期化値。
    pub base: i32,
    /// 四元数 (x, y, z, w)。
    pub quaternion: [f32; 4],
    /// 第一の値。
    pub first: u32,
    /// 第二の値。
    pub second: u32,
}

/// 四元数レコードを作る（G032:319）。
pub fn new_quaternion_record(quaternion: [f32; 4], first: u32, second: u32) -> QuaternionRecord {
    QuaternionRecord { base: 1, quaternion, first, second }
}

/// 描画ジオメトリ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayGeometry {
    /// 頂点列。
    pub vertices: Vec<Point3>,
    /// 三角形列 (a, b, c)。
    pub triangles: Vec<[i32; 3]>,
}

/// 三角形を 4 分割する再帰（G032:320）。detail が 0 なら何もしない。
/// 中点は辺の和を radius へ正規化したもの。分割後に 4 つの子へ detail-1 で再帰する。
pub fn subdivide_triangle(geometry: &mut DisplayGeometry, triangle: usize, radius: f32, detail: f32) {
    if detail == 0.0 { return; }
    let first_triangle = geometry.triangles.len();
    let first_vertex = geometry.vertices.len();
    geometry.vertices.resize(first_vertex + 3, Point3::default());
    geometry.triangles.resize(first_triangle + 3, [0; 3]);
    let tri = geometry.triangles[triangle];
    let (a, b, c) = (
        geometry.vertices[tri[0] as usize],
        geometry.vertices[tri[1] as usize],
        geometry.vertices[tri[2] as usize],
    );
    geometry.vertices[first_vertex] = b.add(a).normalized_to(radius);
    geometry.vertices[first_vertex + 1] = c.add(b).normalized_to(radius);
    geometry.vertices[first_vertex + 2] = c.add(a).normalized_to(radius);
    geometry.triangles[first_triangle] = [tri[0], first_vertex as i32, first_vertex as i32 + 2];
    geometry.triangles[first_triangle + 1] = [first_vertex as i32, tri[1], first_vertex as i32 + 1];
    geometry.triangles[first_triangle + 2] = [first_vertex as i32 + 2, first_vertex as i32 + 1, tri[2]];
    geometry.triangles[triangle] = [first_vertex as i32, first_vertex as i32 + 1, first_vertex as i32 + 2];
    subdivide_triangle(geometry, first_triangle, radius, detail - 1.0);
    subdivide_triangle(geometry, first_triangle + 1, radius, detail - 1.0);
    subdivide_triangle(geometry, first_triangle + 2, radius, detail - 1.0);
    subdivide_triangle(geometry, triangle, radius, detail - 1.0);
}

/// 二十面体球を作る（G032:321）。
/// 係数は黄金比由来の定数列: a = radius * 0.525731112119133606,
/// b = radius * 0.850650808352039932。20 面を作り各面を detail 2 で細分化する。
pub fn build_icosphere(radius: f32) -> DisplayGeometry {
    let a = (radius as f64 * 0.525_731_112_119_133_6) as f32;
    let b = (radius as f64 * 0.850_650_808_352_04) as f32;
    let mut geometry = DisplayGeometry {
        vertices: vec![
            Point3::new(-a, 0.0, b), Point3::new(a, 0.0, b), Point3::new(-a, 0.0, -b), Point3::new(a, 0.0, -b),
            Point3::new(0.0, b, a), Point3::new(0.0, b, -a), Point3::new(0.0, -b, a), Point3::new(0.0, -b, -a),
            Point3::new(b, a, 0.0), Point3::new(-b, a, 0.0), Point3::new(b, -a, 0.0), Point3::new(-b, -a, 0.0),
        ],
        triangles: vec![
            [1, 4, 0], [4, 9, 0], [4, 5, 9], [8, 5, 4], [1, 8, 4],
            [1, 10, 8], [10, 3, 8], [8, 3, 5], [3, 2, 5], [3, 7, 2],
            [3, 10, 7], [10, 6, 7], [6, 11, 7], [6, 0, 11], [6, 1, 0],
            [10, 1, 6], [11, 0, 9], [2, 11, 9], [5, 2, 9], [11, 2, 7],
        ],
    };
    for i in 0..20 { subdivide_triangle(&mut geometry, i, radius, 2.0); }
    geometry
}

/// ブレンド木のノード。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendNode {
    /// 名前。
    pub name: String,
    /// レベル別値（7 段まで使う）。
    pub values: [f32; 7],
    /// レベル別件数。
    pub counts: [i32; 7],
    /// 子ノード列。
    pub children: Vec<BlendNode>,
}

/// 送信元木を送信先木へブレンド合成する（G032:330）。
/// レベルは 6 で頭打ち。値 = src * (1-blend) ではなく src*(1-blend) を既存値へ加える形:
/// 正確には dst = src_value * d + dst_value（d = 1 - blend_amount）。
pub fn merge_blend_tree(dst: &mut BlendNode, src: &BlendNode, level: i32, src_level: i32, blend_amount: f32) {
    let lvl = if level > 6 { 6 } else { level };
    if src.children.is_empty() { return; }
    let d = 1.0 - blend_amount;
    let mut index = 0usize;
    let n = src.children.len();
    let mut i = 0usize;
    loop {
        let s = &src.children[i];
        // 名前で既存の子を探す。無ければ新規作成する。
        let dst_index = match dst.children.iter().position(|c| c.name == s.name) {
            Some(pos) => { index = pos; pos }
            None => {
                dst.children.push(BlendNode { name: s.name.clone(), ..Default::default() });
                dst.children.len() - 1
            }
        };
        let child = &mut dst.children[dst_index];
        child.values[lvl as usize] = s.values[src_level as usize] * d + child.values[lvl as usize];
        child.counts[lvl as usize] = s.counts[src_level as usize];
        merge_blend_tree(child, s, lvl, src_level, blend_amount);
        if index < n - 1 { index += 1; }
        i += 1;
        if i >= n { break; }
    }
}

/// 描画レイアウト。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ProfileLayout {
    /// ページ数。
    pub pages: i32,
    /// 幅要素 0。
    pub width0: i32,
    /// 幅要素 1。
    pub width1: i32,
    /// 追加分。
    pub extra: i32,
    /// 開始フレーム。
    pub first: i32,
    /// 描画幅。
    pub width: i32,
    /// 高さ（ヒットテスト用）。
    pub height: i32,
    /// 時刻。
    pub time: i32,
}

/// テクスチャ描画の格子線計算（G032:331 の後半の純計算部）。
/// 赤線は 1000 ミリ秒間隔、緑線は 16666 ミリ秒間隔で、条件を満たす列に色を置く。
pub fn paint_time_grid(texture: &mut [u32], layout: &ProfileLayout, levels: i32, range: i32) {
    if levels < 1 { return; }
    let spacing = layout.width1 + layout.width0;
    let total = (spacing * levels + layout.extra) * layout.pages;
    let border = if layout.pages > 1 { 32 } else { 0 };
    let draw_width = layout.width - border;
    if range == 0 { return; }
    let pps = (draw_width * 1000) / range;
    let offset = (((layout.time % 1000) as f32 * 0.001) * pps as f32) as i32;
    if pps as f32 > 5.0 {
        let mut x = border - offset;
        let mut i = 0i32;
        while x < layout.width {
            if x >= 0 {
                for r in 0..total {
                    texture[(layout.width * r + x) as usize] = 0xff00_00ff;
                }
            }
            i += 1;
            x = i * pps - offset + border;
        }
    }
    let step = (draw_width * 16666) / range;
    if step > 0 {
        let mut x = border - offset;
        while x < layout.width {
            if x >= 0 {
                for r in 0..total {
                    texture[(layout.width * r + x) as usize] = 0xff00_ff00;
                    texture[(layout.width * r + x + 1) as usize] = 0xff00_ff00;
                }
            }
            x += step;
        }
    }
}

/// 座標から (行, レベル) を逆算する（G032:332 の座標計算部）。
/// 範囲外なら None。実際のサンプル取得は呼び出し側シームが担う。
pub fn profile_hit_test(x: i32, y: i32, levels: i32, layout: &ProfileLayout) -> Option<(i32, i32, i32)> {
    if levels < 1 { return None; }
    let pages = layout.pages;
    let border = if pages > 1 { 0x20 } else { 0 };
    if x < border || x >= layout.height { return None; }
    let w = layout.width1 + layout.width0;
    let stride = w * levels + layout.extra;
    let total = stride * pages;
    if y < 0 || y >= total { return None; }
    let idx = total - y - 1;
    let row = idx / stride;
    let level = (idx % stride) / w;
    Some((row, level, x - border))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triangles_share_edges() {
        let a = VertexTri { v0: 1, v1: 2, v2: 3 };
        let b = VertexTri { v0: 1, v1: 2, v2: 9 };
        let (mut u, mut e0, mut e1, mut e2) = (false, false, false, false);
        compare_triangles(&a, &b, &mut u, &mut e0, &mut e1, &mut e2);
        assert!(!u); assert!(e0); assert!(!e1); assert!(!e2);
    }
    #[test]
    fn points_below_planes_stops_at_outside() {
        let planes = [Plane { normal: Point3::new(0.0, 0.0, 1.0), constant: 0.0 }];
        assert!(all_points_below_planes(&[Point3::new(0.0, 0.0, -1.0)], &[], &planes, 0.5));
        assert!(!all_points_below_planes(&[Point3::new(0.0, 0.0, 1.0)], &[], &planes, 0.5));
    }
    #[test]
    fn icosphere_has_base_counts() {
        let g = build_icosphere(1.0);
        // 細分化で頂点・三角形は増える。初期の比率として三角形は 20 の倍数以上。
        assert!(g.triangles.len() >= 20);
        assert!(g.vertices.len() >= 12);
        let v0 = g.vertices[0];
        assert!((v0.x + 0.525_731_1).abs() < 1e-5);
    }
    #[test]
    fn subdivide_zero_detail_is_noop() {
        let mut g = DisplayGeometry { vertices: vec![Point3::default(); 3], triangles: vec![[0, 1, 2]] };
        subdivide_triangle(&mut g, 0, 1.0, 0.0);
        assert_eq!(g.triangles.len(), 1);
    }
    #[test]
    fn hit_test_maps_coordinates() {
        let layout = ProfileLayout { pages: 1, width0: 10, width1: 10, extra: 0, height: 100, ..Default::default() };
        assert_eq!(profile_hit_test(5, 19, 2, &layout), Some((0, 1, 5)));
        assert_eq!(profile_hit_test(5, 39, 2, &layout), Some((0, 0, 5)));
        assert_eq!(profile_hit_test(5, 40, 2, &layout), None);
    }
    #[test]
    fn blend_merges_values() {
        let mut src = BlendNode::default();
        src.children.push(BlendNode { name: "a".into(), values: [10.0; 7], counts: [3; 7], ..Default::default() });
        let mut dst = BlendNode::default();
        merge_blend_tree(&mut dst, &src, 9, 0, 0.25);
        assert_eq!(dst.children[0].values[6], 7.5);
        assert_eq!(dst.children[0].counts[6], 3);
    }
}
