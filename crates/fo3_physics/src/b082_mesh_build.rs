//! 境界キャップの構築状態判定（バンドル B082）。

use crate::b082_mesh_build_check::{link_integrity_failed, EdgeTarget};
use crate::b082_mesh_geom::{component_max, component_min, component_sub, Vec4};
use crate::b082_mesh_solver::{BoundaryRec, GridPoint, HoleGridSolver};
use std::collections::HashMap;

pub use crate::b082_mesh_build_check::{build_created_link_encode, build_link_encode};

/// キャップ構築の対象面。値の前半 3 つが頂点ハンドル、後半 3 つがリンク。
#[derive(Clone, Copy, Debug)]
pub struct BuildFaceInput {
    /// 側（0 / 1）と値 6 つ。
    pub side: i32,
    /// 値 6 つ。
    pub values: [usize; 6],
}

/// 境界記録（射影と格子点は処理中に書き込まれる）。
#[derive(Clone, Copy, Debug)]
pub struct BuildRec {
    /// 面添字と辺添字。
    pub node: usize,
    /// 辺添字。
    pub index: usize,
    /// 射影済み位置。
    pub projected: Vec4,
    /// 格子点。
    pub point: GridPoint,
}

/// 構築されたキャップ面。
#[derive(Clone, Copy, Debug)]
pub struct BuiltFace {
    /// 頂点ハンドル 3 つ。
    pub vertices: [i32; 3],
    /// 側。
    pub side: i32,
    /// 法線。
    pub normal: Vec4,
    /// リンク値 3 つ（入力面と生成記録を通じた単一リンク空間の符号化、0 は無効）。
    pub links: [i32; 3],
    /// テンプレートから引き継ぐ末尾 4 値。
    pub tail: [i32; 4],
}

/// キャップ構築の外部操作シーム（準備照会・事前処理・境界収集・結合・射影・辺除去・頂点統合・正規化・後始末）。
pub trait BuildCapOps {
    fn ready(&mut self) -> bool;
    /// 法線とフラグでの事前処理。戻り値は状態コード。
    fn prepare(&mut self, normal: Vec4, flag: i32) -> i32;
    fn collect_boundary(&mut self, face: usize, index: usize) -> Option<Vec<BoundaryRec>>;
    fn bind_edges(&mut self, a: BoundaryRec, b: BoundaryRec);
    fn project(&mut self, basis: &[Vec4; 3], pos: Vec4) -> Vec4;
    fn remove_edge(&mut self, node: usize, index: usize, zero: i32);
    fn merge_vertices(&mut self, a: usize, b: usize);
    fn normalize(&mut self, v: &mut Vec4);
    fn finish(&mut self);
}

/// 外積（xyz のみ、w は 0）。
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

/// キャップ構築の全体手順。戻り値は状態コード（0 が正常）。
///
/// 手順: まず準備照会を行い、次に事前処理を行う。そのコードが 0 で準備照会が真なら側 0、側 1 の順に処理する。
/// 各側: 境界記録を破棄し、対象面が無ければ状態 3。リンクが境界で両端頂点の重みが 0 の辺から境界連鎖を集める（重複なし）。連鎖が無ければ状態 3。
/// 長さ 3 で全て同じ面の連鎖は捨て、長さ 2 は 2 件を結合して捨てる。残れば法線から基底を作り（最大成分の軸選択、側 1 で基底を反転）、全記録を射影して最小・最大を求め、広がりの x か y が閾値シーム未満なら状態 4。
/// ソルバーへ 2 回の変換構築を行い格子点を求める。隣接格子点が一致すればその辺を除去しその側をやり直す。格子点が一致する頂点同士は統合する。
/// 各記録を照会して対応表へ入れ（状態コードが 0..=1 の範囲外なら状態 5）、区間の制約が失敗すれば状態 6。最後にソルバーのフラグ 0x10 の面から面を生成し、リンクを単一リンク空間で相互に張る。
/// 終了時は状態 0 の場合だけ面リンク整合確認（生成記録へのリンクも辿り、不整合なら状態 7）と準備照会の再確認（偽なら状態 9）を行い、常に後始末シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn build_caps(
    normal: Vec4,
    faces: &mut Vec<BuildFaceInput>,
    vertex_weight: &dyn Fn(usize) -> f32,
    vertex_position: &dyn Fn(usize) -> Vec4,
    extent_threshold: f32,
    transform_constant: f32,
    initial_vector: Vec4,
    face_template: [i32; 4],
    solver: &mut dyn HoleGridSolver,
    ops: &mut dyn BuildCapOps,
    created: &mut Vec<BuiltFace>,
) -> i32 {
    let ready = ops.ready();
    let mut status = ops.prepare(normal, 1);
    let mut missing_boundary = false;
    if status == 0 && ready {
        let mut rings: Vec<Vec<BuildRec>> = Vec::new();
        let mut side = 0i32;
        'sides: while side < 2 {
            rings.clear();
            if faces.is_empty() {
                status = 3;
                missing_boundary = true;
                break 'sides;
            }
            for fi in 0..faces.len() {
                if faces[fi].side != side {
                    continue;
                }
                for basis in 0..3 {
                    if faces[fi].values[basis + 3] & !3usize != 0 {
                        continue;
                    }
                    if vertex_weight(faces[fi].values[basis]) != 0.0 {
                        continue;
                    }
                    let p_form = (9 >> (basis << 1)) & 3;
                    if vertex_weight(faces[fi].values[p_form]) != 0.0 {
                        continue;
                    }
                    let already = rings
                        .iter()
                        .any(|ring| ring.iter().any(|r| r.node == fi && r.index == basis));
                    if already {
                        continue;
                    }
                    if let Some(recs) = ops.collect_boundary(fi, basis) {
                        rings.push(
                            recs.into_iter()
                                .map(|r| BuildRec {
                                    node: r.node,
                                    index: r.index,
                                    projected: [0.0; 4],
                                    point: GridPoint::default(),
                                })
                                .collect(),
                        );
                    }
                }
            }
            if rings.is_empty() {
                status = 3;
                missing_boundary = true;
                break 'sides;
            }
            let mut ci = 0usize;
            while ci < rings.len() {
                match rings[ci].len() {
                    3 => {
                        let (a, b, c) = (rings[ci][0].node, rings[ci][1].node, rings[ci][2].node);
                        if a == b && a == c {
                            rings.swap_remove(ci);
                            continue;
                        }
                        ci += 1;
                    }
                    2 => {
                        let a = BoundaryRec { node: rings[ci][0].node, index: rings[ci][0].index };
                        let b = BoundaryRec { node: rings[ci][1].node, index: rings[ci][1].index };
                        ops.bind_edges(a, b);
                        rings.swap_remove(ci);
                    }
                    _ => ci += 1,
                }
            }
            if !rings.is_empty() {
                let mut extent = normal[0].abs();
                let absolute_y = normal[1].abs();
                let absolute_z = normal[2].abs();
                let mut i_axis: i64 = 0;
                let mut zz: i64 = 1 + i_axis;
                let mut rec_a: i64 = i_axis + 2;
                if absolute_y < extent {
                    zz = 0;
                    i_axis = rec_a - 1;
                    extent = absolute_y;
                }
                if absolute_z < extent {
                    rec_a = i_axis;
                }
                let mut z: Vec4 = [0.0; 4];
                z[zz as usize] = normal[rec_a as usize];
                z[rec_a as usize] = -normal[zz as usize];
                ops.normalize(&mut z);
                let mut c = cross(normal, z);
                ops.normalize(&mut c);
                let mut vmin = cross(z, c);
                ops.normalize(&mut vmin);
                if side != 0 {
                    z = [-z[0], -z[1], -z[2], -z[3]];
                }
                let basis: [Vec4; 3] = [
                    [z[0], c[0], vmin[0], 0.0],
                    [z[1], c[1], vmin[1], 0.0],
                    [z[2], c[2], vmin[2], 0.0],
                ];
                let mut lo = initial_vector;
                let mut hi = initial_vector;
                for (ri, ring) in rings.iter_mut().enumerate() {
                    for (pi, rec) in ring.iter_mut().enumerate() {
                        let pos = vertex_position(faces[rec.node].values[rec.index]);
                        rec.projected = ops.project(&basis, pos);
                        if ri == 0 && pi == 0 {
                            lo = rec.projected;
                            hi = rec.projected;
                        } else {
                            lo = component_min(lo, rec.projected);
                            hi = component_max(hi, rec.projected);
                        }
                    }
                }
                let ext = component_sub(hi, lo);
                if ext[0] < extent_threshold || ext[1] < extent_threshold {
                    status = 4;
                    break 'sides;
                }
                solver.build_2d_transform(
                    [-1.0, -1.0, 0.0, 0.0],
                    [transform_constant, transform_constant, 0.0, 0.0],
                    0.0,
                    true,
                );
                solver.build_2d_transform(lo, hi, 0.0, true);
                for ring in rings.iter_mut() {
                    for rec in ring.iter_mut() {
                        rec.point = solver.transform_point(rec.projected);
                    }
                }
                let mut restart = false;
                'dup: for ring in rings.iter() {
                    let count = ring.len();
                    if count == 0 {
                        continue;
                    }
                    for pi in 0..count {
                        let p = ring[pi].point;
                        let s = ring[(pi + 1) % count].point;
                        if p.x == s.x && p.y == s.y {
                            ops.remove_edge(ring[pi].node, ring[pi].index, 0);
                            restart = true;
                            break 'dup;
                        }
                    }
                }
                if restart {
                    continue 'sides;
                }
                for ri in 0..rings.len() {
                    for pi in 0..rings[ri].len() {
                        for rj in 0..rings.len() {
                            for pj in 0..rings[rj].len() {
                                if ri == rj && pi == pj {
                                    continue;
                                }
                                let o = rings[ri][pi];
                                let s = rings[rj][pj];
                                if o.point.x != s.point.x || o.point.y != s.point.y {
                                    continue;
                                }
                                let va = faces[o.node].values[o.index];
                                let q = faces[s.node].values[s.index];
                                if va == q {
                                    continue;
                                }
                                ops.merge_vertices(va, q);
                            }
                        }
                    }
                }
                let mut map_a: HashMap<i32, (usize, usize)> = HashMap::new();
                let mut failed: Option<i32> = None;
                'insert: for ring in rings.iter() {
                    for rec in ring.iter() {
                        let low = solver.locate_point(rec.point.x, rec.point.y);
                        let pt = solver.locate_point_checked(rec.point.x, rec.point.y, 1, &low, 0);
                        if pt.code < 0 || pt.code > 1 {
                            failed = Some(5);
                            break 'insert;
                        }
                        let tmp = solver.node_value(pt.node, pt.index);
                        map_a.insert(tmp, (rec.node, rec.index));
                    }
                }
                if let Some(code) = failed {
                    status = code;
                    break 'sides;
                }
                'seg: for ring in rings.iter() {
                    let count = ring.len();
                    if count == 0 {
                        continue;
                    }
                    for pi in 0..count {
                        let cur = ring[pi].point;
                        let nxt = ring[(pi + 1) % count].point;
                        if solver.constrain_segment(cur, nxt, 1, None) != 0 {
                            failed = Some(6);
                            break 'seg;
                        }
                    }
                }
                if let Some(code) = failed {
                    status = code;
                    break 'sides;
                }
                solver.component_count();
                let mut edge_records: HashMap<i32, EdgeTarget> = HashMap::new();
                for ring in rings.iter() {
                    let count = ring.len();
                    if count == 0 {
                        continue;
                    }
                    for pi in 0..count {
                        let rec = &ring[pi];
                        let nxt = ring[(pi + 1) % count].point;
                        let (k1, k2) = solver.edge_between(rec.point, nxt);
                        edge_records.insert(k1 + k2, EdgeTarget::InputFace(rec.node, rec.index));
                    }
                }
                let mut s = normal;
                if side == 0 {
                    s = [-s[0], -s[1], -s[2], -s[3]];
                }
                for (fidx, sface) in solver.build_faces().into_iter().enumerate() {
                    if sface.flags & 0x10 == 0 {
                        continue;
                    }
                    let mut new_face = BuiltFace {
                        vertices: [0; 3],
                        side,
                        normal: s,
                        links: [0; 3],
                        tail: face_template,
                    };
                    for k in 0..3 {
                        if let Some(&(n, ix)) = map_a.get(&sface.values[k]) {
                            new_face.vertices[k] = faces[n].values[ix] as i32;
                        }
                    }
                    let record_id = created.len();
                    created.push(new_face);
                    for mn in 0..3 {
                        let packed = sface.values[3 + mn];
                        let back = build_created_link_encode(faces.len(), record_id, mn);
                        match edge_records.remove(&packed) {
                            Some(EdgeTarget::InputFace(tn, ti)) => {
                                created[record_id].links[mn] = build_link_encode(tn, ti) as i32;
                                faces[tn].values[3 + ti] = back;
                            }
                            Some(EdgeTarget::CreatedFace(tr, ti)) => {
                                created[record_id].links[mn] =
                                    build_created_link_encode(faces.len(), tr, ti) as i32;
                                created[tr].links[ti] = back as i32;
                            }
                            None => {
                                edge_records.insert(
                                    (fidx * 64 + mn) as i32,
                                    EdgeTarget::CreatedFace(record_id, mn),
                                );
                                created[record_id].links[mn] = 0;
                            }
                        }
                    }
                }
            }
            side += 1;
        }
    }
    if !missing_boundary && status == 0 {
        if link_integrity_failed(faces, created) {
            status = 7;
        }
        if status == 0 && ready && !ops.ready() {
            status = 9;
        }
    }
    ops.finish();
    status
}

#[cfg(test)]
#[path = "b082_mesh_build_tests.rs"]
mod tests;
