//! OBB ツリー同士の交差判定。

use super::b039_obb::ObbNodeState;
use super::b039_obb_tree::{refresh_bounds, ObbTreeSeams};

/// 2 つのツリーの交差判定。
///
/// 境界が重ならなければ 0。深さが尽きたら葉衝突へ進む。
/// 自分が端末なら相手の子へ（第 1 子だけ深さを減らす）、
/// 相手が端末なら自分の子へ、両方内部なら自分の子へ再帰する。
#[allow(clippy::too_many_arguments)]
pub fn intersect_trees<S: ObbTreeSeams>(
    this_node: &ObbNodeState,
    other: Option<&ObbNodeState>,
    arg_a: i32,
    arg_b: i32,
    arg_c: i32,
    arg_d: i32,
    depth_a: i32,
    depth_b: i32,
    id_a: i32,
    id_b: i32,
    hit: &mut bool,
    seams: &mut S,
) -> i32 {
    let other = match other {
        Some(o) => o,
        None => return 0,
    };
    refresh_bounds(this_node, id_a, seams);
    refresh_bounds(other, id_b, seams);
    if !seams.bounds_overlap(this_node, other) {
        return 0;
    }
    if depth_a == 0 || depth_b == 0 {
        return seams.leaf_collide(this_node, other, arg_a, arg_b, arg_c, arg_d, hit);
    }
    if seams.is_terminal(this_node) {
        if !seams.is_terminal(other) && other.has_children() {
            let b = intersect_trees(
                this_node,
                other.child_a.as_deref(),
                arg_a,
                arg_b,
                arg_c,
                arg_d,
                depth_a,
                depth_b - 1,
                id_a,
                id_b,
                hit,
                seams,
            );
            if b >= 1 {
                return b;
            }
            let b = intersect_trees(
                this_node,
                other.child_b.as_deref(),
                arg_a,
                arg_b,
                arg_c,
                arg_d,
                depth_a,
                depth_b,
                id_a,
                id_b,
                hit,
                seams,
            );
            if 1 <= b {
                return b;
            }
            return 0;
        }
        let b = seams.leaf_collide(this_node, other, arg_a, arg_b, arg_c, arg_d, hit);
        if b >= 1 {
            return b;
        }
        return 0;
    }
    if seams.is_terminal(other) {
        let child = this_node.child_a.as_deref();
        if child.is_none() || this_node.child_b.is_none() {
            return seams.leaf_collide(this_node, other, arg_a, arg_b, arg_c, arg_d, hit);
        }
        let depth_a = depth_a - 1;
        let b = intersect_trees(
            child.unwrap(),
            Some(other),
            arg_a,
            arg_b,
            arg_c,
            arg_d,
            depth_a,
            depth_b,
            id_a,
            id_b,
            hit,
            seams,
        );
        if 1 <= b {
            return b;
        }
        let b = intersect_trees(
            this_node.child_b.as_deref().unwrap(),
            Some(other),
            arg_a,
            arg_b,
            arg_c,
            arg_d,
            depth_a,
            depth_b,
            id_a,
            id_b,
            hit,
            seams,
        );
        if 1 <= b {
            return b;
        }
        return 0;
    }
    let child = this_node.child_a.as_deref();
    let depth_a = depth_a - 1;
    if child.is_none() || this_node.child_b.is_none() {
        return seams.leaf_collide(this_node, other, arg_a, arg_b, arg_c, arg_d, hit);
    }
    let b = intersect_trees(
        child.unwrap(),
        Some(other),
        arg_a,
        arg_b,
        arg_c,
        arg_d,
        depth_a,
        depth_b,
        id_a,
        id_b,
        hit,
        seams,
    );
    if b >= 1 {
        return b;
    }
    let b = intersect_trees(
        this_node.child_b.as_deref().unwrap(),
        Some(other),
        arg_a,
        arg_b,
        arg_c,
        arg_d,
        depth_a,
        depth_b,
        id_a,
        id_b,
        hit,
        seams,
    );
    if 1 <= b {
        return b;
    }
    0
}


#[cfg(test)]
mod tests {
    use super::*;

    struct TestSeams {
        overlap: bool,
        collide_result: i32,
    }

    impl ObbTreeSeams for TestSeams {
        fn update_world_bounds(&mut self, _node: &ObbNodeState) {}
        fn bounds_overlap(&mut self, _a: &ObbNodeState, _b: &ObbNodeState) -> bool {
            self.overlap
        }
        fn is_terminal(&mut self, _node: &ObbNodeState) -> bool {
            false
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
            true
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
            0
        }
    }

        #[test]
        fn intersect_depth_zero_goes_to_leaf() {
            let a = ObbNodeState::default();
            let b = ObbNodeState::default();
            let mut seams = TestSeams {
                overlap: true,
                collide_result: 1,
            };
            let mut hit = false;
            let r = intersect_trees(
                &a,
                Some(&b),
                0,
                0,
                0,
                0,
                0,
                3,
                0,
                0,
                &mut hit,
                &mut seams,
            );
            assert_eq!(r, 1);
            assert!(hit);
        }
}