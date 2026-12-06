//! OBB ツリーの再帰構築。

use super::b039_obb::ObbNodeState;

/// 葉ノードを作る。中心は三角形の頂点平均、形状値はゼロとする。
/// 葉構築の詳細（文脈の初期化）はシームとして残す。
fn make_leaf(
    tag: i32,
    indices: &[u16],
    vertices: &[[f32; 3]],
    triangle: u16,
) -> ObbNodeState {
    let base = (triangle as usize) * 3;
    let p0 = vertices[indices[base] as usize];
    let p1 = vertices[indices[base + 1] as usize];
    let p2 = vertices[indices[base + 2] as usize];
    let mut leaf = ObbNodeState::default();
    leaf.center = [
        (p0[0] + p1[0] + p2[0]) / 3.0,
        (p0[1] + p1[1] + p2[1]) / 3.0,
        (p0[2] + p1[2] + p2[2]) / 3.0,
    ];
    leaf.bounds_tag = tag;
    leaf.triangle_index = triangle;
    leaf
}

/// ノードを再帰的に構築する。
///
/// 三角形境界を計算し、範囲が最小数未満なら子なしで終わる。
/// 分割結果に応じて子を再帰構築し、境界が 1 三角形だけなら葉を作る。
/// 子の再帰では入力・出力の添字配列が入れ替わる（ピンポン）。
#[allow(clippy::too_many_arguments)]
pub fn build_node(
    tag: i32,
    indices: &[u16],
    vertices: &[[f32; 3]],
    weights: &[f32],
    centroids: &[[f32; 3]],
    start: i32,
    end: i32,
    tri_list: &mut [i32],
    order: &mut [i32],
    min_count: i32,
    on_bounds: &mut dyn FnMut(&ObbNodeState),
) -> ObbNodeState {
    let mut node = ObbNodeState::default();
    node.compute_triangle_bounds(
        tag, indices, vertices, weights, centroids, start, end, tri_list, on_bounds,
    );
    if end - start < min_count {
        node.child_a = None;
        node.child_b = None;
        return node;
    }
    let (mid, right) = node.partition_indices(vertices, start, end, tri_list, order);
    let split = mid;
    let next = right;
    if start < split {
        node.child_a = Some(Box::new(build_node(
            tag, indices, vertices, weights, centroids, start, split, order, tri_list,
            min_count, on_bounds,
        )));
    } else if start == split {
        node.child_a = Some(Box::new(make_leaf(
            tag,
            indices,
            vertices,
            order[start as usize] as u16,
        )));
    }
    if next < end {
        node.child_b = Some(Box::new(build_node(
            tag, indices, vertices, weights, centroids, next, end, order, tri_list,
            min_count, on_bounds,
        )));
    } else if next == end {
        node.child_b = Some(Box::new(make_leaf(
            tag,
            indices,
            vertices,
            order[end as usize] as u16,
        )));
    }
    node
}


#[cfg(test)]
mod tests {
    use super::*;

        #[test]
        fn build_small_tree_terminates() {
            // 2 三角形、最小数 10 なら子なしで終わる
            let vertices = [
                [0.0, 0.0, 0.0],
                [3.0, 0.0, 0.0],
                [0.0, 3.0, 0.0],
                [6.0, 0.0, 0.0],
                [9.0, 0.0, 0.0],
                [6.0, 3.0, 0.0],
            ];
            let indices = [0u16, 1, 2, 3, 4, 5];
            let centroids = [[1.0, 1.0, 0.0], [7.0, 1.0, 0.0]];
            let weights = [1.0, 1.0];
            let mut tri_list = [0, 1];
            let mut order = [0, 0];
            let mut on_bounds = |_: &ObbNodeState| {};
            let node = build_node(
                5,
                &indices,
                &vertices,
                &weights,
                &centroids,
                0,
                1,
                &mut tri_list,
                &mut order,
                10,
                &mut on_bounds,
            );
            assert!(node.child_a.is_none());
            assert_eq!(node.bounds_tag, 5);
        }
}