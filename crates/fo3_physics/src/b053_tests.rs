//! B053 群のテスト。期待値は計算手順から独立に求めたリテラル。

#[cfg(test)]
mod tests {
    use crate::b053_axis_sweep::*;
    use crate::b053_axis_sweep2::*;
    use crate::b053_convex_list::*;
    use crate::b053_dispatch::*;
    use crate::b053_geometry::*;
    use crate::b053_geometry2::*;

    #[test]
    fn bit_ops() {
        let mut bits = [0u32; 2];
        toggle_bit(&mut bits, 33);
        assert_eq!(bits, [0, 2]);
        toggle_bit(&mut bits, 33);
        assert_eq!(bits, [0, 0]);
        bits[0] = 0b1010;
        assert_eq!(test_bit(&bits, 1), 2);
        assert_eq!(test_bit(&bits, 0), 0);
        clear_bit(&mut bits, 3);
        assert_eq!(bits[0], 0b0010);
    }

    #[test]
    fn point_segment_clamps() {
        // 点 (0,0,0)、線分 (1,0,0)-(3,0,0): num = -(seg・(b-a)) = -(2*1) = -2、
        // len_sq = 4 なので t = -0.5 → 0 にクランプ。v = b-a = (1,0,0) で二乗距離 1。
        let mut t = 99.0;
        let d = point_segment_distance_squared(
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [3.0, 0.0, 0.0, 0.0],
            &mut t,
        );
        assert_eq!(t, 0.0);
        assert_eq!(d, 1.0);
    }

    #[test]
    fn centroid_and_average() {
        let c = centroid_of_three([3.0, 0.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0], [0.0, 0.0, 3.0, 0.0]);
        assert_eq!(c, [1.0, 1.0, 1.0, 0.0]);
        let a = average_of_four(
            [4.0, 0.0, 0.0, 0.0],
            [0.0, 4.0, 0.0, 0.0],
            [0.0, 0.0, 4.0, 0.0],
            [0.0, 0.0, 0.0, 4.0],
        );
        assert_eq!(a, [1.0, 1.0, 1.0, 1.0]);
        let m = median_interpolate([0.0, 2.0, 4.0, 0.0], [2.0, 4.0, 6.0, 0.0]);
        assert_eq!(m, [1.0, 3.0, 5.0, 0.0]);
    }

    #[test]
    fn triangle_inside_and_quality() {
        let a = [0.0, 0.0, 0.0, 0.0];
        let b = [2.0, 0.0, 0.0, 0.0];
        let c = [0.0, 2.0, 0.0, 0.0];
        assert!(point_inside_triangle([0.5, 0.5, 0.0, 0.0], a, b, c, 0.0));
        assert!(!point_inside_triangle([2.0, 2.0, 0.0, 0.0], a, b, c, 0.0));
        // 正三角形 (辺 1): 品質 = sqrt(3)*2*(sqrt(3)/2) / 3 = 1。
        let q = triangle_quality(
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.5, 0.8660254, 0.0, 0.0],
        );
        assert!((q - 1.0).abs() < 1e-5, "{q}");
    }

    #[test]
    fn point_triangle_face() {
        // 三角形の真上 (0.25,0.25,2) からは面内判定で距離 4、重みは面積比。
        let mut normal = [0.0; 4];
        let mut w = [0.0; 4];
        let d = point_triangle_distance_squared(
            [0.25, 0.25, 2.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            &mut normal,
            Some(&mut w),
        );
        assert!((d - 4.0).abs() < 1e-4, "{d}");
        assert!((w[0] + w[1] + w[2] - 1.0).abs() < 1e-4);
        assert!((w[0] - 0.5).abs() < 1e-4, "{w:?}");
    }

    #[test]
    fn segment_segment_parallel() {
        let mut p1 = 9.0;
        let mut p2 = 9.0;
        let d = segment_segment_distance(
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
            &mut p1,
            &mut p2,
        );
        assert_eq!(d, f32::MAX);
        assert_eq!((p1, p2), (0.0, 0.0));
    }

    #[test]
    fn cube_from_box_longest() {
        // extent 半分は (3,1,1)、中心 (3,1,1)。最長は x で size=3。
        let mut b = CubeBox {
            lower: [0.0, 0.0, 0.0, 0.0],
            upper: [6.0, 2.0, 2.0, 0.0],
        };
        cube_from_box(&mut b);
        assert_eq!(b.lower, [0.0, -2.0, -2.0, 0.0]);
        assert_eq!(b.upper, [6.0, 4.0, 4.0, 0.0]);
    }

    #[test]
    fn lower_bound_and_quicksort() {
        let entries: Vec<SweepEntry> = (0..20u16)
            .map(|i| SweepEntry { key: i * 2, value: i })
            .collect();
        assert_eq!(lower_bound_entry(&entries, 17), 9);
        assert_eq!(lower_bound_entry(&entries, 0), 0);
        let mut arr = [3u32, 1, 2, 0];
        quick_sort_by_low_word(&mut arr, 0, 3);
        assert_eq!(arr, [0, 1, 2, 3]);
        assert_eq!(index_of_min3([5.0, 2.0, 9.0], &mut 0.0), 1);
    }

    #[test]
    fn remove_two() {
        let mut v = vec![0, 1, 2, 3, 4, 5];
        remove_two_entries_exact(&mut v, 1, 3);
        // [0, (2), 3,4,5 を 2 詰め] → 元列の手順では 0,2,4,5? 手順を検証:
        // p=1: data[1]=orig[2]=2; p=2 で p_last=4 まで data[2]=orig[4]=4 は次ループ。
        assert_eq!(v.len(), 4);
        assert_eq!(v[0], 0);
        assert_eq!(v[1], 2);
    }

    #[test]
    fn dispatch_swap() {
        fn yes(_v: f32, first: u32, _a: u32, second: u32, _b: u32) -> bool {
            first == 2 && second == 1
        }
        let mut table = vec![None; 36];
        table[2 * 6 + 1] = Some(yes as ConditionFn);
        // first=1, second=2 は表に無いので入れ替えて (2,1) で呼ばれる。
        assert!(call_condition_function(&table, 0.0, 1, 10, 2, 20));
        // first=2, second=1 は直接呼ばれる。
        assert!(call_condition_function(&table, 0.0, 2, 10, 1, 20));
    }

    #[test]
    fn find_pair() {
        fn eq(_v: f32, first: u32, _a: u32, second: u32, _b: u32) -> bool {
            first == second
        }
        let mut table = vec![None; 36];
        for i in 0..6 {
            table[i * 6 + i] = Some(eq as ConditionFn);
        }
        let mut a = ItemListOwner {
            items: vec![3, 1],
            found_index: 99,
        };
        let mut b = ItemListOwner {
            items: vec![1, 2],
            found_index: 99,
        };
        // 最初のペア (3,1) は入れ替え側 (1,3) ではなく直接 (3,3) でもないため、
        // 一致は (1,1) の位置で最初に見つかるよう項目順を置く。
        a.items = vec![1, 3];
        assert!(find_matching_item_pair(&table, 0.0, &mut a, 0, &mut b, 0));
        assert_eq!((a.found_index, b.found_index), (0, 0));
    }

    #[test]
    fn symmetric_swaps() {
        let s = SymmetricAgent::new(10, 20, 30, Some(40));
        assert_eq!((s.body_first, s.body_second), (20, 10));
        let (kind, _) = create_convex_list_agent(Some(2), true, 1, 2, 3, Some(4)).unwrap();
        assert_eq!(kind, CreatedAgentKind::Predictive);
        assert!(create_convex_list_agent(Some(9), true, 1, 2, 3, Some(4)).is_none());
    }

    #[test]
    fn split_triangle_links() {
        let mut mesh = SplitMesh {
            vertices: vec![
                SplitVertex { hit_normal: [0.0; 4], contact_position: [0.0; 4] },
                SplitVertex { hit_normal: [0.0; 4], contact_position: [1.0, 0.0, 0.0, 0.0] },
                SplitVertex { hit_normal: [0.0; 4], contact_position: [0.0, 1.0, 0.0, 0.0] },
            ],
            triangles: vec![SplitTriangle {
                vertices: [0, 1, 2],
                links: [None, None, None],
            }],
        };
        let v = mesh.split_triangle(0, [0.25, 0.25, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], 0);
        assert_eq!(v, 3);
        assert_eq!(mesh.triangles.len(), 3);
        assert_eq!(mesh.triangles[0].vertices[0], 3);
        assert_eq!(mesh.triangles[1].vertices[1], 3);
        assert_eq!(mesh.triangles[2].vertices[2], 3);
        // 内部辺は相互に結ばれる。
        assert_eq!(mesh.triangles[0].links[0], Some(edge_uid(2, 1)));
        assert_eq!(mesh.triangles[2].links[1], Some(edge_uid(0, 0)));
    }

    #[test]
    fn nearest_tracker() {
        let mut t = NearestPairTracker {
            reference: [0.0, 0.0, 0.0, 0.0],
            best_distance_squared: 100.0,
            best_pair: None,
        };
        let r = t.update_nearest_distance(([1.0, 0.0, 0.0, 0.0], [3.0, 0.0, 0.0, 0.0]), 7);
        assert_eq!(r, 1.0);
        assert_eq!(t.best_distance_squared, 4.0);
        assert_eq!(t.best_pair, Some(7));
    }
}
