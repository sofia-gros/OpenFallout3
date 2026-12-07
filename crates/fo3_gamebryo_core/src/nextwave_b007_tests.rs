//! B007 ドラフトのテスト。期待値は原典トレースからの独立リテラル。

#[cfg(test)]
mod tests {
    use crate::nextwave_b007_a::*;
    use crate::nextwave_b007_b::*;
    use crate::nextwave_b007_c::*;
    use crate::nextwave_b007_d::*;
    use crate::nextwave_b007_e::*;

    #[test]
    fn renumber_groups() {
        let mut events = Vec::new();
        renumber_form(Some((58, 7)), &[], |_| 99, &mut events);
        assert_eq!(events, vec![RenumberEvent::SetFlagVirtual]);
        let mut events = Vec::new();
        renumber_form(Some((42, 7)), &[], |_| 99, &mut events);
        assert_eq!(events, vec![RenumberEvent::AssignNewId(99)]);
        let mut events = Vec::new();
        renumber_form(Some((1, 7)), &["zero", "one"], |_| 5, &mut events);
        assert_eq!(
            events,
            vec![
                RenumberEvent::LogRenumber { ref_id: 7, form_type: 1, type_name: "one".to_string() },
                RenumberEvent::AssignNewId(5),
            ]
        );
        let mut events = Vec::new();
        renumber_form(None, &[], |_| 5, &mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn mode_category_table() {
        assert_eq!(mode_category(Some(0)), 3);
        assert_eq!(mode_category(Some(11)), 3);
        assert_eq!(mode_category(Some(3)), 0);
        assert_eq!(mode_category(Some(6)), 1);
        assert_eq!(mode_category(Some(9)), 2);
        assert_eq!(mode_category(None), 1);
    }

    #[test]
    fn guard_and_item_rules() {
        let base = GuardInput {
            state_plus_one: 4,
            ref_kind: Some(0xff),
            sub_kind: None,
            is_current: false,
            current_check_fails: false,
            connection_active: false,
        };
        assert!(transition_allowed(&base));
        let blocked = GuardInput { ref_kind: Some(3), ..base };
        assert!(!transition_allowed(&blocked));
        assert!(!item_allowed(2, 0x35));
        assert!(item_allowed(-1, 0x35));
        assert!(item_allowed(2, 0x34));
    }

    #[test]
    fn scale_default_and_discard() {
        assert_eq!(scale_value(None, || 1.0, || 2.0, || 3.0, || 4.0), 128.0);
        let input = ScaleInput { code: 47, has_item: false, has_count: true, flag4_clear: false };
        assert_eq!(scale_value(Some(&input), || 1.0, || 2.0, || 30.0, || 4.0), 128.0);
        let input = ScaleInput { code: 0, has_item: true, has_count: false, flag4_clear: false };
        assert_eq!(scale_value(Some(&input), || 42.0, || 2.0, || 3.0, || 4.0), 42.0);
    }

    #[test]
    fn min_and_array_add() {
        assert_eq!(min2(3.0, 7.0), 3.0);
        assert_eq!(min2(9.0, 7.0), 7.0);
        let mut items = vec![1i32];
        let mut grown_to = 0usize;
        array_add(&mut items, 1, 4, &8, |_v, n| grown_to = n, |v, _i, x| v.push(*x));
        // 拡張要求は インデックス(1) + 増加量(4) = 5。
        assert_eq!(grown_to, 5);
        assert_eq!(items, vec![1, 8]);
    }

    #[test]
    fn separating_velocity_zero_angles() {
        let v = separating_velocity(
            Vec4f::new(1.0, 2.0, 3.0, 0.0),
            Vec4f::new(0.0, 0.0, 0.0, 0.0),
            Vec4f::new(1.0, 0.0, 0.0, 0.0),
            0.0,
            Vec4f::default(),
            Vec4f::default(),
            Vec4f::default(),
            0.0,
            Vec4f::default(),
            Vec4f::default(),
            Vec4f::default(),
        );
        assert_eq!(v, -1.0);
    }

    #[test]
    fn hull_planes_count_and_first() {
        let (points, planes) = build_hull_planes(|n| n);
        assert_eq!(points.len(), 26);
        assert_eq!(planes.len(), 26);
        assert_eq!(planes[0], Vec4f::new(1.0, 0.0, 0.0, -1.0));
    }

    #[test]
    fn aabb_planes_and_flags() {
        let mut planes = vec![Vec4f::default()];
        append_aabb_planes(&mut planes, Vec4f::new(1.0, 2.0, 3.0, 0.0), Vec4f::new(4.0, 5.0, 6.0, 0.0));
        assert_eq!(planes.len(), 7);
        assert_eq!(planes[1], Vec4f::new(1.0, 0.0, 0.0, -4.0));
        assert_eq!(planes[6], Vec4f::new(0.0, 0.0, -1.0, 3.0));
        let mut flags = 0b111u32;
        clear_flag_bit0(&mut flags);
        assert_eq!(flags, 0b110);
        clear_flag_bit1(&mut flags);
        assert_eq!(flags, 0b100);
    }

    #[test]
    fn face_test_sentinel() {
        let verts = [
            Vec4f::new(0.0, 0.0, 0.0, 0.0),
            Vec4f::new(1.0, 0.0, 0.0, 0.0),
            Vec4f::new(0.0, 1.0, 0.0, 0.0),
            Vec4f::new(0.0, 0.0, 1.0, 0.0),
        ];
        let mut distances = [1.0, 1.0, 1.0, 1.0];
        let r = convex_face_test(&verts, Vec4f::new(0.25, 0.25, 0.0, 0.0), &mut distances, [1, 2, 0], [2, 0, 1], -5.0);
        assert!((0..4).contains(&r));
    }

    #[test]
    fn tint_and_reciprocal_and_tables() {
        let mut names = Vec::new();
        let mut events = Vec::new();
        register_tint_names(&mut names, 10, [1, 2, 3, 4], Some(9), &mut events);
        assert_eq!(names, vec![10, 1, 2, 3, 4, 9]);
        assert_eq!(store_reciprocal(4.0), 0.25);
        let mut slots = [0usize; 4];
        init_pointer_table(&mut slots, 100, 200);
        assert_eq!(slots, [100, 200, 200, 200]);
        let mut cells = [1.0f32; 32];
        zero_float_block_a(&mut cells);
        assert!(cells.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn selector_dispatch_cases() {
        let mut events = Vec::new();
        dispatch_selector(0x162, &mut events);
        assert_eq!(events, vec!["set:4".to_string(), "set:5".to_string()]);
        let mut events = Vec::new();
        dispatch_selector(0x99, &mut events);
        assert!(events.is_empty());
        let mut events = Vec::new();
        dispatch_selector(7, &mut events);
        assert_eq!(events, vec!["fallback:7".to_string()]);
        assert_eq!(SelectorRecord::new().value, 0x13);
    }

    #[test]
    fn world_active_and_pending() {
        let mut counter = 1u32;
        let mut events = Vec::new();
        set_world_active(&mut counter, 0, true, &mut events);
        assert_eq!(counter, 0);
        assert_eq!(events, vec!["release_hook", "release_bodies", "clear_references", "flush_entries"]);
        let mut enabled = true;
        let mut pending = 0u8;
        let mut events = Vec::new();
        set_event_pending(Some((&mut enabled, &mut pending)), &mut events);
        assert_eq!(pending, 1);
        assert_eq!(events, vec![0]);
    }

    #[test]
    fn render_state_dispatch() {
        let mut events = Vec::new();
        set_render_state(24, 5, 9, &mut events);
        assert_eq!(events, vec!["s24:5".to_string()]);
        let mut events = Vec::new();
        set_render_state(999, 5, 9, &mut events);
        assert_eq!(events, vec!["generic:999:9".to_string()]);
    }

    #[test]
    fn descriptor_tables() {
        let mut entries = [DescriptorEntry::default(); 5];
        init_descriptor_table_a(&mut entries, 77, [10, 11, 12, 13]);
        assert_eq!(entries[0].cached, 77);
        assert_eq!(entries[1].id, 13);
        assert_eq!(entries[1].category, 24);
        assert_eq!(entries[1].attributes, 3);
        assert_eq!(entries[2].id, 14);
        assert_eq!(entries[3].id, 16);
        assert_eq!(entries[4].id, 18);
        let mut entries_b = [DescriptorEntry::default(); 6];
        init_descriptor_table_b(&mut entries_b, 3, [1, 2, 3, 4, 5]);
        assert_eq!(entries_b[5].id, 20);
        assert_eq!(entries_b[5].category, 20);
    }

    #[test]
    fn script_tables_and_forward() {
        let mut warnings = Vec::new();
        // トレース末尾は RET this: 戻り値は this トークンそのもの。
        assert_eq!(validate_script_name_tables(4242, 0x1238, 0x1cc, &mut warnings), 4242);
        assert!(warnings.is_empty());
        assert_eq!(validate_script_name_tables(4242, 1, 0x1cc, &mut warnings), 4242);
        assert_eq!(warnings.len(), 1);
        let mut events = Vec::new();
        forward_three_args(1, 2, 3, &mut events);
        assert_eq!(events, vec![(1, 2, 3)]);
        assert_eq!(key_time_range(), (0.0, 0.0));
    }

    #[test]
    fn quaternion_and_count() {
        assert_eq!(quaternion_angle(1.0), 0.0);
        assert!((quaternion_angle(0.0) - core::f32::consts::PI).abs() < 1e-5);
        let data = [0.5f32, 9.0, 1.5, 9.0, 3.0, 9.0];
        assert_eq!(count_keys_in_range(&data, 2, 3, 1.0, 2.0), 1);
    }

    #[test]
    fn grow_and_targets() {
        let mut items = vec![BlendItem::default(); 2];
        assert!(grow_blend_array(&mut items, 1));
        assert_eq!(items.len(), 4);
        assert!(!grow_blend_array(&mut items, 0));
        let mut state = (0u16, 0usize, 0usize);
        let mut events = Vec::new();
        set_target_count(2, &mut state, &mut events);
        assert_eq!(state.0, 2);
        assert_eq!(events.len(), 3);
    }

    #[test]
    fn resolve_list_removes_missing() {
        let mut nodes = vec![
            ResolveNode { item: 10, next: Some(1) },
            ResolveNode { item: 20, next: None },
        ];
        let mut events = Vec::new();
        let (removed, warned) = resolve_reference_list(
            ResolveListKind::HeadParts,
            false,
            &mut nodes,
            |id| id,
            |id| if id == 10 { Some(1000) } else { None },
            &mut events,
        );
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].item, 1000);
        assert_eq!(removed, vec![20]);
        assert_eq!(warned, vec![20]);
    }

    // ---- B007-FIX: RA-FAIL 13 行の是正を固定するテスト ----
    // 期待値はすべて原典トレースからの独立リテラル。

    #[test]
    fn fix_heightfield_forward_order() {
        // G029:319: 球は前方順に消費され、出力も前方順に書かれる。
        use std::cell::RefCell;
        let spheres: Vec<HeightFieldSphere> = (0..3)
            .map(|k| HeightFieldSphere {
                pos: Vec4f::new(0.0, 10.0, 0.0, 1.0),
                cell_x: k,
                cell_z: 0,
                sub_x: 0.0,
                sub_z: 0.0,
            })
            .collect();
        let seen = RefCell::new(Vec::new());
        let outputs = heightfield_collide_spheres(&spheres, 10, 10, 99.0, false, 1.0, |cx, _cz, _sx, _sz| {
            seen.borrow_mut().push(cx);
            HeightFieldHit { normal: Vec4f::new(cx as f32, 0.0, 0.0, 0.0), distance: 0.0 }
        });
        assert_eq!(*seen.borrow(), vec![0, 1, 2]);
        // 距離 = (10 - 0) * 1 - 半径 1 = 9。
        assert_eq!(outputs[0], Some(Vec4f::new(0.0, 0.0, 0.0, 9.0)));
        assert_eq!(outputs[1], Some(Vec4f::new(1.0, 0.0, 0.0, 9.0)));
        assert_eq!(outputs[2], Some(Vec4f::new(2.0, 0.0, 0.0, 9.0)));
    }

    #[test]
    fn fix_face_test_scan_limited_to_three() {
        // G031:102: 戻り走査は ad[0], ad[1], ad[2] のみ。第 4 件だけが
        // 正でも -1 を返す。
        let verts = [
            Vec4f::new(0.0, 0.0, 0.0, 0.0),
            Vec4f::new(1.0, 0.0, 0.0, 0.0),
            Vec4f::new(0.0, 1.0, 0.0, 0.0),
            Vec4f::new(0.0, 0.0, 1.0, 0.0),
        ];
        let mut distances = [-1.0, -2.0, -3.0, 5.0];
        let r = convex_face_test(&verts, Vec4f::new(0.25, 0.25, 0.0, 0.0), &mut distances, [1, 2, 0], [2, 0, 1], -5.0);
        assert_eq!(r, -1);
        let mut distances = [-1.0, 2.0, -3.0, 5.0];
        let r = convex_face_test(&verts, Vec4f::new(0.25, 0.25, 0.0, 0.0), &mut distances, [1, 2, 0], [2, 0, 1], -5.0);
        assert_eq!(r, 1);
    }

    #[test]
    fn fix_hull_flipped_support_gets_zero_w() {
        // G031:350: 反転方向の support 引数は w = 0 (直前平面の d ではない)。
        use std::cell::RefCell;
        let seen = RefCell::new(Vec::new());
        let (_points, planes) = build_hull_planes(|n| {
            seen.borrow_mut().push(n);
            n
        });
        let calls = seen.borrow();
        assert_eq!(calls.len(), 26);
        assert_eq!(calls[0], Vec4f::new(1.0, 0.0, 0.0, 0.0));
        assert_eq!(calls[1], Vec4f::new(-1.0, 0.0, 0.0, 0.0));
        // 反転側の平面自体は従来どおり (-1, 0, 0, -1)。
        assert_eq!(planes[1], Vec4f::new(-1.0, 0.0, 0.0, -1.0));
    }

    #[test]
    fn fix_build_and_dispatch_returns_callee() {
        // G033:121: 戻り値は最終呼び出しの結果で、入力値が渡る。
        use std::cell::RefCell;
        let received = RefCell::new(0);
        let mut events = Vec::new();
        let r = build_and_dispatch(1, 2, 3, 4, 7, &mut events, |v| {
            *received.borrow_mut() = v;
            false
        });
        assert!(!r);
        assert_eq!(*received.borrow(), 7);
        let mut events = Vec::new();
        assert!(build_and_dispatch(1, 2, 3, 4, 7, &mut events, |_| true));
    }

    #[test]
    fn fix_resolve_list_bookkeeping_calls() {
        // G042:30: 頭部パーツ側は先頭で tex_swap を呼ぶ。
        // G042:32: メモ側は末尾で sounds を呼ぶ。
        let mut nodes: Vec<ResolveNode> = Vec::new();
        let mut events = Vec::new();
        resolve_reference_list(ResolveListKind::HeadParts, false, &mut nodes, |id| id, |_| None, &mut events);
        assert_eq!(events, vec!["tex_swap"]);
        let mut nodes: Vec<ResolveNode> = Vec::new();
        let mut events = Vec::new();
        resolve_reference_list(ResolveListKind::NoteEntries, false, &mut nodes, |id| id, |_| None, &mut events);
        assert_eq!(events, vec!["sounds"]);
        // 初期化済みならどちらの簿記も呼ばれない。
        let mut nodes: Vec<ResolveNode> = Vec::new();
        let mut events = Vec::new();
        resolve_reference_list(ResolveListKind::HeadParts, true, &mut nodes, |id| id, |_| None, &mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn fix_forward_with_local_returns_callee() {
        // G043:38: 戻り値は呼び出し先の結果。(a1, a2, 0) が渡る。
        use std::cell::RefCell;
        let received = RefCell::new((0u32, 0u32, 0u32));
        let mut events = Vec::new();
        let r = forward_with_local(10, 20, &mut events, |x, y, z| {
            *received.borrow_mut() = (x, y, z);
            123
        });
        assert_eq!(r, 123);
        assert_eq!(*received.borrow(), (10, 20, 0));
    }

    #[test]
    fn fix_write_state_buffer_records_all_text_bytes() {
        // G046:6: 最終書き出しはテキスト 4 バイトすべて。
        let mut out = Vec::new();
        write_state_buffer(9, 1, 2, None, 0.5, 0.25, &[0x11, 0x22, 0x33, 0x44], &mut out);
        assert_eq!(out.len(), 8);
        assert_eq!(out[7], (i32::from_le_bytes([0x11, 0x22, 0x33, 0x44]), 4));
        // 先行する書き出し順序・サイズは従来どおり。
        assert_eq!(out[0], (9, 4));
        assert_eq!(out[3], (4, 1));
        assert_eq!(out[6], (4, 4));
    }

    #[test]
    fn fix_forward_input_state_returns_api_result() {
        // G046:8: 戻り値は API の結果で、両引数がそのまま渡る。
        use std::cell::RefCell;
        let received = RefCell::new((0u32, 0u32));
        let r = forward_input_state(3, 5, |u, s| {
            *received.borrow_mut() = (u, s);
            1167
        });
        assert_eq!(r, 1167);
        assert_eq!(*received.borrow(), (3, 5));
    }

    #[test]
    fn fix_validate_texture_name_returns_callee() {
        // G051:72: 戻り値は後段判定の結果。
        let mut events = Vec::new();
        assert!(!validate_texture_name(111, 999, Some((999, false)), &mut events, || false));
        assert_eq!(events, vec!["set_name", "forward_check"]);
        let mut events = Vec::new();
        assert!(validate_texture_name(111, 999, Some((111, false)), &mut events, || true));
        // 番兵一致・テクスチャ無しは継ぎ目に到達せず false。
        let mut events = Vec::new();
        assert!(!validate_texture_name(999, 999, Some((111, false)), &mut events, || true));
        assert!(events.is_empty());
    }

    #[test]
    fn fix_descriptor_entry1_keeps_cached() {
        // S033:136 / S033:187: entry[1].cached は初期化後も保持される。
        let mut a = [DescriptorEntry::default(); 5];
        init_descriptor_table_a(&mut a, 77, [10, 11, 12, 13]);
        assert_eq!(a[1].cached, 77);
        assert_eq!(a[1].name, 10);
        assert_eq!(a[1].category, 24);
        assert_eq!(a[1].attributes, 3);
        assert_eq!(a[1].id, 13);
        let mut b = [DescriptorEntry::default(); 6];
        init_descriptor_table_b(&mut b, 33, [1, 2, 3, 4, 5]);
        assert_eq!(b[1].cached, 33);
        assert_eq!(b[1].id, 13);
        assert_eq!(b[5].id, 20);
    }
}
