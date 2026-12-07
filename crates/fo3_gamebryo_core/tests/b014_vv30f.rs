//! B014 の検証修正行に対する呼び出し順序テスト。
//!
//! 追加データ探索の親取得 2 回呼び出しと、物理ボディ生成の
//! 呼び出し列・倍精度スケーリングを確認する。

use fo3_gamebryo_core::b014_game_b::{find_extra_recursive, ExtraChain, ExtraHolder};
use fo3_gamebryo_core::b014_game_c::{create_physics_body, BodyCreateSeam, BodyInfo};

#[test]
fn find_extra_calls_parent_getter_twice() {
    use std::cell::Cell;
    struct Holder {
        parent: Option<Box<Chain>>,
        calls: Cell<usize>,
    }
    impl ExtraHolder for Holder {
        fn parent(&self) -> Option<&dyn ExtraChain> {
            self.calls.set(self.calls.get() + 1);
            self.parent.as_ref().map(|c| &**c as &dyn ExtraChain)
        }
    }
    struct Chain {
        typed: Option<usize>,
        holder: Option<Holder>,
    }
    impl ExtraChain for Chain {
        fn get_typed(&self, _id: u32) -> Option<usize> {
            self.typed
        }
        fn holder(&self) -> Option<&dyn ExtraHolder> {
            self.holder.as_ref().map(|h| h as &dyn ExtraHolder)
        }
    }
    // 親側で見つかるケース: 親取得は判定 + 取得の 2 回呼ばれる。
    let chain = Chain {
        typed: None,
        holder: Some(Holder {
            parent: Some(Box::new(Chain { typed: Some(9), holder: None })),
            calls: Cell::new(0),
        }),
    };
    assert_eq!(find_extra_recursive(&chain), Some(9));
    assert_eq!(chain.holder.as_ref().unwrap().calls.get(), 2);
    // 親が無いケース: 判定の 1 回だけで終わる。
    let chain2 = Chain {
        typed: None,
        holder: Some(Holder { parent: None, calls: Cell::new(0) }),
    };
    assert_eq!(find_extra_recursive(&chain2), None);
    assert_eq!(chain2.holder.as_ref().unwrap().calls.get(), 1);
    // 保持者が無いケース: 親取得は呼ばれない。
    let chain3 = Chain { typed: None, holder: None };
    assert_eq!(find_extra_recursive(&chain3), None);
}

#[test]
fn physics_body_call_sequence_and_scaling() {
    #[derive(Default)]
    struct Seam {
        log: Vec<String>,
    }
    impl BodyCreateSeam for Seam {
        fn retrieve_bound(&mut self) -> [f32; 3] {
            self.log.push("bound".into());
            [7.0, 0.0, -7.0]
        }
        fn has_cell(&self) -> bool { true }
        fn cell_flags(&self) -> u32 { 0 }
        fn cell_world(&mut self) -> usize { 99 }
        fn prepare_unit(&mut self, v: f32) { self.log.push(format!("prep{v}")); }
        fn set_scene_scale(&mut self, s: f32) { self.log.push(format!("scale{s}")); }
        fn update_scene(&mut self) { self.log.push("update".into()); }
        fn compute_transform(&mut self) { self.log.push("transform".into()); }
        fn position(&self) -> [f32; 3] { [7.0, 0.0, 0.0] }
        fn build_rotation(&mut self) -> [f32; 4] {
            self.log.push("rotation".into());
            [0.0, 0.0, 0.0, 1.0]
        }
        fn create_box(&mut self, half: [f32; 3], radius: f32) -> usize {
            self.log.push(format!("box{half:?}/{radius}"));
            11
        }
        fn create_aux(&mut self) -> usize { self.log.push("aux".into()); 12 }
        fn wrap_shape(&mut self, b: usize, a: usize) -> usize {
            self.log.push(format!("wrap{b}/{a}"));
            13
        }
        fn construct_body(&mut self, _info: &BodyInfo) -> usize {
            self.log.push("body".into());
            21
        }
        fn construct_collision(&mut self) -> usize { self.log.push("coll".into()); 22 }
        fn construct_extra(&mut self) -> usize { self.log.push("extra".into()); 23 }
        fn set_extra_flag2(&mut self, _e: usize) { self.log.push("flag2".into()); }
        fn attach_extra_to_scene(&mut self, _e: usize) { self.log.push("attach_extra".into()); }
        fn attach_collision_to_body(&mut self, _c: usize, _b: usize) {
            self.log.push("attach_coll".into());
        }
        fn body_scene_call(&mut self, _b: usize, arg: i32) {
            self.log.push(format!("scene_call{arg}"));
        }
        fn add_world(&mut self, _b: usize, w: usize) { self.log.push(format!("add{w}")); }
    }
    let mut seam = Seam::default();
    let info = create_physics_body(&mut seam, 55).expect("body info");
    assert_eq!(info.motion, 7);
    assert_eq!(info.filter, 0x50015);
    assert_eq!(info.shape, 13);
    // 倍精度スケーリング: 7.0 * 0.1428767293691635 = 1.000137105584...
    assert!((info.position[0] - 1.000_137_1).abs() < 1e-6);
    assert_eq!(info.position[2], 0.0);
    assert_eq!(
        seam.log,
        vec![
            "bound", "prep1", "scale1", "update", "transform",
            "box[1.0001371, 0.0, -1.0001371]/0.05", "aux", "wrap11/12",
            "rotation", "body", "coll", "extra", "flag2", "attach_extra",
            "attach_coll", "scene_call0", "add55",
        ]
    );
    // セルが無い場合も境界取得が先に呼ばれる。
    struct NoCell(Seam);
    impl BodyCreateSeam for NoCell {
        fn retrieve_bound(&mut self) -> [f32; 3] { self.0.retrieve_bound() }
        fn has_cell(&self) -> bool { false }
        fn cell_flags(&self) -> u32 { 0 }
        fn cell_world(&mut self) -> usize { 0 }
        fn prepare_unit(&mut self, _v: f32) {}
        fn set_scene_scale(&mut self, _s: f32) {}
        fn update_scene(&mut self) {}
        fn compute_transform(&mut self) {}
        fn position(&self) -> [f32; 3] { [0.0; 3] }
        fn build_rotation(&mut self) -> [f32; 4] { [0.0; 4] }
        fn create_box(&mut self, _h: [f32; 3], _r: f32) -> usize { 0 }
        fn create_aux(&mut self) -> usize { 0 }
        fn wrap_shape(&mut self, _b: usize, _a: usize) -> usize { 0 }
        fn construct_body(&mut self, _i: &BodyInfo) -> usize { 0 }
        fn construct_collision(&mut self) -> usize { 0 }
        fn construct_extra(&mut self) -> usize { 0 }
        fn set_extra_flag2(&mut self, _e: usize) {}
        fn attach_extra_to_scene(&mut self, _e: usize) {}
        fn attach_collision_to_body(&mut self, _c: usize, _b: usize) {}
        fn body_scene_call(&mut self, _b: usize, _a: i32) {}
        fn add_world(&mut self, _b: usize, _w: usize) {}
    }
    let mut seam2 = NoCell(Seam::default());
    assert!(create_physics_body(&mut seam2, 55).is_none());
    assert_eq!(seam2.0.log, vec!["bound"]);
}
