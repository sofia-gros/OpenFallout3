//! B062 Havok系その3：凸包ファン構築・翼辺探索・支持点サンプリング。
use crate::vec4::Vec4;

/// 辺への参照（外部辺リストの要素、または面の辺スロット、または無し）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum EdgeRef {
    /// 外部辺リストのインデックス。
    External(i32),
    /// （面インデックス, 辺スロット）。
    FaceEdge(i32, i32),
    /// 無し（ヌル）。
    #[default]
    None,
}

/// ファン構築で使う頂点（位置と保留リンク）。
#[derive(Clone, Copy, Debug, Default)]
pub struct FanVertex {
    /// 位置。
    pub position: Vec4,
    /// 保留リンク（辺への参照）。
    pub pending: EdgeRef,
}

/// ファン構築で使う辺（頂点・次辺・反対辺・所属面）。
#[derive(Clone, Copy, Debug)]
pub struct FanEdge {
    /// 始点頂点。
    pub vertex: i32,
    /// 次辺。
    pub next: EdgeRef,
    /// 反対辺。
    pub opposite: EdgeRef,
    /// 所属面（面インデックス、無しは-1）。
    pub face: i32,
}

impl Default for FanEdge {
    fn default() -> Self {
        Self { vertex: -1, next: EdgeRef::None, opposite: EdgeRef::None, face: -1 }
    }
}

/// ファンの面（辺3本・法線・距離・保留）。
#[derive(Clone, Debug, Default)]
pub struct FanFace {
    /// 辺3本。
    pub edges: [FanEdge; 3],
    /// 法線。
    pub normal: Vec4,
    /// 距離。
    pub distance: f32,
    /// 保留フラグ。
    pub pending: i32,
}

/// ファン構築の対象（頂点列・外部辺列・面プール・空き面スタック）。
#[derive(Clone, Debug, Default)]
pub struct FanHull {
    /// 頂点列。
    pub vertices: Vec<FanVertex>,
    /// 外部辺列（境界辺など）。
    pub edges: Vec<FanEdge>,
    /// 面プール。
    pub faces: Vec<FanFace>,
    /// 空き面スタック（末尾が次に使われる）。
    pub free_faces: Vec<i32>,
}

fn get_edge(hull: &FanHull, r: EdgeRef) -> FanEdge {
    match r {
        EdgeRef::External(i) => hull.edges[i as usize],
        EdgeRef::FaceEdge(f, s) => hull.faces[f as usize].edges[s as usize],
        EdgeRef::None => FanEdge::default(),
    }
}

fn set_edge(hull: &mut FanHull, r: EdgeRef, e: FanEdge) {
    match r {
        EdgeRef::External(i) => hull.edges[i as usize] = e,
        EdgeRef::FaceEdge(f, s) => hull.faces[f as usize].edges[s as usize] = e,
        EdgeRef::None => {}
    }
}

/// 境界辺から三角形ファンを作る：空き面を段階付けし、面ごとの辺結線・反対辺・法線計算を行い、
/// 終点頂点の保留リンクを辿って境界を進める。戻り値 0=成功、2=境界が途切れた／法線が退化／閉じていない。
pub fn build_fan(hull: &mut FanHull, count: i32, first: EdgeRef, tip: i32) -> i32 {
    // 面の段階付け：まず空き面スタックの末尾側から、足りなければ面プールへ新規追加。
    let mut staged: Vec<i32> = Vec::new();
    let mut remaining = count;
    while remaining > 0 {
        match hull.free_faces.pop() {
            Some(f) => {
                staged.push(f);
                remaining -= 1;
            }
            None => break,
        }
    }
    while remaining > 0 {
        let index = hull.faces.len() as i32;
        hull.faces.push(FanFace::default());
        staged.push(index);
        remaining -= 1;
    }
    let first_edge = first;
    let mut boundary = first_edge;
    for i in 0..count {
        if boundary == EdgeRef::None {
            return 2;
        }
        let face_id = staged[i as usize];
        let next_face_id = if i + 1 < count { staged[(i + 1) as usize] } else { staged[0] };
        for s in 0..3 {
            hull.faces[face_id as usize].edges[s].face = face_id;
        }
        hull.faces[face_id as usize].edges[1].next = EdgeRef::FaceEdge(face_id, 2);
        hull.faces[face_id as usize].edges[2].next = EdgeRef::FaceEdge(face_id, 0);
        hull.faces[face_id as usize].edges[0].next = EdgeRef::FaceEdge(face_id, 1);
        let boundary_edge = get_edge(hull, boundary);
        let end = get_edge(hull, boundary_edge.next).vertex;
        let start = boundary_edge.vertex;
        hull.faces[face_id as usize].edges[0].vertex = end;
        hull.faces[face_id as usize].edges[2].vertex = tip;
        hull.faces[face_id as usize].edges[1].vertex = start;
        let mut be = boundary_edge;
        be.opposite = EdgeRef::FaceEdge(face_id, 0);
        set_edge(hull, boundary, be);
        hull.faces[face_id as usize].edges[0].opposite = boundary;
        hull.faces[next_face_id as usize].edges[1].opposite = EdgeRef::FaceEdge(face_id, 2);
        hull.faces[face_id as usize].edges[2].opposite = EdgeRef::FaceEdge(next_face_id, 1);
        let end_pos = hull.vertices[end as usize].position;
        let start_pos = hull.vertices[start as usize].position;
        let tip_pos = hull.vertices[tip as usize].position;
        // 差分は XYZ のみ（w は外積で 0 になる）。
        let along = Vec4::new(end_pos.x - start_pos.x, end_pos.y - start_pos.y, end_pos.z - start_pos.z, 0.0);
        let toward_tip = Vec4::new(start_pos.x - tip_pos.x, start_pos.y - tip_pos.y, start_pos.z - tip_pos.z, 0.0);
        let mut normal = along.cross3(toward_tip);
        // 二乗和は倍精度で評価し、単精度へ落としてからゼロ判定と逆数計算に使う
        // （正典の二乗和関数は単精度を返し、呼び出し側も正規化側もその値を使う）。
        let length_squared = ((normal.x * normal.x) as f64 + (normal.y * normal.y) as f64 + (normal.z * normal.z) as f64) as f32;
        if length_squared == 0.0 {
            return 2;
        }
        let inverse = 1.0f32 / ((length_squared as f64).sqrt() as f32);
        normal = normal.mul(inverse);
        hull.faces[face_id as usize].distance = normal.dot3(end_pos);
        hull.faces[face_id as usize].normal = normal;
        let next_vertex = end;
        boundary = hull.vertices[next_vertex as usize].pending;
        hull.vertices[next_vertex as usize].pending = EdgeRef::None;
    }
    for f in hull.faces.iter_mut() {
        f.pending = 0;
    }
    for v in hull.vertices.iter_mut() {
        v.pending = EdgeRef::None;
    }
    if boundary != first_edge { 2 } else { 0 }
}

/// 翼辺三角形（法線・原点距離・状態・辺3本）。
#[derive(Clone, Debug, Default)]
pub struct WingTriangle {
    /// 法線。
    pub normal: Vec4,
    /// 原点からの距離。
    pub distance_to_origin: f32,
    /// 訪問済みかどうか。
    pub visited: bool,
    /// 辺ごとの（始点, 終点, 隣接三角形, 隣接辺のスロット）。
    pub edges: [(Vec4, Vec4, i32, i32); 3],
}

/// 最近平面三角形を探索する：許容範囲を超えて外側にある辺を辿って隣へ移る。
/// good_edge は辺の通し番号（三角形番号×3＋スロット、無しは-1）。事前準備の呼び出しはシーム側。
pub fn find_nearest_triangle(triangles: &mut [WingTriangle], start: usize, good_edge: i32) -> usize {
    const TOL: f32 = 1e-5; // 距離許容値（正典の名前付き定数）。
    let mut good_edge = good_edge;
    let mut nearest = start;
    let mut found = false;
    let mut failed = false;
    while !found && !failed {
        triangles[nearest].visited = true;
        let mut e = 0usize;
        while e < 3 {
            let (s, en, neighbour, neighbour_slot) = triangles[nearest].edges[e];
            if nearest as i32 * 3 + e as i32 == good_edge {
                e += 1;
                continue;
            }
            let edge_vec = en.sub(s);
            let edge_len2 = edge_vec.length_squared3();
            let edge_normal = edge_vec.cross3(triangles[nearest].normal);
            let dist = s.dot3(edge_normal);
            if dist * dist.abs() < -TOL * TOL * edge_len2 {
                let nb = neighbour as usize;
                if triangles[start].distance_to_origin > 0.0
                    && triangles[nb].distance_to_origin < triangles[start].distance_to_origin * 0.9
                {
                    e += 1;
                    continue;
                }
                good_edge = neighbour * 3 + neighbour_slot;
                nearest = nb;
                failed = triangles[nb].visited;
                break;
            }
            e += 1;
        }
        found = e == 3;
    }
    nearest
}

/// 支持点サンプリングの結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleResult {
    /// 平面。
    pub plane: Vec4,
    /// A側の点。
    pub point_a: Vec4,
    /// B側の点。
    pub point_b: Vec4,
}

/// 直交ベクトル（正典の手順）：絶対値最小の成分を軸に選び、他の2成分を入れ替えて片方を反転する。
pub fn perpendicular_vector(v: Vec4) -> Vec4 {
    let mut min = 0usize;
    let mut ok1 = 1usize;
    let mut ok2 = 2usize;
    let mut a0 = v.x.abs();
    let a1 = v.y.abs();
    let a2 = v.z.abs();
    if a1 < a0 {
        ok1 = 0;
        min = 1;
        a0 = a1;
    }
    if a2 < a0 {
        ok2 = min;
        min = 2;
    }
    let _ = min;
    let mut out = Vec4::splat(0.0);
    let set = |out: &mut Vec4, i: usize, val: f32| match i {
        0 => out.x = val,
        1 => out.y = val,
        _ => out.z = val,
    };
    set(&mut out, ok1, v.get(ok2));
    set(&mut out, ok2, -v.get(ok1));
    out
}

/// 長さの逆数（0なら0）を掛ける正規化。
fn normalize3_exact(v: Vec4) -> Vec4 {
    let l2 = v.length_squared3();
    let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    v.mul(inv)
}

/// サンプリング中核：3軸の正負方向を試し、その後は縮小しながら直交方向を試す。
/// 方向ごとの支持計算はシーム、各試行で平面を更新する駆動部を着地させる。
pub fn sample_support_directions(
    initial_plane_w: f32,
    axes: &[Vec4; 3],
    evaluate: &mut dyn FnMut(Vec4, &mut SampleResult),
) -> SampleResult {
    let mut result = SampleResult {
        plane: Vec4::new(0.0, 0.0, 0.0, initial_plane_w),
        ..Default::default()
    };
    for axis in axes.iter() {
        evaluate(*axis, &mut result);
        evaluate(axis.neg(), &mut result);
    }
    let mut limit = 1.0f32;
    loop {
        limit *= 0.99;
        let base = result.plane;
        let perp = normalize3_exact(perpendicular_vector(base));
        let cross = base.cross3(perp);
        let perp = perp.mul(limit);
        let cross = cross.mul(limit);
        let n1 = base.add(perp);
        let n2 = base.sub(perp);
        let n3 = base.add(cross);
        let n4 = base.sub(cross);
        // 拡大率は n1 の長さの逆数だけを使い、4方向すべてへ適用する（正典の式どおり）。
        let l2 = n1.length_squared3();
        let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
        for n in [n1, n2, n3, n4] {
            evaluate(n.mul(inv), &mut result);
        }
        limit *= 0.5;
        if limit <= 0.001 {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fan_hull(end_pending: EdgeRef) -> FanHull {
        // 始点頂点0・終点頂点1・先端頂点2の1枚ファン用ハル。
        let mut hull = FanHull::default();
        hull.vertices = vec![
            FanVertex { position: Vec4::new(0.0, 0.0, 0.0, 0.0), pending: EdgeRef::None },
            FanVertex { position: Vec4::new(1.0, 0.0, 0.0, 0.0), pending: end_pending },
            FanVertex { position: Vec4::new(0.0, 1.0, 0.0, 0.0), pending: EdgeRef::None },
        ];
        hull.edges = vec![
            FanEdge { vertex: 0, next: EdgeRef::External(1), ..Default::default() },
            FanEdge { vertex: 1, ..Default::default() },
        ];
        hull
    }
    #[test]
    fn fan_degenerate_returns_2() {
        // 終点を始点と同位置にすると法線が退化して2を返す。
        let mut hull = fan_hull(EdgeRef::None);
        hull.vertices[1].position = Vec4::new(0.0, 0.0, 0.0, 0.0);
        assert_eq!(build_fan(&mut hull, 1, EdgeRef::External(0), 2), 2);
    }
    #[test]
    fn fan_closed_returns_0() {
        // 終点頂点の保留リンクが開始辺を指せばファンは閉じて0を返す。
        let mut hull = fan_hull(EdgeRef::External(0));
        assert_eq!(build_fan(&mut hull, 1, EdgeRef::External(0), 2), 0);
        // 法線は (0,0,-1)、距離は終点との内積で0。反対辺が結線される。
        assert_eq!(hull.faces[0].normal, Vec4::new(0.0, 0.0, -1.0, 0.0));
        assert_eq!(hull.faces[0].distance, 0.0);
        assert_eq!(hull.faces[0].edges[0].opposite, EdgeRef::External(0));
        assert_eq!(hull.edges[0].opposite, EdgeRef::FaceEdge(0, 0));
    }
    #[test]
    fn fan_normalize_uses_float_truncated_length() {
        // 二乗和は単精度へ落としてから、その値で逆数を取る。
        // この形状では切り捨ての有無で法線が 1 ulp 変わる。
        let mut hull = fan_hull(EdgeRef::External(0));
        hull.vertices[2].position = Vec4::new(0.0, -8.377_404, -5.568_979, 0.0);
        assert_eq!(build_fan(&mut hull, 1, EdgeRef::External(0), 2), 0);
        assert_eq!(hull.faces[0].normal.y.to_bits(), 0xbf0d_b8d3);
        assert_eq!(hull.faces[0].normal.z.to_bits(), 0x3f55_312d);
    }
    #[test]
    fn fan_tiny_cross_returns_2() {
        // 外積成分が約 1e-23 の退化ファン：二乗和は単精度で 0 になり 2 を返す。
        let mut hull = fan_hull(EdgeRef::External(0));
        hull.vertices[2].position = Vec4::new(0.0, -1.0e-23, 0.0, 0.0);
        assert_eq!(build_fan(&mut hull, 1, EdgeRef::External(0), 2), 2);
    }
    #[test]
    fn fan_open_returns_2() {
        // 保留リンクが無ければ境界は開始辺へ戻らず2を返す。
        let mut hull = fan_hull(EdgeRef::None);
        assert_eq!(build_fan(&mut hull, 1, EdgeRef::External(0), 2), 2);
    }
    #[test]
    fn wing_stays_when_no_edge_outside() {
        let mut tris = vec![WingTriangle {
            normal: Vec4::new(0.0, 0.0, 1.0, 0.0),
            distance_to_origin: 1.0,
            visited: false,
            edges: [
                (Vec4::new(0.0, 0.0, 0.0, 0.0), Vec4::new(1.0, 0.0, 0.0, 0.0), 0, 0),
                (Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0), 0, 1),
                (Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::new(0.0, 0.0, 0.0, 0.0), 0, 2),
            ],
        }];
        assert_eq!(find_nearest_triangle(&mut tris, 0, -1), 0);
        assert!(tris[0].visited);
    }
}
