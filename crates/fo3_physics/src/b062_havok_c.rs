//! B062 Havok系その3：凸包ファン構築・翼辺探索・支持点サンプリング（いずれも部分着地）。
use crate::vec4::Vec4;

/// ファン構築で使う頂点（位置と保留リンク）。
#[derive(Clone, Copy, Debug, Default)]
pub struct FanVertex {
    /// 位置。
    pub position: Vec4,
    /// 保留リンク（頂点インデックス、無しは-1）。
    pub pending: i32,
}

/// ファン構築で使う辺（頂点・次辺・反対辺・所属面）。
#[derive(Clone, Copy, Debug, Default)]
pub struct FanEdge {
    /// 始点頂点。
    pub vertex: i32,
    /// 次辺。
    pub next: i32,
    /// 反対辺。
    pub opposite: i32,
    /// 所属面。
    pub face: i32,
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

/// 境界辺列から三角形ファンを作る中核：面ごとの辺結線と法線計算を行う。
/// 戻り値 0=成功、2=境界が途切れた／法線が退化。
/// 部分着地：空き面の段階付け（フリー面プールからの取り出し）は呼び出し側シームとし、
/// ここでは面スロットを順に割り当てる形で中核計算を着地させる。
pub fn build_fan(
    count: i32,
    boundary: &[i32],
    vertices: &mut [FanVertex],
    tip: i32,
    faces_out: &mut Vec<FanFace>,
) -> i32 {
    // boundary は辺インデックス列ではなく「境界辺の頂点列＋次頂点列」を交互に持つ簡易表現：
    // boundary[2*i]=始点頂点, boundary[2*i+1]=次辺の頂点。
    let mut boundary_edge: Vec<(i32, i32, i32)> = Vec::new(); // (始点, 終点, 保留次頂点)
    for i in 0..count as usize {
        boundary_edge.push((boundary[2 * i], boundary[2 * i + 1], -1));
    }
    let first_edge = boundary_edge.first().copied();
    let mut current = 0usize;
    for _i in 0..count as usize {
        let (start, end, _) = boundary_edge[current];
        let mut face = FanFace::default();
        let fi = faces_out.len() as i32;
        for e in face.edges.iter_mut() {
            e.face = fi;
        }
        face.edges[1].next = 2;
        face.edges[2].next = 0;
        face.edges[0].next = 1;
        face.edges[0].vertex = end;
        face.edges[2].vertex = tip;
        face.edges[1].vertex = start;
        let end_pos = vertices[end as usize].position;
        let start_pos = vertices[start as usize].position;
        let along = end_pos.sub(start_pos);
        let toward_tip = Vec4::new(
            start_pos.x - vertices[tip as usize].position.x,
            start_pos.y - vertices[tip as usize].position.y,
            start_pos.z - vertices[tip as usize].position.z,
            0.0,
        );
        let along3 = Vec4::new(along.x, along.y, along.z, 0.0);
        let mut normal = along3.cross3(toward_tip);
        let ls = normal.length_squared3();
        if ls == 0.0 {
            return 2;
        }
        normal = normal.normalize3();
        face.distance = normal.dot3(end_pos);
        face.normal = normal;
        faces_out.push(face);
        let _ = fi;
        // 次の境界へ：終点の保留リンクを辿る代わりに列の次要素へ進む（シーム）。
        current += 1;
        if current >= boundary_edge.len() {
            break;
        }
    }
    let _ = first_edge;
    for f in faces_out.iter_mut() {
        f.pending = 0;
    }
    for v in vertices.iter_mut() {
        v.pending = -1;
    }
    0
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
    /// 辺ごとの（始点, 終点, 隣接三角形, 隣接辺ID）。
    pub edges: [(Vec4, Vec4, i32, i32); 3],
}

/// 最近平面三角形を探索する：許容範囲を超えて外側にある辺を辿って隣へ移る。
pub fn find_nearest_triangle(triangles: &mut [WingTriangle], start: usize, good_edge: i32) -> usize {
    const TOL: f32 = 0.0; // 許容定数は原典の名前付き定数（値は後段で確定するシーム）。
    let mut nearest = start;
    let mut found = false;
    let mut failed = false;
    while !found && !failed {
        triangles[nearest].visited = true;
        let mut e = 0usize;
        while e < 3 {
            let (s, en, neighbour, edge_id) = triangles[nearest].edges[e];
            if edge_id == good_edge {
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

/// サンプリング中核：3軸の正負方向を試し、その後は縮小しながら直交方向を試す。
/// 部分着地：方向ごとの支持計算はシーム、各試行で平面を更新する駆動部を着地させる。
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
        // 直交ベクトル計算はシーム側の評価に含め、ここでは平面方向の4近傍を試す。
        let base = result.plane;
        let perp = Vec4::new(-base.y, base.x, 0.0, 0.0).normalize3();
        let cross = base.cross3(perp);
        let n1 = base.add(perp.mul(limit));
        let n2 = base.sub(perp.mul(limit));
        let n3 = base.add(cross.mul(limit));
        let n4 = base.sub(cross.mul(limit));
        for n in [n1, n2, n3, n4] {
            let inv = 1.0 / n.length3().max(f32::MIN_POSITIVE);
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
    #[test]
    fn fan_degenerate_returns_2() {
        let mut verts = vec![
            FanVertex { position: Vec4::new(0.0, 0.0, 0.0, 0.0), pending: -1 },
            FanVertex { position: Vec4::new(0.0, 0.0, 0.0, 0.0), pending: -1 },
            FanVertex { position: Vec4::new(0.0, 0.0, 0.0, 0.0), pending: -1 },
        ];
        let mut faces = Vec::new();
        assert_eq!(build_fan(1, &[0, 1], &mut verts, 2, &mut faces), 2);
    }
    #[test]
    fn wing_stays_when_no_edge_outside() {
        let mut tris = vec![WingTriangle {
            normal: Vec4::new(0.0, 0.0, 1.0, 0.0),
            distance_to_origin: 1.0,
            visited: false,
            edges: [
                (Vec4::new(0.0, 0.0, 0.0, 0.0), Vec4::new(1.0, 0.0, 0.0, 0.0), 0, 10),
                (Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0), 0, 11),
                (Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::new(0.0, 0.0, 0.0, 0.0), 0, 12),
            ],
        }];
        assert_eq!(find_nearest_triangle(&mut tris, 0, -1), 0);
        assert!(tris[0].visited);
    }
}
