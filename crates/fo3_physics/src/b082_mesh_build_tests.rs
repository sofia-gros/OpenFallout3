//! キャップ構築のテスト。
use super::*;
use crate::b082_mesh_solver::{BuildSolverFace, GridQuery, SolverFace};
use std::cell::RefCell;
use std::rc::Rc;

struct FakeSolver {
    faces: Vec<BuildSolverFace>,
}
impl HoleGridSolver for FakeSolver {
    fn build_transform(&mut self, _: &[Vec4], _: Vec4, _: u8, _: u8) {}
    fn build_2d_transform(&mut self, _: Vec4, _: Vec4, _: f32, _: bool) {}
    fn transform_world(&mut self, _: Vec4) -> GridPoint { GridPoint::default() }
    fn transform_point(&mut self, p: Vec4) -> GridPoint {
        GridPoint { x: p[0] as i32, y: p[1] as i32 }
    }
    fn locate_point(&mut self, _: i32, _: i32) -> GridQuery { GridQuery::default() }
    fn locate_point_checked(&mut self, _: i32, _: i32, _: i32, _: &GridQuery, _: i32) -> GridQuery {
        GridQuery { code: 0, node: 0, index: 0 }
    }
    fn constrain_segment(&mut self, _: GridPoint, _: GridPoint, _: i32, _: Option<&[i32]>) -> i32 { 0 }
    fn flip_pass(&mut self) {}
    fn component_count(&mut self) -> i32 { 2 }
    fn check_links(&mut self) -> i32 { 0 }
    fn set_cell_user_index(&mut self, _: &GridQuery, _: i32) {}
    fn faces(&self) -> Vec<SolverFace> { Vec::new() }
    fn build_faces(&self) -> Vec<BuildSolverFace> { self.faces.clone() }
    fn node_value(&mut self, _: usize, _: usize) -> i32 { 100 }
    fn edge_between(&mut self, _: GridPoint, _: GridPoint) -> (i32, i32) { (1, 2) }
    fn lookup_pair_result(&mut self, _: usize, _: usize) -> Option<i32> { None }
}

struct FakeOps {
    log: Rc<RefCell<Vec<String>>>,
    ready_seq: RefCell<Vec<bool>>,
}
impl BuildCapOps for FakeOps {
    fn ready(&mut self) -> bool {
        self.log.borrow_mut().push("ready".into());
        let mut seq = self.ready_seq.borrow_mut();
        if seq.len() > 1 { seq.remove(0) } else { seq[0] }
    }
    fn prepare(&mut self, _: Vec4, _: i32) -> i32 {
        self.log.borrow_mut().push("prepare".into());
        0
    }
    fn collect_boundary(&mut self, face: usize, index: usize) -> Option<Vec<BoundaryRec>> {
        Some(vec![
            BoundaryRec { node: face, index },
            BoundaryRec { node: face, index: (index + 1) % 3 },
            BoundaryRec { node: face, index: (index + 2) % 3 },
            BoundaryRec { node: face, index },
        ])
    }
    fn bind_edges(&mut self, _: BoundaryRec, _: BoundaryRec) {}
    fn project(&mut self, _: &[Vec4; 3], pos: Vec4) -> Vec4 { pos }
    fn remove_edge(&mut self, _: usize, _: usize, _: i32) {}
    fn merge_vertices(&mut self, _: usize, _: usize) {}
    fn normalize(&mut self, v: &mut Vec4) {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if len > 0.0 {
            for x in v.iter_mut() {
                *x /= len;
            }
        }
    }
    fn finish(&mut self) { self.log.borrow_mut().push("finish".into()); }
}

#[test]
fn no_faces_gives_status_3() {
    let mut faces: Vec<BuildFaceInput> = Vec::new();
    let mut solver = FakeSolver { faces: Vec::new() };
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut ops = FakeOps { log: log.clone(), ready_seq: RefCell::new(vec![true]) };
    let mut created = Vec::new();
    let status = build_caps(
        [0.0, 0.0, 1.0, 0.0], &mut faces, &|_| 0.0, &|v| [v as f32, 0.0, 0.0, 0.0],
        0.001, 1.0, [0.0; 4], [1, 2, 3, 4], &mut solver, &mut ops, &mut created,
    );
    assert_eq!(status, 3);
    assert_eq!(*log.borrow(), vec!["ready", "prepare", "finish"]);
}

#[test]
fn entry_call_order_is_ready_then_prepare() {
    let mut faces: Vec<BuildFaceInput> = Vec::new();
    let mut solver = FakeSolver { faces: Vec::new() };
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut ops = FakeOps { log: log.clone(), ready_seq: RefCell::new(vec![true]) };
    let mut created = Vec::new();
    build_caps(
        [0.0, 0.0, 1.0, 0.0], &mut faces, &|_| 0.0, &|v| [v as f32, 0.0, 0.0, 0.0],
        0.001, 1.0, [0.0; 4], [0; 4], &mut solver, &mut ops, &mut created,
    );
    let log = log.borrow();
    assert_eq!(log[0], "ready");
    assert_eq!(log[1], "prepare");
}

/// 頂点キーと辺キーを位置から一意に決めるソルバー（書き戻し追跡テスト用）。
struct CapSolver {
    faces: Vec<BuildSolverFace>,
}
impl HoleGridSolver for CapSolver {
    fn build_transform(&mut self, _: &[Vec4], _: Vec4, _: u8, _: u8) {}
    fn build_2d_transform(&mut self, _: Vec4, _: Vec4, _: f32, _: bool) {}
    fn transform_world(&mut self, _: Vec4) -> GridPoint { GridPoint::default() }
    fn transform_point(&mut self, p: Vec4) -> GridPoint {
        GridPoint { x: p[0] as i32, y: p[1] as i32 }
    }
    fn locate_point(&mut self, _: i32, _: i32) -> GridQuery { GridQuery::default() }
    fn locate_point_checked(&mut self, x: i32, y: i32, _: i32, _: &GridQuery, _: i32) -> GridQuery {
        GridQuery { code: 0, node: x as usize, index: y as usize }
    }
    fn constrain_segment(&mut self, _: GridPoint, _: GridPoint, _: i32, _: Option<&[i32]>) -> i32 { 0 }
    fn flip_pass(&mut self) {}
    fn component_count(&mut self) -> i32 { 2 }
    fn check_links(&mut self) -> i32 { 0 }
    fn set_cell_user_index(&mut self, _: &GridQuery, _: i32) {}
    fn faces(&self) -> Vec<SolverFace> { Vec::new() }
    fn build_faces(&self) -> Vec<BuildSolverFace> { self.faces.clone() }
    fn node_value(&mut self, node: usize, index: usize) -> i32 { (node * 100 + index) as i32 }
    fn edge_between(&mut self, _: GridPoint, _: GridPoint) -> (i32, i32) { (1, 2) }
    fn lookup_pair_result(&mut self, _: usize, _: usize) -> Option<i32> { None }
}

/// 長さ 4 の境界連鎖（先頭頂点を繰り返さない形）を返す操作シーム。
struct CapOps;
impl BuildCapOps for CapOps {
    fn ready(&mut self) -> bool { true }
    fn prepare(&mut self, _: Vec4, _: i32) -> i32 { 0 }
    fn collect_boundary(&mut self, face: usize, _: usize) -> Option<Vec<BoundaryRec>> {
        Some(vec![
            BoundaryRec { node: face, index: 0 },
            BoundaryRec { node: face, index: 1 },
            BoundaryRec { node: face, index: 2 },
            BoundaryRec { node: face, index: 1 },
        ])
    }
    fn bind_edges(&mut self, _: BoundaryRec, _: BoundaryRec) {}
    fn project(&mut self, _: &[Vec4; 3], pos: Vec4) -> Vec4 { pos }
    fn remove_edge(&mut self, _: usize, _: usize, _: i32) {}
    fn merge_vertices(&mut self, _: usize, _: usize) {}
    fn normalize(&mut self, v: &mut Vec4) {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if len > 0.0 {
            for x in v.iter_mut() {
                *x /= len;
            }
        }
    }
    fn finish(&mut self) {}
}

/// 両側に 1 面ずつある入力でキャップ構築を最後まで走らせる。
fn run_full_build(solver_faces: Vec<BuildSolverFace>) -> (i32, Vec<BuildFaceInput>, Vec<BuiltFace>) {
    let mut faces = vec![
        BuildFaceInput { side: 0, values: [10, 11, 12, 0, 0, 0] },
        BuildFaceInput { side: 1, values: [20, 21, 22, 0, 0, 0] },
    ];
    let mut solver = CapSolver { faces: solver_faces };
    let mut ops = CapOps;
    let mut created = Vec::new();
    let status = build_caps(
        [0.0, 0.0, 1.0, 0.0], &mut faces, &|_| 0.0,
        &|v| [v as f32, (v % 5) as f32 * 3.0, 0.0, 0.0],
        0.001, 1.0, [0.0; 4], [0; 4], &mut solver, &mut ops, &mut created,
    );
    (status, faces, created)
}

#[test]
fn status_7_follows_record_zero_writeback() {
    // 生成記録 0 の頂点 [11, 12, 10]。入力面 0 のスロット 1 へ記録 0 への
    // 書き戻しが入り、照合 (面0の頂点0 = 10 vs 記録0の頂点2 = 10) が状態 7 を出す。
    let (status, faces, created) = run_full_build(vec![BuildSolverFace {
        flags: 0x10,
        values: [1103, 1206, 1000, 3, 0, 0],
    }]);
    assert_eq!(created[0].vertices, [11, 12, 10]);
    assert_eq!(created[0].links[0], 17);
    assert_eq!(faces[0].values[4], 48);
    assert_eq!(status, 7);
}

#[test]
fn status_7_follows_later_record_writeback() {
    // 記録 0 は書き戻しを持たず、記録 1 の書き戻しが入力面 0 のスロット 1 へ入る。
    // 照合は記録 1 の頂点 [11, 12, 10] まで辿り、状態 7 を出す。
    let (status, faces, created) = run_full_build(vec![
        BuildSolverFace { flags: 0x10, values: [1000, 1103, 1206, 900, 901, 902] },
        BuildSolverFace { flags: 0x10, values: [1103, 1206, 1000, 3, 0, 0] },
    ]);
    assert_eq!(created[1].vertices, [11, 12, 10]);
    assert_eq!(created[1].links[0], 17);
    assert_eq!(faces[0].values[4], 64);
    assert_eq!(status, 7);
}

#[test]
fn writeback_followed_but_vertex_differs_gives_status_0() {
    // 書き戻しは記録 0 まで辿られるが、照合頂点が異なる (10 vs 11) ので状態 0。
    let (status, faces, created) = run_full_build(vec![BuildSolverFace {
        flags: 0x10,
        values: [1103, 1206, 1103, 3, 0, 0],
    }]);
    assert_eq!(created[0].vertices, [11, 12, 11]);
    assert_eq!(faces[0].values[4], 48);
    assert_eq!(status, 0);
}

#[test]
fn tiny_extent_gives_status_4() {
    let mut faces = vec![BuildFaceInput { side: 0, values: [0, 1, 2, 0, 0, 0] }];
    let mut solver = FakeSolver { faces: Vec::new() };
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut ops = FakeOps { log, ready_seq: RefCell::new(vec![true]) };
    let mut created = Vec::new();
    // 全頂点が同じ位置 → 広がり 0 < 閾値
    let status = build_caps(
        [0.0, 0.0, 1.0, 0.0], &mut faces, &|_| 0.0, &|_| [0.0; 4],
        0.001, 1.0, [0.0; 4], [0; 4], &mut solver, &mut ops, &mut created,
    );
    assert_eq!(status, 4);
}
