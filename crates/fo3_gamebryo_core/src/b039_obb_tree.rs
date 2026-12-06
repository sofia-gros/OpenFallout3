//! OBB ツリーの構築と走査（比較・レイ・交差）。
//!
//! ワールド境界の更新、境界の重なり判定、端末判定、葉衝突、
//! レイ交差、子テストは文脈シーム (`ObbTreeSeams`) に置き、
//! ツリー構造そのものの再帰規則をここに実装する。

use crate::b039_obb::ObbNodeState;

/// OBB ツリー走査の文脈シーム。
pub trait ObbTreeSeams {
    /// ノードのワールド境界を更新する。
    fn update_world_bounds(&mut self, node: &ObbNodeState);
    /// 2 ノードの境界が重なるか。
    fn bounds_overlap(&mut self, a: &ObbNodeState, b: &ObbNodeState) -> bool;
    /// ノードが端末（葉として扱う）か。
    fn is_terminal(&mut self, node: &ObbNodeState) -> bool;
    /// 葉同士の衝突判定を行い、衝突したら `hit` を立てる。
    fn leaf_collide(
        &mut self,
        a: &ObbNodeState,
        b: &ObbNodeState,
        arg_a: i32,
        arg_b: i32,
        arg_c: i32,
        arg_d: i32,
        hit: &mut bool,
    ) -> i32;
    /// ノードへレイが交差するか。
    fn intersect_ray(&mut self, node: &ObbNodeState, a1: i32, a2: i32) -> bool;
    /// 子ノードのテストを実行する。
    fn test_node(
        &mut self,
        node: &ObbNodeState,
        a1: i32,
        a2: i32,
        a3: i32,
        a4: i32,
        a5: i32,
        a6: i32,
    ) -> i32;
}

/// 世代 ID が変わっていたらワールド境界を更新して ID を記録する。
pub(crate) fn refresh_bounds<S: ObbTreeSeams>(node: &ObbNodeState, id: i32, seams: &mut S) {
    if id != node.bounds_id.get() {
        seams.update_world_bounds(node);
        node.bounds_id.set(id);
    }
}

/// 2 つのツリーを再帰的に比較する。
///
/// 境界が重ならなければ偽。深さが尽きたら真。
/// 片方が端末なら相手の子へ、両方とも内部なら 4 通りの子対へ再帰し、
/// いずれかが真なら真を返す（短絡評価の順序を保つ）。
#[allow(clippy::too_many_arguments)]
pub fn compare_tree_recursive<S: ObbTreeSeams>(
    this_node: &ObbNodeState,
    other: Option<&ObbNodeState>,
    depth_a: i32,
    depth_b: i32,
    id_a: i32,
    id_b: i32,
    seams: &mut S,
) -> bool {
    let other = match other {
        Some(o) => o,
        None => return false,
    };
    refresh_bounds(this_node, id_a, seams);
    refresh_bounds(other, id_b, seams);
    if !seams.bounds_overlap(this_node, other) {
        return false;
    }
    if depth_a == 0 || depth_b == 0 {
        return true;
    }
    if seams.is_terminal(this_node) {
        if seams.is_terminal(other) {
            return true;
        }
        if !other.has_children() {
            return true;
        }
        return compare_tree_recursive(
            this_node,
            other.child_a.as_deref(),
            depth_a,
            depth_b - 1,
            id_a,
            id_b,
            seams,
        ) || compare_tree_recursive(
            this_node,
            other.child_b.as_deref(),
            depth_a,
            depth_b - 1,
            id_a,
            id_b,
            seams,
        );
    }
    if seams.is_terminal(other) {
        if this_node.child_a.is_none() || this_node.child_b.is_none() {
            return true;
        }
        return compare_tree_recursive(
            this_node.child_a.as_deref().unwrap(),
            Some(other),
            depth_a - 1,
            depth_b,
            id_a,
            id_b,
            seams,
        ) || compare_tree_recursive(
            this_node.child_b.as_deref().unwrap(),
            Some(other),
            depth_a - 1,
            depth_b,
            id_a,
            id_b,
            seams,
        );
    }
    if this_node.child_a.is_none() || this_node.child_b.is_none() {
        return true;
    }
    let child_depth_a = depth_a - 1;
    let child_depth_b = depth_b - 1;
    let a0 = this_node.child_a.as_deref().unwrap();
    let a1 = this_node.child_b.as_deref().unwrap();
    compare_tree_recursive(
        a0,
        other.child_a.as_deref(),
        child_depth_a,
        child_depth_b,
        id_a,
        id_b,
        seams,
    ) || compare_tree_recursive(
        a0,
        other.child_b.as_deref(),
        child_depth_a,
        child_depth_b,
        id_a,
        id_b,
        seams,
    ) || compare_tree_recursive(
        a1,
        other.child_a.as_deref(),
        child_depth_a,
        child_depth_b,
        id_a,
        id_b,
        seams,
    ) || compare_tree_recursive(
        a1,
        other.child_b.as_deref(),
        child_depth_a,
        child_depth_b,
        id_a,
        id_b,
        seams,
    )
}

/// 子ノード群をレイでテストする。
///
/// 世代 ID の更新とレイ交差の早期棄却を行い、子 A・子 B の順に
/// テストして最初に 1 以上を返した結果を返す。なければ 0。
#[allow(clippy::too_many_arguments)]
pub fn test_children<S: ObbTreeSeams>(
    node: &ObbNodeState,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    seams: &mut S,
) -> i32 {
    refresh_bounds(node, a6, seams);
    if !seams.intersect_ray(node, a1, a2) {
        return 0;
    }
    if let Some(child) = &node.child_a {
        let result = seams.test_node(child, a1, a2, a3, a4, a5, a6);
        if result >= 1 {
            return result;
        }
    }
    if let Some(child) = &node.child_b {
        let result = seams.test_node(child, a1, a2, a3, a4, a5, a6);
        if result >= 1 {
            return result;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestSeams {
        overlap: bool,
        terminal_all: bool,
        collide_result: i32,
        ray: bool,
    }

    impl ObbTreeSeams for TestSeams {
        fn update_world_bounds(&mut self, _node: &ObbNodeState) {}
        fn bounds_overlap(&mut self, _a: &ObbNodeState, _b: &ObbNodeState) -> bool {
            self.overlap
        }
        fn is_terminal(&mut self, _node: &ObbNodeState) -> bool {
            self.terminal_all
        }
        fn leaf_collide(
            &mut self,
            _a: &ObbNodeState,
            _b: &ObbNodeState,
            _arg_a: i32,
            _arg_b: i32,
            _arg_c: i32,
            _arg_d: i32,
            hit: &mut bool,
        ) -> i32 {
            *hit = self.collide_result >= 1;
            self.collide_result
        }
        fn intersect_ray(&mut self, _node: &ObbNodeState, _a1: i32, _a2: i32) -> bool {
            self.ray
        }
        fn test_node(
            &mut self,
            _node: &ObbNodeState,
            _a1: i32,
            _a2: i32,
            _a3: i32,
            _a4: i32,
            _a5: i32,
            _a6: i32,
        ) -> i32 {
            1
        }
    }

    #[test]
    fn compare_none_other_is_false() {
        let node = ObbNodeState::default();
        let mut seams = TestSeams {
            overlap: true,
            terminal_all: true,
            collide_result: 0,
            ray: true,
        };
        assert!(!compare_tree_recursive(&node, None, 1, 1, 0, 0, &mut seams));
    }

    #[test]
    fn compare_no_overlap_is_false_and_depth_zero_is_true() {
        let a = ObbNodeState::default();
        let b = ObbNodeState::default();
        let mut seams = TestSeams {
            overlap: false,
            terminal_all: true,
            collide_result: 0,
            ray: true,
        };
        assert!(!compare_tree_recursive(&a, Some(&b), 1, 1, 0, 0, &mut seams));
        seams.overlap = true;
        assert!(compare_tree_recursive(&a, Some(&b), 0, 1, 0, 0, &mut seams));
    }


    #[test]
    fn test_children_ray_rejects() {
        let node = ObbNodeState::default();
        let mut seams = TestSeams {
            overlap: true,
            terminal_all: false,
            collide_result: 0,
            ray: false,
        };
        assert_eq!(test_children(&node, 0, 0, 0, 0, 0, 0, &mut seams), 0);
        seams.ray = true;
        let mut node2 = ObbNodeState::default();
        node2.child_a = Some(Box::new(ObbNodeState::default()));
        assert_eq!(test_children(&node2, 0, 0, 0, 0, 0, 7, &mut seams), 1);
        assert_eq!(node2.bounds_id.get(), 7);
    }

}
