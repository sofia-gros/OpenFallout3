//! 転送メソッド群のモデル (続き)。
//!
//! 検索して消費する型、位置の差し替え、速度転送、
//! ベクトル構築、行列分解などの複合転送を集める。

/// 検索と消費のシーム。
pub trait FindConsumeSeams {
    fn find(&mut self, key: i32) -> u32;
    fn consume_found(&mut self, item: u32);
}

/// キーで検索し、結果を消費シームへ渡す。
pub fn find_then_consume<S: FindConsumeSeams>(s: &mut S, key: i32) {
    let item = s.find(key);
    s.consume_found(item);
}

/// 位置を持ち、Z だけ差し替えて適用する所有者。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionOwner {
    pub position: [f32; 3],
}

/// 位置適用のシーム。
pub trait ApplyPositionSeam {
    fn apply_position(&mut self, value: [f32; 3]);
}

impl PositionOwner {
    /// 現在位置を複写し、Z だけ引数へ差し替えて適用する。
    pub fn set_z_and_apply<S: ApplyPositionSeam>(&self, s: &mut S, z: f32) {
        let mut value = self.position;
        value[2] = z;
        s.apply_position(value);
    }
}

/// 速度転送のシーム。
pub trait VelocitySeams {
    fn global_init(&mut self);
    fn slot40(&mut self, velocity: [f32; 3]);
    fn slot44(&mut self, velocity: [f32; 3]);
}

/// 大域初期化の後にスロット 40 へ速度を渡す。
pub fn velocity_to_slot40<S: VelocitySeams>(s: &mut S, v: [f32; 3]) {
    s.global_init();
    s.slot40(v);
}

/// 大域初期化の後にスロット 44 へ速度を渡す。
pub fn velocity_to_slot44<S: VelocitySeams>(s: &mut S, v: [f32; 3]) {
    s.global_init();
    s.slot44(v);
}

/// 入力からベクトルを構築して渡すシーム。
pub trait VectorBuildSeams {
    fn build_vector(&mut self, source: u32) -> [f32; 3];
    fn slot_d4(&mut self, vector: [f32; 3]);
}

/// 元データからベクトルを構築し、スロット d4 へ渡す。
pub fn build_and_send<S: VectorBuildSeams>(s: &mut S, source: u32) {
    let vector = s.build_vector(source);
    s.slot_d4(vector);
}

/// 行列分解のシーム。成分は所有者の三フィールドへ書き込まれる。
pub trait DecomposeSeam {
    fn decompose(&mut self, matrix: [f32; 9], x: &mut f32, y: &mut f32, z: &mut f32);
}

/// 行列を受け取り三成分へ分解する所有者。
#[derive(Debug, Clone, PartialEq)]
pub struct DecomposeOwner {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl DecomposeOwner {
    /// 渡された行列を分解シームへ渡し、成分を受け取る。
    pub fn apply_matrix<S: DecomposeSeam>(&mut self, s: &mut S, matrix: [f32; 9]) {
        s.decompose(matrix, &mut self.x, &mut self.y, &mut self.z);
    }
}

/// 参照取得と消費のシーム。
pub trait RefConsumeSeams {
    fn ref_of(&mut self, obj: u32) -> u32;
    fn consume_ref(&mut self, reference: u32);
}

/// 対象の参照を取り、消費シームへ渡す。
pub fn ref_then_consume<S: RefConsumeSeams>(s: &mut S, obj: u32) {
    let reference = s.ref_of(obj);
    s.consume_ref(reference);
}

/// 子へ値を設定するシーム。
pub trait ChildSetSeam {
    fn child_set_value(&mut self, value: f32);
}

/// 子が存在するときだけ値を設定する。
pub fn set_child_if_present<S: ChildSetSeam>(s: &mut S, has_child: bool, value: f32) {
    if has_child {
        s.child_set_value(value);
    }
}

/// 空の本体。呼び出しも代入も行わない。
pub fn empty_body() {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell_b131_forward::*;

    #[derive(Default)]
    struct Rec {
        log: Vec<String>,
    }
    impl SingleSlotSeams for Rec {
        fn child_slot40(&mut self) { self.log.push("c40".into()); }
        fn child_slot_b0(&mut self) { self.log.push("cb0".into()); }
        fn child_slot42(&mut self) { self.log.push("c42".into()); }
        fn self_slot122(&mut self) { self.log.push("s122".into()); }
        fn self_slot108(&mut self, a: i32) { self.log.push(format!("s108:{a}")); }
        fn self_slot39(&mut self, a: i32) { self.log.push(format!("s39:{a}")); }
        fn sub_store_zero(&mut self) { self.log.push("sub0".into()); }
        fn partner_accept_self(&mut self, id: u32) { self.log.push(format!("acc:{id}")); }
    }

    #[test]
    fn single_forwards() {
        let mut r = Rec::default();
        forward_child_slot40(&mut r);
        forward_child_slot_b0(&mut r);
        forward_child_slot42(&mut r);
        forward_self_slot122(&mut r);
        forward_self_slot108(&mut r, 7);
        forward_self_slot39(&mut r, -3);
        forward_sub_store_zero(&mut r);
        forward_partner_accept(&mut r, 11);
        assert_eq!(r.log, vec!["c40", "cb0", "c42", "s122", "s108:7", "s39:-3", "sub0", "acc:11"]);
    }

    impl TripleSlotSeams for Rec {
        fn slot_c4(&mut self, a: i32) { self.log.push(format!("c4:{a}")); }
        fn slot_c8(&mut self, a: i32) { self.log.push(format!("c8:{a}")); }
        fn slot_1cc(&mut self, a: i32, b: i32) { self.log.push(format!("1cc:{a},{b}")); }
    }

    #[test]
    fn triple_order() {
        let mut r = Rec::default();
        triple_slot_reset(&mut r);
        assert_eq!(r.log, vec!["c4:1", "c8:1", "1cc:0,0"]);
    }

    impl ListFlagSeams for Rec {
        fn list_append_a(&mut self, v: u32) { self.log.push(format!("la:{v}")); }
        fn list_append_b(&mut self, v: u32) { self.log.push(format!("lb:{v}")); }
        fn part_set(&mut self, v: i32) { self.log.push(format!("ps:{v}")); }
        fn notify_flag(&mut self, f: u32) { self.log.push(format!("nf:{f:x}")); }
    }

    #[test]
    fn list_flag_order() {
        let mut r = Rec::default();
        list_a_then_flag(&mut r, 5);
        list_b_then_flag(&mut r, 6);
        part_set_then_flag(&mut r, 7);
        assert_eq!(r.log, vec!["la:5", "nf:80000000", "lb:6", "nf:80000000", "ps:7", "nf:80000000"]);
    }

    struct NotifyRec {
        seen_value: f32,
    }
    impl NotifySeam for NotifyRec {
        fn notify_slot48(&mut self, arg: i32) {
            assert_eq!(arg, 2);
            self.seen_value = 99.0;
        }
    }

    #[test]
    fn assign_then_notify() {
        let mut owner = ValueNotifyOwner { value: 0.0 };
        let mut n = NotifyRec { seen_value: 0.0 };
        owner.assign_and_notify(&mut n, 3.25);
        assert_eq!(owner.value, 3.25);
        assert_eq!(n.seen_value, 99.0);
    }

    impl StorageSeam for Rec {
        fn store_a(&mut self, item: u32, owner: u32) { self.log.push(format!("sa:{item},{owner}")); }
        fn store_b(&mut self, item: u32, owner: u32) { self.log.push(format!("sb:{item},{owner}")); }
    }
    impl PairCallSeam for Rec {
        fn pair_call(&mut self, f: u32, s2: u32, t: i32) { self.log.push(format!("pair:{f},{s2},{t}")); }
    }
    impl FactorySeam for Rec {
        fn create_node(&mut self) -> u32 { 77 }
    }

    #[test]
    fn storage_pair_factory() {
        let mut r = Rec::default();
        assert_eq!(store_a_and_return(&mut r, 10, 20), 10);
        assert_eq!(store_b_and_return(&mut r, 11, 21), 11);
        pair_forward(&mut r, 1, 2);
        assert_eq!(create_node_forward(&mut r), 77);
        assert_eq!(r.log, vec!["sa:10,20", "sb:11,21", "pair:1,2,1"]);
        assert_eq!(TypedRecord::new().base_tag, 0x1d);
    }

    impl CounterCtorSeams for Rec {
        fn init_from_source_a(&mut self, src: u32) { self.log.push(format!("ia:{src}")); }
        fn init_from_source_b(&mut self, src: u32) { self.log.push(format!("ib:{src}")); }
        fn increment_counter_a(&mut self) { self.log.push("ca".into()); }
        fn increment_counter_b(&mut self) { self.log.push("cb".into()); }
    }

    #[test]
    fn counter_ctors() {
        let mut r = Rec::default();
        construct_a(&mut r, 4);
        let rec_b = CounterRecordB::new(&mut r, 5);
        assert_eq!(rec_b.flag, 0);
        assert_eq!(r.log, vec!["ia:4", "ca", "ib:5", "cb"]);
    }

    impl FindConsumeSeams for Rec {
        fn find(&mut self, key: i32) -> u32 { self.log.push(format!("find:{key}")); 100 + key as u32 }
        fn consume_found(&mut self, item: u32) { self.log.push(format!("use:{item}")); }
    }
    impl ApplyPositionSeam for Rec {
        fn apply_position(&mut self, v: [f32; 3]) { self.log.push(format!("pos:{},{},{}", v[0], v[1], v[2])); }
    }
    impl VelocitySeams for Rec {
        fn global_init(&mut self) { self.log.push("gi".into()); }
        fn slot40(&mut self, _v: [f32; 3]) { self.log.push("v40".into()); }
        fn slot44(&mut self, _v: [f32; 3]) { self.log.push("v44".into()); }
    }
    impl VectorBuildSeams for Rec {
        fn build_vector(&mut self, src: u32) -> [f32; 3] { [src as f32, 0.0, 0.0] }
        fn slot_d4(&mut self, v: [f32; 3]) { self.log.push(format!("d4:{}", v[0])); }
    }
    impl RefConsumeSeams for Rec {
        fn ref_of(&mut self, obj: u32) -> u32 { obj + 1 }
        fn consume_ref(&mut self, reference: u32) { self.log.push(format!("cr:{reference}")); }
    }
    impl ChildSetSeam for Rec {
        fn child_set_value(&mut self, v: f32) { self.log.push(format!("csv:{v}")); }
    }

    #[test]
    fn composite_forwards() {
        let mut r = Rec::default();
        find_then_consume(&mut r, 3);
        let owner = PositionOwner { position: [1.0, 2.0, 3.0] };
        owner.set_z_and_apply(&mut r, 9.0);
        velocity_to_slot40(&mut r, [0.0; 3]);
        velocity_to_slot44(&mut r, [0.0; 3]);
        build_and_send(&mut r, 8);
        ref_then_consume(&mut r, 20);
        set_child_if_present(&mut r, false, 1.0);
        set_child_if_present(&mut r, true, 1.5);
        assert_eq!(
            r.log,
            vec!["find:3", "use:103", "pos:1,2,9", "gi", "v40", "gi", "v44", "d4:8", "cr:21", "csv:1.5"]
        );
    }

    struct Dec;
    impl DecomposeSeam for Dec {
        fn decompose(&mut self, _m: [f32; 9], x: &mut f32, y: &mut f32, z: &mut f32) {
            *x = 1.0;
            *y = 2.0;
            *z = 3.0;
        }
    }

    #[test]
    fn decompose_and_empty() {
        let mut owner = DecomposeOwner { x: 0.0, y: 0.0, z: 0.0 };
        owner.apply_matrix(&mut Dec, [0.0; 9]);
        assert_eq!((owner.x, owner.y, owner.z), (1.0, 2.0, 3.0));
        empty_body();
    }
}
