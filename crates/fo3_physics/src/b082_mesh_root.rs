//! メッシュのルート構築/解体と、角度合成して境界構築へ渡す入口（バンドル B082）。

use crate::b082_mesh_geom::Vec4;

/// ルート解体で使う外部操作のシーム。
pub trait RootMeshOps {
    /// 下位オブジェクトの処理呼び出し。
    fn sub_do(&mut self);
    /// 追加オブジェクトの解放前処理（引数 0）。
    fn release_extra(&mut self, handle: u64);
    /// サイズ付き解放。
    fn free(&mut self, handle: u64, size: u32);
    /// 隅の生成。生成した隅へのハンドルを返す。
    fn create_corner(&mut self, x: i32, y: i32, z: i32) -> u64;
    /// 面の生成。生成した面の添字を返す。
    fn create_face(&mut self, a: u64, b: u64, c: u64) -> usize;
}

/// ルート構築の対象メッシュ状態。
#[derive(Clone, Debug)]
pub struct RootMeshState {
    /// 256 要素の格子（全てハンドル値）。
    pub grid: [u64; 256],
    /// 追加オブジェクト（無ければ None）。
    pub extra: Option<u64>,
    /// 解放対象アイテム列。
    pub items: Vec<u64>,
    /// 生成済み面のリンク列（面ごと 3 つ）。
    pub face_links: Vec<[u32; 3]>,
}

impl Default for RootMeshState {
    fn default() -> Self {
        RootMeshState { grid: [0; 256], extra: None, items: Vec::new(), face_links: Vec::new() }
    }
}

/// 辺リンクの符号化（再構築側と同じ規則: (面添字 + 1) * 4 + 辺添字）。
fn encode_link(face: usize, side: usize) -> u32 {
    ((face as u32 + 1) << 2) | side as u32
}

/// メッシュの解体と、必要ならルート面の構築。
///
/// 手順: 下位オブジェクトの処理を呼び、格子の 256 要素を全て 0 にする。
/// 追加オブジェクトがあれば解放前処理（引数 0）を呼んでから
/// サイズ 0x10 で解放し、ポインタを空にする。アイテム列の各要素を
/// サイズ 0x388 で解放し、件数を 0 にする。ルート構築が指定されたら
/// 隅を (0,0,0)、(0,0x7fff,0)、(0x7fff,0,0)、(0x7fff,0x7fff,0) の順に作り、
/// 面 (v0,v2,v3) と (v0,v3,v1) を作って両面のリンクを全て 0 にし、
/// 第 1 面の辺 2 と第 2 面の辺 0 を互いに結ぶ。
pub fn root_build_teardown(state: &mut RootMeshState, build_roots: bool, ops: &mut dyn RootMeshOps) {
    ops.sub_do();
    for cell in state.grid.iter_mut() {
        *cell = 0;
    }
    if let Some(extra) = state.extra {
        ops.release_extra(extra);
        ops.free(extra, 0x10);
        state.extra = None;
    }
    let items = std::mem::take(&mut state.items);
    for item in items {
        ops.free(item, 0x388);
    }
    if build_roots {
        let v0 = ops.create_corner(0, 0, 0);
        let v1 = ops.create_corner(0, 0x7fff, 0);
        let v2 = ops.create_corner(0x7fff, 0, 0);
        let v3 = ops.create_corner(0x7fff, 0x7fff, 0);
        let t1 = ops.create_face(v0, v2, v3);
        let t2 = ops.create_face(v0, v3, v1);
        while state.face_links.len() <= t2 {
            state.face_links.push([0; 3]);
        }
        state.face_links[t1] = [0; 3];
        state.face_links[t2] = [0; 3];
        state.face_links[t1][2] = encode_link(t2, 0);
        state.face_links[t2][0] = encode_link(t1, 2);
    }
}

/// 角度から四元数を作り、表の行列へ合成して境界構築へ渡す入口。
///
/// 手順: 軸を (0, 0, 1, 0) とし、角度と軸から四元数を作るシームを呼ぶ。
/// 表シームの 4 列をそのまま作業行列へ写し、四元数合成シームを呼ぶ。
/// 変換シームで結果オブジェクトを作り、境界構築シームへ
/// (a, 結果, b, c) の順で渡す。戻り値は境界構築シームの戻り値。
pub fn compose_and_dispatch(
    a: i32,
    angle: i32,
    b: i32,
    c: i32,
    table: [Vec4; 4],
    quat_from_angle_axis: &dyn Fn(i32, Vec4) -> Vec4,
    compose_with_quaternion: &mut dyn FnMut(&mut [Vec4; 4], Vec4),
    convert: &mut dyn FnMut(&[Vec4; 4]) -> u64,
    dispatch: &mut dyn FnMut(i32, u64, i32, i32),
) {
    let axis: Vec4 = [0.0, 0.0, 1.0, 0.0];
    let q = quat_from_angle_axis(angle, axis);
    let mut t: [Vec4; 4] = table;
    compose_with_quaternion(&mut t, q);
    let u = convert(&t);
    dispatch(a, u, b, c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct FakeOps {
        log: Rc<RefCell<Vec<String>>>,
        next_handle: u64,
        next_face: usize,
    }
    impl RootMeshOps for FakeOps {
        fn sub_do(&mut self) { self.log.borrow_mut().push("sub_do".into()); }
        fn release_extra(&mut self, h: u64) { self.log.borrow_mut().push(format!("release {h}")); }
        fn free(&mut self, h: u64, size: u32) { self.log.borrow_mut().push(format!("free {h} {size:#x}")); }
        fn create_corner(&mut self, x: i32, y: i32, z: i32) -> u64 {
            self.next_handle += 1;
            self.log.borrow_mut().push(format!("corner {x} {y} {z}"));
            self.next_handle
        }
        fn create_face(&mut self, a: u64, b: u64, c: u64) -> usize {
            let f = self.next_face;
            self.next_face += 1;
            self.log.borrow_mut().push(format!("face {a} {b} {c}"));
            f
        }
    }

    #[test]
    fn teardown_order_and_root_build() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut ops = FakeOps { log: log.clone(), ..Default::default() };
        let mut state = RootMeshState { grid: [9; 256], extra: Some(77), items: vec![5, 6], face_links: Vec::new() };
        root_build_teardown(&mut state, true, &mut ops);
        assert!(state.grid.iter().all(|&g| g == 0));
        assert_eq!(state.extra, None);
        assert!(state.items.is_empty());
        let expected = vec![
            "sub_do", "release 77", "free 77 0x10", "free 5 0x388", "free 6 0x388",
            "corner 0 0 0", "corner 0 32767 0", "corner 32767 0 0", "corner 32767 32767 0",
            "face 1 3 4", "face 1 4 2",
        ];
        assert_eq!(*log.borrow(), expected);
        // 第 1 面の辺 2 と第 2 面の辺 0 が互いを指す
        assert_eq!(state.face_links[0][2], encode_link(1, 0));
        assert_eq!(state.face_links[1][0], encode_link(0, 2));
    }

    #[test]
    fn teardown_without_roots_creates_nothing() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut ops = FakeOps { log: log.clone(), ..Default::default() };
        let mut state = RootMeshState::default();
        root_build_teardown(&mut state, false, &mut ops);
        assert_eq!(*log.borrow(), vec!["sub_do"]);
        assert!(state.face_links.is_empty());
    }

    #[test]
    fn compose_uses_z_axis_and_table_order() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s2 = seen.clone();
        let table = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [5.0, 6.0, 7.0, 1.0]];
        compose_and_dispatch(
            10, 30, 20, 40, table,
            &move |angle, axis| {
                s2.borrow_mut().push(format!("quat {angle} {axis:?}"));
                [0.0, 0.0, 1.0, 0.0]
            },
            &mut |t, q| {
                seen.borrow_mut().push(format!("compose {:?} {:?}", t[3], q));
            },
            &mut |_| 99,
            &mut |a, u, b, c| {
                seen.borrow_mut().push(format!("dispatch {a} {u} {b} {c}"));
            },
        );
        let log = seen.borrow();
        assert_eq!(log[0], "quat 30 [0.0, 0.0, 1.0, 0.0]");
        assert!(log[1].starts_with("compose [5.0, 6.0, 7.0, 1.0]"));
        assert_eq!(log[2], "dispatch 10 99 20 40");
    }
}
