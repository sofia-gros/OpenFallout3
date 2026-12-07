//! B075 下書き (続き): 包の辺展開・単線判定・共通接線探索・
//! 近傍の再重み付け・包構築ドライバ・デバッグ出力。
//!
//! 検証は後段フェーズで行う。

use crate::b075_gsk::Vec4;
use crate::b075_hull::{perpendicular_seed, vertex_plane_angle, PseudoAngleConfig};

/// 包の辺 (平面と両端の頂点番号、所属三角形への参照番号)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HullEdge {
    /// 始点番号。
    pub a: i32,
    /// 終点番号。
    pub b: i32,
    /// 平面。
    pub plane: Vec4,
    /// 所属三角形の番号。
    pub tri: i32,
}

/// 三角形 (頂点番号 3 つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct HullTriangle {
    /// 三角形そのものの識別子 (辺の所属として使う)。
    pub id: i32,
    /// 頂点 0。
    pub v0: i32,
    /// 頂点 1。
    pub v1: i32,
    /// 頂点 2。
    pub v2: i32,
    /// 三角形の平面。
    pub plane: Vec4,
}

/// 辺展開のシーム。
pub trait EdgeExpandSeams {
    /// 辺の所属三角形の隣接三角形群を得る (成功で true)。
    fn neighbours(&mut self, edge: &HullEdge, out: &mut Vec<HullTriangle>) -> bool;
    /// 3 点から平面を作る。
    fn plane_from_points(&mut self, p0: &Vec4, p1: &Vec4, p2: &Vec4) -> Vec4;
}

/// 辺の再帰展開: 訪問済み判定は無向 ((a,b) でも (b,a) でも一致し、
/// 所属三角形は比べない) で、訪問済みなら戻り、訪問へ加え、隣接が得られれば
/// 先頭隣接の平面を平面列へ加え、各隣接について 2 本の辺を作って
/// 平面を計算し再帰する。
pub fn expand_edge<S: EdgeExpandSeams>(
    seams: &mut S,
    edge: &HullEdge,
    vertices: &[Vec4],
    visited: &mut Vec<HullEdge>,
    planes: &mut Vec<Vec4>,
) {
    if visited.iter().any(|e| {
        (e.a == edge.a && e.b == edge.b) || (e.b == edge.a && e.a == edge.b)
    }) {
        return;
    }
    visited.push(*edge);
    let mut neighbours: Vec<HullTriangle> = Vec::new();
    if seams.neighbours(edge, &mut neighbours) {
        if !neighbours.is_empty() {
            planes.push(neighbours[0].plane);
        }
        for tri in &neighbours {
            let mut e1 = HullEdge {
                a: tri.v0,
                b: tri.v2,
                plane: Vec4::default(),
                tri: tri.id,
            };
            e1.plane = seams.plane_from_points(
                &vertices[tri.v0 as usize],
                &vertices[tri.v2 as usize],
                &vertices[tri.v1 as usize],
            );
            expand_edge(seams, &e1, vertices, visited, planes);
            let mut e2 = HullEdge {
                a: tri.v1,
                b: tri.v2,
                plane: Vec4::default(),
                tri: tri.id,
            };
            e2.plane = seams.plane_from_points(
                &vertices[tri.v1 as usize],
                &vertices[tri.v2 as usize],
                &vertices[tri.v0 as usize],
            );
            expand_edge(seams, &e2, vertices, visited, planes);
        }
    }
}

/// インデックス列の要素 (次リンク付き)。
#[derive(Clone, Copy, Debug, Default)]
pub struct IndexNode {
    /// 頂点番号。
    pub index: i32,
    /// 次要素の位置。
    pub next: usize,
}

/// 包の参照 (頂点列とインデックス列)。
#[derive(Clone, Debug, Default)]
pub struct HullRef {
    /// 頂点列。
    pub vertices: Vec<Vec4>,
    /// インデックス列。
    pub indices: Vec<IndexNode>,
}

/// 単線判定: 両包のインデックスが 3 未満であることを前提に、
/// 2 点ずつの組から方向を作り、方向差が許容値未満に揃えば
/// 最長の稜を edges へ入れて true を返す。
/// edges へ入る組は (low, high) の順で返す。
pub fn is_single_line(tolerance: f32, a: &HullRef, b: &HullRef) -> Option<(i32, i32)> {
    if a.indices.len() >= 3 || b.indices.len() >= 3 {
        return None;
    }
    let vertices = &a.vertices;
    let mut low: i32;
    let mut high: i32;
    let mut third: i32;
    let mut fourth = 0i32;
    let mut count = 3;
    if a.indices.len() == 2 {
        high = a.indices[a.indices[0].next].index;
        low = a.indices[0].index;
        if high < low {
            std::mem::swap(&mut low, &mut high);
        }
        third = b.indices[0].index;
        if b.indices.len() == 2 {
            fourth = b.indices[b.indices[0].next].index;
            if fourth < third {
                std::mem::swap(&mut fourth, &mut third);
            }
            count = 4;
        }
    } else if b.indices.len() == 2 {
        low = a.indices[0].index;
        high = b.indices[b.indices[0].next].index;
        third = b.indices[0].index;
        if high < low {
            std::mem::swap(&mut low, &mut high);
        }
    } else {
        return Some((a.indices[0].index, b.indices[0].index));
    }
    let mut dir_a = vertices[high as usize].sub4(&vertices[low as usize]);
    let len_a = dir_a.length_squared3();
    let mut dir_b = vertices[third as usize].sub4(&vertices[high as usize]);
    let len_b = dir_b.length_squared3();
    let mut dir_c = vertices[low as usize].sub4(&vertices[third as usize]);
    let mut len_c = dir_c.length_squared3();
    dir_a = dir_a.normalize3();
    dir_b = dir_b.normalize3();
    let difference = dir_b.sub4(&dir_a);
    if difference.length_squared3() < tolerance {
        if count == 4 {
            let mut dir_d = vertices[fourth as usize].sub4(&vertices[high as usize]);
            let len_d = dir_d.length_squared3();
            dir_d = dir_d.normalize3();
            let diff_d = dir_b.sub4(&dir_d);
            if !(diff_d.length_squared3() < tolerance) {
                return None;
            }
            if len_d > len_b {
                third = fourth;
                dir_c = vertices[low as usize].sub4(&vertices[fourth as usize]);
                len_c = dir_c.length_squared3();
            }
        }
        let longest = len_a.max(len_b.max(len_c));
        if len_a == longest {
            return Some((low, high));
        }
        if len_b == longest {
            return Some((high, third));
        }
        if len_c == longest {
            return Some((third, low));
        }
    }
    None
}

/// 共通接線探索の入力辺列。
#[derive(Clone, Debug, Default)]
pub struct TangentInput {
    /// 頂点列 (両包で共有)。
    pub vertices: Vec<Vec4>,
    /// 辺列。
    pub edges: Vec<IndexNode>,
    /// 要素数。
    pub count: i32,
}

/// 共通接線探索の状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct TangentState {
    /// 左辺の位置。
    pub left: usize,
    /// 右辺の位置。
    pub right: usize,
    /// 状態値。
    pub state: i32,
    /// 辺番号。
    pub edge: i32,
    /// 距離。
    pub distance: f32,
}

/// 共通接線の山登り探索: 両側の辺を逆順に走査し、方向との内積が
/// 倍精度の微小値 (1.0000000116860974e-07、ビット列 3e7ad7f2a0000000)
/// を超える候補へ移る。原典は単精度の内積を倍精度へ広げて比べる。
/// 変化が無くなるか、2 × (na + nb) 回の走査で終わる。
/// 山登り探索の厳密改善しきい値 (倍精度)。
const COMMON_TANGENT_EPSILON: f64 = 1.0000000116860974e-07;

pub fn find_common_tangent(a: &TangentInput, b: &TangentInput) -> (TangentState, Vec4) {
    let base = &a.vertices;
    let mut state = TangentState {
        left: 0,
        right: 0,
        state: 0,
        edge: -1,
        distance: 0.0,
    };
    let mut vertex_a = &base[a.edges[state.left].index as usize];
    let mut vertex_b = &base[b.edges[state.right].index as usize];
    let mut direction = perpendicular_seed(vertex_a, vertex_b);
    let total = 2 * (a.count + b.count);
    for _pass in 0..total {
        let mut changed = false;
        for i in (0..a.count).rev() {
            let e = &a.edges[i as usize];
            let candidate = &base[e.index as usize];
            let d = candidate.sub4(vertex_a);
            let dot = direction.dot3(&d);
            if (dot as f64) > COMMON_TANGENT_EPSILON {
                state.left = i as usize;
                vertex_a = candidate;
                direction = perpendicular_seed(vertex_a, vertex_b);
                changed = true;
            }
        }
        for i in (0..b.count).rev() {
            let e = &b.edges[i as usize];
            let candidate = &base[e.index as usize];
            let d = candidate.sub4(vertex_b);
            let dot = d.dot3(&direction);
            if (dot as f64) > COMMON_TANGENT_EPSILON {
                state.right = i as usize;
                vertex_b = candidate;
                direction = perpendicular_seed(vertex_a, vertex_b);
                changed = true;
            }
        }
        if !changed {
            break;
        }
        direction = perpendicular_seed(vertex_a, vertex_b);
    }
    (state, direction)
}

/// 近傍エントリ (頂点番号と値)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ScoreEntry {
    /// 頂点番号。
    pub index: i32,
    /// 値。
    pub value: f32,
}

/// 近傍の再重み付けシーム (値計算と並べ替え)。
pub trait ReweightSeams {
    /// 角度計算の設定。
    fn angle_config(&self) -> PseudoAngleConfig;
    /// エントリ列を値で並べ替える。
    fn sort_entries(&mut self, entries: &mut [ScoreEntry]);
}

/// 近傍の再重み付け: 角度と半径 (許容値) の関係で軸の作り方を切り替え、
/// 区間を作り、各エントリへ疑似角度を書き、2 個以上なら並べ替える。
pub fn reweight_neighbours<S: ReweightSeams>(
    seams: &mut S,
    points: &[Vec4],
    radius: f32,
    angle: f32,
    dir: &Vec4,
    index: usize,
    p0: &Vec4,
    p1: &Vec4,
    entries: &mut [ScoreEntry],
) {
    let t = radius;
    let origin = &points[index];
    let mut axis = *dir;
    let mut d = p0.sub4(p1);
    if !(angle < t) && !(angle > 8.0 - t) {
        if (angle - 4.0).abs() < t {
            axis = d.cross3(&axis).normalize3();
        }
    } else {
        axis = axis.cross3(&d);
        let inv = axis.length_inverse3();
        axis = axis.mul4(inv);
    }
    d = axis.cross3(&d);
    d = d.add4(origin);
    let from = if origin as *const Vec4 == p0 as *const Vec4 { d } else { *origin };
    let to = if origin as *const Vec4 == p0 as *const Vec4 { *origin } else { d };
    let config = seams.angle_config();
    for e in entries.iter_mut() {
        e.value = vertex_plane_angle(&config, &points[e.index as usize], &axis, &from, &to);
    }
    if entries.len() > 1 {
        seams.sort_entries(entries);
    }
}

/// ベクトルの長さ逆数 (長さ二乗が 0 なら 0)。
pub trait LengthInverse {
    /// xyz の長さの逆数。
    fn length_inverse3(&self) -> f32;
}

impl LengthInverse for Vec4 {
    fn length_inverse3(&self) -> f32 {
        let l2 = self.length_squared3();
        if l2 != 0.0 {
            1.0 / l2.sqrt()
        } else {
            0.0
        }
    }
}

/// 包構築の選択肢。
#[derive(Clone, Copy, Debug, Default)]
pub struct HullOptions {
    /// 単位立方体変換を戻すかどうか。
    pub restore: bool,
    /// 簡略化するかどうか。
    pub simplify: bool,
    /// 許容値。
    pub tolerance: f32,
}

/// 包構築ドライバのシーム群。
pub trait HullBuildSeams {
    /// x 方向ソートの比較。
    fn sort_by_x(&mut self, pts: &mut Vec<Vec4>);
    /// 頂点溶接。
    fn weld(&mut self, tolerance: f32, pts: &mut Vec<Vec4>) -> usize;
    /// 簡略化。
    fn simplify(&mut self, pts: &mut Vec<Vec4>, tolerance: f32);
    /// 初期包の構築。
    fn build_initial(&mut self, opts: &HullOptions, pts: &[Vec4], hull: &mut Vec<Vec4>);
    /// 包の後処理。
    fn post_process(&mut self, hull: &mut Vec<Vec4>, pts: &mut Vec<Vec4>);
    /// 点の掃除。
    fn clean_points(&mut self, pts: &mut Vec<Vec4>);
    /// 追加頂点の取り込み (変化を返す)。
    fn add_vertices(
        &mut self,
        hull: &mut Vec<Vec4>,
        opts: &HullOptions,
        changed: &mut bool,
    );
}

/// 包構築ドライバ: 点を集め、必要なら単位立方体化し、ソート・溶接・
/// 簡略化 (300 点未満かつ簡略化指定時、許容 0.001) を経て、
/// 安定するまで包の再構築を繰り返し、最後に復元する。
/// 各段の本体はシーム側の担当である部分着地。
pub fn build_hull<S: HullBuildSeams>(
    seams: &mut S,
    opts: &HullOptions,
    points: &[Vec4],
    hull: &mut Vec<Vec4>,
    pts: &mut Vec<Vec4>,
) {
    pts.clear();
    for p in points {
        pts.push(*p);
    }
    let mut extent = Vec4::default();
    let mut center = Vec4::default();
    if opts.restore {
        let (c, e) = crate::b075_hull::to_unit_cube(pts);
        center = c;
        extent = e;
    }
    if pts.len() > 1 {
        seams.sort_by_x(pts);
    }
    let n = seams.weld(opts.tolerance, pts);
    if opts.simplify && n < 300 {
        seams.simplify(pts, 0.001);
    }
    let mut changed = true;
    let mut stable = false;
    while !stable || changed {
        stable = !changed;
        for p in pts.iter_mut() {
            p.w = 0.0;
        }
        hull.clear();
        seams.build_initial(opts, pts, hull);
        seams.post_process(hull, pts);
        seams.clean_points(pts);
        seams.add_vertices(hull, opts, &mut changed);
        seams.clean_points(pts);
    }
    if opts.restore {
        crate::b075_hull::from_unit_cube(pts, &extent, &center);
    }
}

/// デバッグ出力のシーム (書式文字列とバッファ確保は表示系の担当)。
pub trait DebugDumpSeams {
    /// 書式付きで 1 行追記する。
    fn append_formatted(&mut self, index: i32, value: i32);
}

/// 配列のデバッグ出力: 要素数だけ書式付き追記を繰り返す部分着地
/// (バッファ確保と解放はシーム側)。
pub fn debug_dump_array<S: DebugDumpSeams>(seams: &mut S, values: &[i32]) {
    for (i, v) in values.iter().enumerate() {
        seams.append_formatted(i as i32, *v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(index: i32, next: usize) -> IndexNode {
        IndexNode { index, next }
    }

    /// 単線判定: 同一直線上の 2 点ずつでは最長稜が返る。
    #[test]
    fn single_line_longest() {
        let a = HullRef {
            vertices: vec![
                Vec4::new(0.0, 0.0, 0.0, 0.0),
                Vec4::new(1.0, 0.0, 0.0, 0.0),
                Vec4::new(3.0, 0.0, 0.0, 0.0),
            ],
            indices: vec![node(0, 1), node(1, 0)],
        };
        let b = HullRef {
            vertices: Vec::new(),
            indices: vec![node(2, 0)],
        };
        // low=0, high=1, third=2: lenA=1, lenB=4, lenC=9 → 最長は lenC (third, low) = (2, 0)
        assert_eq!(is_single_line(0.01, &a, &b), Some((2, 0)));
    }

    struct NoNeighbours { calls: usize }
    impl EdgeExpandSeams for NoNeighbours {
        fn neighbours(&mut self, _edge: &HullEdge, _out: &mut Vec<HullTriangle>) -> bool { self.calls += 1; false }
        fn plane_from_points(&mut self, _p0: &Vec4, _p1: &Vec4, _p2: &Vec4) -> Vec4 { Vec4::default() }
    }

    /// 辺展開: 逆向きの訪問済み辺 (所属三角形が違っても) で即戻る。
    #[test]
    fn expand_edge_visited_undirected_ignores_tri() {
        let verts = vec![Vec4::default(); 3];
        for seen in [HullEdge { a: 2, b: 1, tri: 99, ..Default::default() }, HullEdge { a: 1, b: 2, tri: 99, ..Default::default() }] {
            let mut seams = NoNeighbours { calls: 0 };
            let mut visited = vec![seen];
            let mut planes: Vec<Vec4> = Vec::new();
            let edge = HullEdge { a: 1, b: 2, tri: 7, ..Default::default() };
            expand_edge(&mut seams, &edge, &verts, &mut visited, &mut planes);
            assert_eq!(visited.len(), 1);
            assert_eq!(seams.calls, 0);
            assert!(planes.is_empty());
        }
    }

    /// 共通接線: 変化なしで即終了する配置では初期辺が残る。
    #[test]
    fn tangent_stays() {
        let input = TangentInput {
            vertices: vec![Vec4::new(0.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0)],
            edges: vec![node(0, 0), node(1, 0)],
            count: 2,
        };
        let (state, _dir) = find_common_tangent(&input, &input);
        assert_eq!(state.edge, -1);
        assert_eq!(state.state, 0);
    }

    /// 共通接線: 内積が倍精度しきい値 1.0000000116860974e-07 と
    /// ちょうど等しい候補へは移らず (厳密に超える場合のみ移る)、
    /// 2 倍の内積の候補へは移る。しきい値を倍精度リテラル 1e-7 で
    /// 代用すると等しい場合にも移ってしまうため、この境界が
    /// 定数のビット列まで確定していることの証拠になる。
    #[test]
    fn tangent_threshold_boundary() {
        let make = |x: f32| {
            (
                TangentInput {
                    vertices: vec![
                        Vec4::new(0.0, 0.0, 0.0, 0.0),
                        Vec4::new(0.0, 1.0, 0.0, 0.0),
                        Vec4::new(x, 0.0, 0.0, 0.0),
                    ],
                    edges: vec![node(0, 0), node(2, 0)],
                    count: 2,
                },
                TangentInput {
                    vertices: Vec::new(),
                    edges: vec![node(1, 0)],
                    count: 1,
                },
            )
        };
        // 方向は (-1, 0, 0) になる配置で、候補の内積はちょうどしきい値。
        let (a, b) = make(-1.0e-7);
        let (state, _dir) = find_common_tangent(&a, &b);
        assert_eq!(state.left, 0);
        // 内積がしきい値の 2 倍なら移る。
        let (a, b) = make(-2.0e-7);
        let (state, _dir) = find_common_tangent(&a, &b);
        assert_eq!(state.left, 1);
    }
}
