//! メッシュの穴埋め修復（バンドル B082）。

use crate::b082_mesh_geom::Vec4;
use crate::b082_mesh_solver::{BoundaryRec, HoleGridSolver};

/// 穴埋め対象の三角形。
#[derive(Clone, Copy, Debug)]
pub struct FillTriangle {
    /// 頂点添字 3 つ。
    pub vertices: [usize; 3],
    /// 辺リンク値 3 つ（符号化: (面添字 + 1) * 16 + 辺添字、0 方向は境界）。
    pub links: [usize; 3],
    /// 補助フィールド 1（新規三角形へ引き継がれる）。
    pub field_30: i32,
    /// 補助フィールド 2（新規三角形へ引き継がれる）。
    pub field_38: i32,
    /// 平面。
    pub plane: Vec4,
}

/// 穴埋め対象メッシュの状態。
#[derive(Clone, Debug, Default)]
pub struct FillState {
    /// 三角形列（削除済みは None）。
    pub triangles: Vec<Option<FillTriangle>>,
    /// 頂点列（削除済みは None）。
    pub vertices: Vec<Option<Vec4>>,
    /// 報告前に 0 へ戻されるフラグ。
    pub report_flag: u8,
}

impl FillState {
    /// 現在の三角形数。
    pub fn triangle_count(&self) -> i32 {
        self.triangles.iter().filter(|t| t.is_some()).count() as i32
    }
    /// 現在の頂点数。
    pub fn vertex_count(&self) -> i32 {
        self.vertices.iter().filter(|v| v.is_some()).count() as i32
    }
    fn vertex_pos(&self, index: usize) -> Vec4 {
        self.vertices[index].unwrap_or([0.0; 4])
    }
}

/// リンク値の符号化。
fn pack_link(face: usize, side: usize) -> usize {
    (face + 1) * 16 + side
}

/// 穴埋めの外部操作シーム。
pub trait FillHoleOps {
    /// 境界連鎖の収集（面と辺から）。
    fn collect_boundary(&mut self, face: usize, index: usize) -> Option<Vec<BoundaryRec>>;
    /// 格子点の変換。
    fn grid_transform(&mut self, p: Vec4) -> Vec4;
    /// ハル構築（頂点数が 2 以上なら平面を返す）。
    fn prepare_hull(&mut self, positions: &[Vec4]) -> Option<Vec4>;
    /// ソルバーの生成。
    fn make_solver(&mut self) -> Box<dyn HoleGridSolver>;
    /// フリップ走査。
    fn scan_flip(&mut self, solver: &mut dyn HoleGridSolver, pairs: &[(usize, usize)], boundary_vertices: &mut Vec<usize>, flag: bool);
    /// 2 辺が互いに逆向きか。
    fn reverse_edges(&mut self, a: (usize, usize), b: (usize, usize)) -> bool;
    /// 三角形の平面計算。
    fn triangle_plane(&mut self, a: Vec4, b: Vec4, c: Vec4) -> Vec4;
    /// 境界の閉鎖（閉鎖数を数える）。
    fn close_boundaries(&mut self, closed_count: &mut i32);
    /// 報告 1 件目（見出し、行 0xc62）。
    fn report_header(&mut self);
    /// 報告 2 件目（増減、行 0xc63）。
    fn report_counts(&mut self, triangle_delta: i32, vertex_delta: i32);
    /// 報告 3 件目（修復数と閉鎖数、行 0xc64）。
    fn report_repaired(&mut self, repaired: i32, closed: i32);
}

/// 未リンク辺同士の相互リンク（対向辺ペアの解消）。
fn link_unlinked_pairs(state: &mut FillState, pairs: &mut Vec<(usize, usize)>, ops: &mut dyn FillHoleOps) {
    let mut i = 0usize;
    while i < pairs.len() {
        let mut j = i + 1;
        let mut removed = false;
        while j < pairs.len() {
            let ei = pairs[i];
            let ej = pairs[j];
            if !ops.reverse_edges(ei, ej) {
                j += 1;
                continue;
            }
            if let Some(t) = state.triangles[ei.0].as_mut() {
                t.links[ei.1] = pack_link(ej.0, ej.1);
            }
            if let Some(t) = state.triangles[ej.0].as_mut() {
                t.links[ej.1] = pack_link(ei.0, ei.1);
            }
            pairs.remove(j);
            pairs.remove(i);
            removed = true;
            break;
        }
        if !removed {
            i += 1;
        }
    }
}

/// 穴埋め修復の全体手順。
///
/// 冒頭で三角形数と頂点数を保存し、8×8 の格子点を除数シームで作って
/// 変換シームへ通す。パラメータの有効フラグが立っていれば、各三角形の
/// 各辺について、リンクが境界（下位 2 ビット以外が 0）で境界連鎖が
/// 3 件以上ある箇所を修復対象とする: 境界頂点列からハルを構築し、
/// 頂点数が 2 以上なら平面を得て、格子数 + 1 回まで試行する。各試行は
/// ソルバーを作り直し、境界頂点を格子へ写してセルへ利用者添字を記録し、
/// 連鎖の 3 辺分（そのまま・(9>>..)&3・(0x12>>..)&3）のペアと制約を加え、
/// 成分数が 2 未満なら失敗、フリップ走査とリンク確認を経て、フラグが
/// 立てばソルバーのフラグ 0x10 の面から新規三角形を生成し、未リンク辺を
/// 相互リンクする。未リンクが残れば新規分を全て取り消す。失敗時は
/// 平面を格子の (試行 - 1) 番へ差し替えて再試行する（試行 0 で失敗した
/// 場合の差し替え先は正典では配列の範囲外読み取りという未定義動作の
/// ため移植対象外とし、平面を維持する）。修復できれば全体を打ち切る。
/// 最後に境界閉鎖シームを呼び、フラグを 0 に戻し、3 件の報告シームを
/// 行番号 0xc62 / 0xc63 / 0xc64 で順に呼ぶ。
pub fn fill_holes(
    state: &mut FillState,
    param_enabled: bool,
    grid_divisor: f64,
    ops: &mut dyn FillHoleOps,
) {
    let saved_triangles = state.triangle_count();
    let saved_vertices = state.vertex_count();
    let mut repaired = 0i32;
    let mut closed_count = 0i32;
    let mut grid: Vec<Vec4> = Vec::new();
    for i in 0..8 {
        let mut pt: Vec4 = [0.0; 4];
        pt[1] = (i as f64 / grid_divisor) as f32;
        for sv in 0..8 {
            pt[0] = (sv as f64 / grid_divisor) as f32;
            let transformed = ops.grid_transform(pt);
            grid.push(transformed);
        }
    }
    if param_enabled {
        let mut done = false;
        let mut node_index = 0usize;
        'nodes: while node_index < state.triangles.len() {
            let Some(node) = state.triangles[node_index] else {
                node_index += 1;
                continue;
            };
            let mut flag = false;
            for idx in 0..3 {
                if node.links[idx] & !3usize != 0 {
                    continue;
                }
                let Some(chain) = ops.collect_boundary(node_index, idx) else {
                    continue;
                };
                if chain.len() < 3 {
                    continue;
                }
                let mut boundary_vertices: Vec<usize> =
                    chain.iter().map(|e| state.triangles[e.node].map(|t| t.vertices[e.index]).unwrap_or(0)).collect();
                let positions: Vec<Vec4> = boundary_vertices.iter().map(|&v| state.vertex_pos(v)).collect();
                if let Some(mut plane) = ops.prepare_hull(&positions) {
                    for attempt in 0..(grid.len() as i32 + 1) {
                        if done {
                            break;
                        }
                        let mut solver = ops.make_solver();
                        flag = true;
                        solver.build_transform(&positions, plane, 1, 1);
                        for (i_index, &vh) in boundary_vertices.iter().enumerate() {
                            let point = solver.transform_world(state.vertex_pos(vh));
                            let low = solver.locate_point(point.x, point.y);
                            let result = solver.locate_point_checked(point.x, point.y, 1, &low, 0);
                            if result.code == 0 {
                                solver.set_cell_user_index(&result, i_index as i32);
                            } else {
                                flag = false;
                            }
                        }
                        let mut pairs: Vec<(usize, usize)> = Vec::new();
                        for (ci, entry) in chain.iter().enumerate() {
                            pairs.push((entry.node, entry.index));
                            pairs.push((entry.node, (9 >> (entry.index << 1)) & 3));
                            pairs.push((entry.node, (0x12 >> (entry.index << 1)) & 3));
                            let ecnt = entry.index;
                            let idx_a = (9 >> (ecnt << 1)) & 3;
                            let face = state.triangles[entry.node].unwrap_or(FillTriangle {
                                vertices: [0; 3], links: [0; 3], field_30: 0, field_38: 0, plane: [0.0; 4],
                            });
                            let end_point = solver.transform_world(state.vertex_pos(face.vertices[idx_a]));
                            let start_point = solver.transform_world(state.vertex_pos(face.vertices[ecnt]));
                            let out = solver.constrain_segment(start_point, end_point, 1, Some(&[ci as i32]));
                            if out != 0 {
                                flag = false;
                            }
                        }
                        if solver.component_count() < 2 {
                            flag = false;
                        }
                        solver.flip_pass();
                        ops.scan_flip(&mut *solver, &pairs, &mut boundary_vertices, flag);
                        let orientation = solver.check_links();
                        if orientation != 0 {
                            flag = false;
                        }
                        if flag {
                            let saved_count = boundary_vertices.len();
                            let mut unlinked: Vec<(usize, usize)> = Vec::new();
                            let mut new_nodes: Vec<usize> = Vec::new();
                            for sface in solver.faces() {
                                if sface.flags & 0xfff0 != 0x10 {
                                    continue;
                                }
                                let mut vtx = [
                                    boundary_vertices[sface.user_indices[0] as usize],
                                    boundary_vertices[sface.user_indices[1] as usize],
                                    boundary_vertices[sface.user_indices[2] as usize],
                                ];
                                if orientation != 0 {
                                    vtx.swap(1, 2);
                                }
                                let plane_new = ops.triangle_plane(
                                    state.vertex_pos(vtx[0]),
                                    state.vertex_pos(vtx[1]),
                                    state.vertex_pos(vtx[2]),
                                );
                                state.triangles.push(Some(FillTriangle {
                                    vertices: vtx,
                                    links: [0; 3],
                                    field_30: node.field_30,
                                    field_38: node.field_38,
                                    plane: plane_new,
                                }));
                                let new_node = state.triangles.len() - 1;
                                new_nodes.push(new_node);
                                for bi in 0..3 {
                                    let raw = sface.links_raw[bi];
                                    let key_node = (raw & !3) as usize;
                                    let key_index = (raw & 3) as usize;
                                    match solver.lookup_pair_result(key_node, key_index) {
                                        Some(eidx) => {
                                            let entry = chain[eidx as usize];
                                            if let Some(t) = state.triangles[new_node].as_mut() {
                                                t.links[bi] = pack_link(entry.node, entry.index);
                                            }
                                            if entry.node < state.triangles.len() {
                                                if let Some(t) = state.triangles[entry.node].as_mut() {
                                                    t.links[entry.index] = pack_link(new_node, bi);
                                                }
                                            }
                                        }
                                        None => unlinked.push((new_node, bi)),
                                    }
                                }
                            }
                            link_unlinked_pairs(state, &mut unlinked, ops);
                            if unlinked.is_empty() {
                                repaired += 1;
                                done = true;
                            } else {
                                flag = false;
                                for &nn in &new_nodes {
                                    state.triangles[nn] = None;
                                }
                                for ui in saved_count..boundary_vertices.len() {
                                    let vh = boundary_vertices[ui];
                                    state.vertices[vh] = None;
                                }
                                boundary_vertices.truncate(saved_count);
                            }
                        }
                        if !flag && attempt >= 1 {
                            plane = grid[(attempt - 1) as usize];
                        }
                    }
                }
                if done {
                    break 'nodes;
                }
            }
            node_index += 1;
        }
        let _ = done;
    }
    ops.close_boundaries(&mut closed_count);
    state.report_flag = 0;
    ops.report_header();
    ops.report_counts(state.triangle_count() - saved_triangles, state.vertex_count() - saved_vertices);
    ops.report_repaired(repaired, closed_count);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b082_mesh_solver::{BuildSolverFace, GridPoint, GridQuery, SolverFace};
    use std::cell::RefCell;
    use std::rc::Rc;

    struct FakeSolver {
        components: i32,
        faces: Vec<SolverFace>,
    }
    impl HoleGridSolver for FakeSolver {
        fn build_transform(&mut self, _: &[Vec4], _: Vec4, _: u8, _: u8) {}
        fn build_2d_transform(&mut self, _: Vec4, _: Vec4, _: f32, _: bool) {}
        fn transform_world(&mut self, _: Vec4) -> GridPoint { GridPoint { x: 0, y: 0 } }
        fn transform_point(&mut self, _: Vec4) -> GridPoint { GridPoint { x: 0, y: 0 } }
        fn locate_point(&mut self, _: i32, _: i32) -> GridQuery { GridQuery::default() }
        fn locate_point_checked(&mut self, _: i32, _: i32, _: i32, _: &GridQuery, _: i32) -> GridQuery { GridQuery::default() }
        fn constrain_segment(&mut self, _: GridPoint, _: GridPoint, _: i32, _: Option<&[i32]>) -> i32 { 0 }
        fn flip_pass(&mut self) {}
        fn component_count(&mut self) -> i32 { self.components }
        fn check_links(&mut self) -> i32 { 0 }
        fn set_cell_user_index(&mut self, _: &GridQuery, _: i32) {}
        fn faces(&self) -> Vec<SolverFace> { self.faces.clone() }
        fn build_faces(&self) -> Vec<BuildSolverFace> { Vec::new() }
        fn node_value(&mut self, _: usize, _: usize) -> i32 { 0 }
        fn edge_between(&mut self, _: GridPoint, _: GridPoint) -> (i32, i32) { (0, 0) }
        fn lookup_pair_result(&mut self, _: usize, _: usize) -> Option<i32> { Some(0) }
    }

    struct FakeOps {
        log: Rc<RefCell<Vec<String>>>,
        chain: Option<Vec<BoundaryRec>>,
    }
    impl FillHoleOps for FakeOps {
        fn collect_boundary(&mut self, _: usize, _: usize) -> Option<Vec<BoundaryRec>> { self.chain.clone() }
        fn grid_transform(&mut self, p: Vec4) -> Vec4 { p }
        fn prepare_hull(&mut self, positions: &[Vec4]) -> Option<Vec4> {
            if positions.len() >= 2 { Some([0.0, 0.0, 1.0, 0.0]) } else { None }
        }
        fn make_solver(&mut self) -> Box<dyn HoleGridSolver> {
            Box::new(FakeSolver {
                components: 2,
                faces: vec![SolverFace { flags: 0x10, user_indices: [0, 1, 2], links_raw: [0, 0, 0] }],
            })
        }
        fn scan_flip(&mut self, _: &mut dyn HoleGridSolver, _: &[(usize, usize)], _: &mut Vec<usize>, _: bool) {}
        fn reverse_edges(&mut self, _: (usize, usize), _: (usize, usize)) -> bool { true }
        fn triangle_plane(&mut self, _: Vec4, _: Vec4, _: Vec4) -> Vec4 { [0.0, 0.0, 1.0, 0.0] }
        fn close_boundaries(&mut self, closed: &mut i32) { *closed = 5; }
        fn report_header(&mut self) { self.log.borrow_mut().push("header".into()); }
        fn report_counts(&mut self, dt: i32, dv: i32) {
            self.log.borrow_mut().push(format!("counts {dt} {dv}"));
        }
        fn report_repaired(&mut self, r: i32, c: i32) {
            self.log.borrow_mut().push(format!("repaired {r} {c}"));
        }
    }

    #[test]
    fn fill_repairs_one_hole() {
        // 境界リンクを持つ三角形 1 枚、連鎖 3 件 → 新規三角形 1 枚で修復
        let mut state = FillState {
            triangles: vec![Some(FillTriangle {
                vertices: [0, 1, 2], links: [0, 0, 0], field_30: 11, field_38: 12, plane: [0.0; 4],
            })],
            vertices: vec![Some([0.0; 4]), Some([1.0, 0.0, 0.0, 0.0]), Some([0.0, 1.0, 0.0, 0.0])],
            report_flag: 1,
        };
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut ops = FakeOps {
            log: log.clone(),
            chain: Some(vec![
                BoundaryRec { node: 0, index: 0 },
                BoundaryRec { node: 0, index: 1 },
                BoundaryRec { node: 0, index: 2 },
            ]),
        };
        fill_holes(&mut state, true, 8.0, &mut ops);
        assert_eq!(state.triangle_count(), 2);
        let new_tri = state.triangles[1].unwrap();
        assert_eq!(new_tri.vertices, [0, 1, 2]);
        assert_eq!(new_tri.field_30, 11);
        assert_eq!(state.report_flag, 0);
        assert_eq!(*log.borrow(), vec!["header", "counts 1 0", "repaired 1 5"]);
    }

    #[test]
    fn disabled_param_skips_to_reports() {
        let mut state = FillState { report_flag: 1, ..Default::default() };
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut ops = FakeOps { log: log.clone(), chain: None };
        fill_holes(&mut state, false, 8.0, &mut ops);
        assert_eq!(*log.borrow(), vec!["header", "counts 0 0", "repaired 0 5"]);
    }
}
