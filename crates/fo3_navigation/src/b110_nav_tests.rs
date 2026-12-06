#[cfg(test)]
mod tests {
    use crate::b110_geom::Pt3;
    use crate::b110_nav::*;

    #[test]
    fn grid_register_one_triangle() {
        let verts = vec![
            Pt3::new(0.0, 0.0, 0.0),
            Pt3::new(10.0, 0.0, 0.0),
            Pt3::new(0.0, 10.0, 0.0),
        ];
        let tris = vec![[0u16, 1, 2]];
        let mut grid = TriGrid {
            stride: 4,
            cells: (0..16).map(|_| GridCell::default()).collect(),
        };
        let to_cell = |p: &Pt3| ((p.y as u32) / 10, (p.x as u32) / 10);
        assert!(grid_register_triangles(0, 0, &verts, &tris, &mut grid, &to_cell));
        // mn=(0,0) -> (0,0), mx=(10,10) -> (1,1): 4セルへ登録
        let total: usize = grid.cells.iter().map(|c| c.items.len()).sum();
        assert_eq!(total, 4);
    }

    #[test]
    fn random_point_found_and_not_found() {
        let mut out = Pt3::default();
        let mut rng = |lo: f32, _hi: f32| lo;
        let ok = random_point_in_disc(
            Pt3::new(1.0, 2.0, 3.0),
            5.0,
            Pt3::new(0.0, 0.0, 7.0),
            &mut out,
            &mut rng,
            &|_| 3,
            &|p, _k| p,
            0.0,
        );
        assert!(ok);
        // trace: offset.x は origin.x + offset.x = 1 + (-5) = -4 に上書きされ、project(恒等) 経由で out へ
        assert_eq!(out.x, -4.0);
        let mut out2 = Pt3::default();
        let mut rng2 = |lo: f32, _hi: f32| lo;
        let ng = random_point_in_disc(
            Pt3::new(0.0, 0.0, 0.0),
            5.0,
            Pt3::default(),
            &mut out2,
            &mut rng2,
            &|_| 0xffff,
            &|p, _k| p,
            0.0,
        );
        assert!(!ng);
    }

    #[test]
    fn collect_and_lookup() {
        let mut out = Vec::new();
        let n = collect_found_indices([10, 20, 30], &mut out, &|v| if v == 20 { -1 } else { 0 });
        assert_eq!(n, 2);
        assert_eq!(out, vec![10, 30]);
        assert!(!lookup_then_remove(5, 0, &|_| -1, &|_, _| true));
        assert!(lookup_then_remove(5, 0, &|_| 2, &|i, _| i == 2));
    }

    #[test]
    fn door_offset_picks_smallest_axis() {
        // extent (2, 10, 6): x が最小で z より小さい -> offset.x = -2*scale
        let o = door_obstacle_offset(Pt3::new(0.0, 0.0, 0.0), Pt3::new(2.0, 10.0, 6.0), 0.5);
        assert_eq!(o, Pt3::new(-1.0, 0.0, 0.0));
        // extent (10, 2, 6): y 最小 -> offset.y
        let o2 = door_obstacle_offset(Pt3::new(0.0, 0.0, 0.0), Pt3::new(10.0, 2.0, 6.0), 0.5);
        assert_eq!(o2, Pt3::new(0.0, -1.0, 0.0));
        // extent (10, 8, 2): z 最小 -> offset.z
        let o3 = door_obstacle_offset(Pt3::new(0.0, 0.0, 0.0), Pt3::new(10.0, 8.0, 2.0), 0.5);
        assert_eq!(o3, Pt3::new(0.0, 0.0, -1.0));
    }

    #[test]
    fn small_helpers() {
        assert_eq!(short_array_contains(&[1, 2, 3], 2), 1);
        assert_eq!(short_array_contains(&[1, 2, 3], 9), 0);
        assert_eq!(short_array_contains(&[], 1), 0);
        assert!(key_in_nth_array(&[vec![1, 2], vec![3]], 1, 3));
        assert_eq!(header_pair_valid(0, 1), 0);
        assert_eq!(header_pair_valid(5, 0xffff), 0);
        assert_eq!(header_pair_valid(5, 3), 1);
        assert!(bounds_contains(
            Pt3::new(0.0, 0.0, 0.0),
            Pt3::new(1.0, 1.0, 1.0),
            Pt3::new(0.5, 0.5, 0.5),
            0.0,
            None
        ));
        assert!(!bounds_contains(
            Pt3::new(0.0, 0.0, 0.0),
            Pt3::new(1.0, 1.0, 1.0),
            Pt3::new(2.0, 0.5, 0.5),
            0.0,
            None
        ));
        // 面がある場合: z=0 の平面三角形の真上 (0.25,0.25,0.5) は深さ1以内で包含
        let faces = [(Pt3::new(0.0, 0.0, 0.0), Pt3::new(1.0, 0.0, 0.0), Pt3::new(0.0, 1.0, 0.0))];
        assert!(bounds_contains(
            Pt3::new(0.0, 0.0, 0.0),
            Pt3::new(1.0, 1.0, 1.0),
            Pt3::new(0.25, 0.25, 0.5),
            0.0,
            Some(&faces)
        ));
    }

    #[test]
    fn remove_all_order() {
        let mut order = Vec::new();
        remove_all_reverse(3, &mut |i| order.push(i));
        assert_eq!(order, vec![2, 1, 0]);
    }
}
