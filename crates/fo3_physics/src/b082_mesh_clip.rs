//! 衝突ワールドの三角形に対するソースメッシュのクリップと生成（バンドル B082）。

use crate::b082_mesh_geom::Vec4;

/// クリップ対象のソースメッシュ。
#[derive(Clone, Debug, Default)]
pub struct ClipSourceMesh {
    /// 頂点列。
    pub vertices: Vec<Vec4>,
    /// 三角形の頂点添字列（3 つ組）。
    pub triangles: Vec<[u32; 3]>,
}

/// ワールド側の衝突三角形 1 件。
#[derive(Clone, Copy, Debug)]
pub struct ClipCollisionHit {
    /// 3 頂点の位置。
    pub points: [Vec4; 3],
    /// 平面。
    pub plane: Vec4,
}

/// クリップ結果の出力メッシュ。
#[derive(Clone, Debug, Default)]
pub struct ClipOutputMesh {
    /// 頂点列。
    pub vertices: Vec<Vec4>,
    /// 三角形（頂点添字 3 つとマテリアル）。
    pub triangles: Vec<[u32; 4]>,
}

/// クリップ処理の外部操作シーム。
pub trait ClipWorldOps {
    /// 変換を頂点へ適用する。
    fn transform_vertex(&mut self, transform: u64, vertex: Vec4) -> Vec4;
    /// 3 点の境界（最小・最大）を求める。
    fn points_bounds(&mut self, points: &[Vec4; 3]) -> [Vec4; 2];
    /// 境界でワールドを照会し、ヒット添字列を返す。
    fn query_world(&mut self, bounds: [Vec4; 2]) -> Vec<usize>;
    /// 三角形同士の重なり判定。
    fn triangles_overlap(&mut self, triangle: &[Vec4; 3], other: &[Vec4; 3]) -> bool;
}

/// 平面との符号付き距離（成分積の z + 平面 w、y + x の順で加算）。
fn dot_plane(plane: Vec4, p: Vec4, plane_w: f32) -> f32 {
    (plane[2] * p[2] + plane_w) + (plane[1] * p[1] + plane[0] * p[0])
}

/// 2 点間の距離（成分差の二乗和を z + (y + x) の順で加算し平方根）。
fn distance(a: Vec4, b: Vec4) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let sq = [d[0] * d[0], d[1] * d[1], d[2] * d[2]];
    (sq[2] + (sq[1] + sq[0])).sqrt()
}

/// 平面との交点。t = da / (da - db) を全成分へ広げ、
/// (単位ベクトル定数 - t) * a + t * b を返す。
fn intersection(a: Vec4, b: Vec4, da: f32, db: f32, one_vector: Vec4) -> Vec4 {
    let t = da / (da - db);
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = (one_vector[i] - t) * a[i] + t * b[i];
    }
    out
}

/// ソースメッシュをワールドの三角形でクリップし、結果を出力へ追加する。
///
/// 手順: 面ごとに作業バッファと接触列を空にし、入力変換した三角形を
/// 作業バッファへ入れ、境界を定数シーム分だけ広げてワールド照会する。
/// 重ならない接触は末尾と入れ替えて除く。残った接触ごとに、その平面で
/// 作業バッファの各断片を切り、距離の絶対値が ε 以下の成分は置換定数へ
/// 丸め、交点と符号マスクから生成三角形を別バッファへ積み、断片の頂点を
/// 交点へ進める。各接触の終わりに生成分を作業バッファへ追加する。
/// 最後に作業バッファの全三角形を出力変換して出力頂点へ追加し、
/// (base, base+1, base+2, マテリアル -1) の添字を 1 件追加する。
#[allow(clippy::too_many_arguments)]
pub fn clip_mesh_against_world(
    input_transform: u64,
    source: &ClipSourceMesh,
    output_transform: u64,
    output: &mut ClipOutputMesh,
    hits: &[ClipCollisionHit],
    epsilon: f32,
    replacement: f32,
    one_vector: Vec4,
    ops: &mut dyn ClipWorldOps,
) {
    let mut original: Vec<[Vec4; 3]> = Vec::new();
    let mut generated: Vec<[Vec4; 3]> = Vec::new();
    for face_index in 0..source.triangles.len() {
        original.clear();
        let tri_idx = source.triangles[face_index];
        let mut triangle = [[0.0f32; 4]; 3];
        for (k, slot) in triangle.iter_mut().enumerate() {
            *slot = ops.transform_vertex(input_transform, source.vertices[tri_idx[k] as usize]);
        }
        original.push(triangle);
        let mut bounds = ops.points_bounds(&triangle);
        bounds[1] = [
            replacement + bounds[1][0],
            replacement + bounds[1][1],
            replacement + bounds[1][2],
            replacement + bounds[1][3],
        ];
        bounds[0] = [
            bounds[0][0] - replacement,
            bounds[0][1] - replacement,
            bounds[0][2] - replacement,
            bounds[0][3] - replacement,
        ];
        let mut contacts = ops.query_world(bounds);
        let mut hit_index = 0usize;
        while hit_index < contacts.len() {
            let hit = hits[contacts[hit_index]];
            if !ops.triangles_overlap(&triangle, &hit.points) {
                contacts.swap_remove(hit_index);
                continue;
            }
            hit_index += 1;
        }
        for &contact in &contacts {
            let hit = hits[contact];
            let plane = hit.plane;
            let plane_w = plane[3];
            let mut piece_index = 0usize;
            while piece_index < original.len() {
                let piece = original[piece_index];
                let mut distances = [
                    dot_plane(plane, piece[0], plane_w),
                    dot_plane(plane, piece[1], plane_w),
                    dot_plane(plane, piece[2], plane_w),
                ];
                let point_a = piece[0];
                let point_b = piece[1];
                let point_c = piece[2];
                for d in distances.iter_mut() {
                    if d.abs() <= epsilon {
                        *d = replacement;
                    }
                }
                let intersections = [
                    intersection(point_a, point_b, distances[0], distances[1], one_vector),
                    intersection(point_b, point_c, distances[1], distances[2], one_vector),
                    intersection(point_c, point_a, distances[2], distances[0], one_vector),
                ];
                let mut mask: i32 = 0;
                if distances[0] * distances[1] < 0.0 {
                    mask += 1;
                }
                if distances[1] * distances[2] < 0.0 {
                    mask += 2;
                }
                if distances[2] * distances[0] < 0.0 {
                    mask += 4;
                }
                let mut bit: u32 = 1;
                for edge in 0..3 {
                    if mask & (bit as i32) != 0 {
                        let ie = intersections[edge];
                        if distance(ie, point_a) <= epsilon
                            || distance(ie, point_b) <= epsilon
                            || distance(ie, point_c) <= epsilon
                            || dot_plane(plane, ie, plane_w).abs() > epsilon
                        {
                            mask &= !(bit as i32);
                        }
                    }
                    bit = (bit << 1) | (bit >> 31);
                }
                match mask {
                    1 => {
                        generated.push([intersections[0], point_c, point_a]);
                        original[piece_index][0] = intersections[0];
                    }
                    2 => {
                        generated.push([intersections[1], point_a, point_b]);
                        original[piece_index][1] = intersections[1];
                    }
                    4 => {
                        generated.push([intersections[2], point_b, point_c]);
                        original[piece_index][2] = intersections[2];
                    }
                    3 => {
                        generated.push([intersections[0], intersections[1], point_a]);
                        generated.push([intersections[1], piece[2], piece[0]]);
                        original[piece_index][0] = intersections[0];
                        original[piece_index][2] = intersections[1];
                    }
                    5 => {
                        generated.push([intersections[2], intersections[0], point_c]);
                        generated.push([intersections[0], piece[1], piece[2]]);
                        original[piece_index][1] = intersections[0];
                        original[piece_index][2] = intersections[2];
                    }
                    6 => {
                        generated.push([intersections[1], intersections[2], point_b]);
                        generated.push([intersections[2], piece[0], piece[1]]);
                        original[piece_index][0] = intersections[2];
                        original[piece_index][1] = intersections[1];
                    }
                    _ => {}
                }
                piece_index += 1;
            }
            original.extend(generated.drain(..));
        }
        for piece in &original {
            let base = output.vertices.len() as u32;
            for vertex in piece {
                let v = ops.transform_vertex(output_transform, *vertex);
                output.vertices.push(v);
            }
            output.triangles.push([base, base + 1, base + 2, 0xffff_ffff]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct IdentityOps {
        overlap: bool,
        hit_indices: Vec<usize>,
    }
    impl ClipWorldOps for IdentityOps {
        fn transform_vertex(&mut self, _: u64, v: Vec4) -> Vec4 { v }
        fn points_bounds(&mut self, points: &[Vec4; 3]) -> [Vec4; 2] {
            let mut mn = points[0];
            let mut mx = points[0];
            for p in points {
                for i in 0..4 {
                    mn[i] = mn[i].min(p[i]);
                    mx[i] = mx[i].max(p[i]);
                }
            }
            [mn, mx]
        }
        fn query_world(&mut self, _: [Vec4; 2]) -> Vec<usize> { self.hit_indices.clone() }
        fn triangles_overlap(&mut self, _: &[Vec4; 3], _: &[Vec4; 3]) -> bool { self.overlap }
    }

    fn source_one_triangle() -> ClipSourceMesh {
        ClipSourceMesh {
            vertices: vec![[0.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0]],
            triangles: vec![[0, 1, 2]],
        }
    }

    #[test]
    fn no_hits_passes_triangle_through() {
        let mut out = ClipOutputMesh::default();
        let mut ops = IdentityOps { overlap: true, hit_indices: vec![] };
        clip_mesh_against_world(0, &source_one_triangle(), 0, &mut out, &[], 0.001, 1.0, [1.0; 4], &mut ops);
        assert_eq!(out.vertices.len(), 3);
        assert_eq!(out.triangles, vec![[0, 1, 2, 0xffff_ffff]]);
    }

    #[test]
    fn non_overlapping_hit_is_removed() {
        let hits = vec![ClipCollisionHit { points: [[9.0; 4]; 3], plane: [0.0, 0.0, 1.0, 0.0] }];
        let mut out = ClipOutputMesh::default();
        let mut ops = IdentityOps { overlap: false, hit_indices: vec![0] };
        clip_mesh_against_world(0, &source_one_triangle(), 0, &mut out, &hits, 0.001, 1.0, [1.0; 4], &mut ops);
        assert_eq!(out.triangles.len(), 1);
    }

    #[test]
    fn plane_z_zero_keeps_all_on_positive_side() {
        // 平面 z=0、距離は全て 0 → 置換定数 1.0 へ丸められマスク 0、生成なし
        let hits = vec![ClipCollisionHit { points: [[0.0; 4]; 3], plane: [0.0, 0.0, 1.0, 0.0] }];
        let mut out = ClipOutputMesh::default();
        let mut ops = IdentityOps { overlap: true, hit_indices: vec![0] };
        clip_mesh_against_world(0, &source_one_triangle(), 0, &mut out, &hits, 0.001, 1.0, [1.0; 4], &mut ops);
        assert_eq!(out.triangles.len(), 1);
        assert_eq!(out.vertices.len(), 3);
    }

    #[test]
    fn dot_plane_addition_order() {
        // (z*plane_z + w) + (y*plane_y + x*plane_x)
        let d = dot_plane([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 0.0], 4.0);
        assert_eq!(d, (3.0 * 7.0 + 4.0) + (2.0 * 6.0 + 1.0 * 5.0));
    }
}
