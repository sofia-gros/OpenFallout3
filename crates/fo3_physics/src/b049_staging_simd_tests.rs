use super::*;

#[test]
fn triple_shape_assignments() {
    let s = construct_triple_vec_shape([3.0; 4], [1.0; 4], [2.0; 4], 0.5, 0.6, 0.7, 9);
    assert_eq!(s.base_type, 5);
    assert_eq!(s.a, [1.0; 4]);
    assert_eq!(s.c, [3.0; 4]);
    assert_eq!(s.i9c, 9);
}

#[test]
fn bounds_shape_identity() {
    let s = construct_bounds_shape([0.0; 4], [1.0; 4]);
    assert_eq!(s.rotation[0], [1.0, 0.0, 0.0, 0.0]);
    assert_eq!(s.user_type, 3);
    assert_eq!(s.ref_count, 1);
}

#[test]
fn scale_matrix_uses_lane0() {
    let mut matrix = [[1.0, 2.0, 3.0, 4.0]; 4];
    scale_matrix_rows(&[2.0, 99.0, 99.0, 99.0], &mut matrix);
    assert_eq!(matrix[3], [2.0, 4.0, 6.0, 8.0]);
}

#[test]
fn locked_axes_zero_selected() {
    let mut motion = MotionVelocities { translational: [[1.0; 4]; 3], angular: [[2.0; 4]; 3] };
    zero_locked_axis_velocities(0b0001_0000, &mut motion);
    assert_eq!(motion.translational[2], ZERO4);
    assert_eq!(motion.translational[0], [1.0; 4]);
    zero_locked_axis_velocities(0, &mut motion);
    assert_eq!(motion.angular[0], [2.0; 4]);
}

#[test]
fn rotate_by_rows_order() {
    let rows = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
    assert_eq!(rotate_by_rows(&[2.0, 3.0, 4.0, 9.0], &rows), [2.0, 3.0, 4.0, 0.0]);
}

#[test]
fn accumulate_rotated_abs_masks() {
    let mut fields = [[0.0; 4]; 20];
    fields[16] = [1.0, 0.0, 0.0, 0.0];
    fields[17] = [0.0, 1.0, 0.0, 0.0];
    fields[18] = [0.0, 0.0, 1.0, 0.0];
    fields[6][3] = -2.0;
    fields[14][3] = 1.0;
    let mut out_a = [[0.0; 4]; 2];
    let mut out_b = [[0.0; 4]; 2];
    accumulate_rotated(&fields, &[1.0, 1.0, 1.0, 0.0], &mut out_a, &mut out_b);
    assert_eq!(out_a[0], [2.0, 2.0, 2.0, 0.0]);
    assert_eq!(out_b[0], [1.0, 1.0, 1.0, 0.0]);
}

#[test]
fn tree_leaf_and_empty() {
    let masks = [[0.0; 4]; 8];
    let mut entries = Vec::new();
    let mut dst = [[0.0; 4]; 4];
    let mut counter = 0;
    let mut collected = 0;
    let node = TreeNode { points: vec![[5.0; 4]], start: 0, end: 1, out_index: 0, writer: 0, mask: ZERO4, plane_shorts: [0; 8] };
    let depth = build_tree_recursive(&node, &mut entries, &mut dst, &mut counter, &mut collected, &mut |_| 0, &mut |_| None, &masks);
    assert_eq!(depth, 1);
    assert_eq!(dst[0], [5.0; 4]);
}
