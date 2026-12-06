    use super::*;

    #[test]
    fn row216_rate_cases() {
        let mut h = RateHolder { field_1d4: 9.0 };
        let inner = Inner114 { flags: 2, field_134: 4.0 };
        row216_rate(&mut h, Some(&inner), true, true);
        assert_eq!(h.field_1d4, 0.25);
        row216_rate(&mut h, Some(&inner), true, false);
        assert_eq!(h.field_1d4, 0.0);
        row216_rate(&mut h, None, true, true);
        assert_eq!(h.field_1d4, 0.0);
    }

    #[test]
    fn row208_sizes() {
        // p あり、flags なし、r100 偽、version 0x77: 0xc+0x2c+8+8 = 72
        assert_eq!(row208_procedure_size(Some(0), true, false, 0x77), 72);
        // r100 真: 0xc+0x2c+0xc = 68（version ボーナスなし）
        assert_eq!(row208_procedure_size(Some(0), true, true, 0x77), 68);
        // flags 0x800: 0x18+0x2c+8 = 76（version 0x76）
        assert_eq!(row208_procedure_size(Some(0x800), true, false, 0x76), 76);
        // p なし: 0
        assert_eq!(row208_procedure_size(None, true, false, 0x77), 0);
    }

    #[test]
    fn row277_cache() {
        let mut c = BitCache { cache: 0 };
        let mut calls = 0;
        let r = row277_cached_query(
            &mut c,
            Some(&mut |_s| {
                calls += 1;
                true
            }),
            false,
            4,
        );
        assert!(r && calls == 1);
        // shift = 2、bit0 が立つので 2 回目は計算しない
        let r2 = row277_cached_query(
            &mut c,
            Some(&mut |_s| {
                calls += 1;
                false
            }),
            false,
            4,
        );
        assert!(r2 && calls == 1);
        // shift > 0x20
        assert!(row277_cached_query(&mut c, Some(&mut |_s| false), false, 20));
        // データなし
        assert!(row277_cached_query(&mut c, None, false, 4));
    }

    #[test]
    fn row240_found() {
        let nodes = vec![
            Node240 { item: Some((1, 2, 3)) },
            Node240 { item: Some((4, 5, 6)) },
        ];
        assert_eq!(row240_search(&nodes, 4, 5, 6), 1);
        assert_eq!(row240_search(&nodes, 9, 9, 9), 0);
        let with_none = vec![Node240 { item: None }, Node240 { item: Some((4, 5, 6)) }];
        assert_eq!(row240_search(&with_none, 4, 5, 6), 0);
    }

    #[test]
    fn row237_refcount_order() {
        let mut released: Vec<usize> = Vec::new();
        let mut increfed: Vec<usize> = Vec::new();
        let mut ptr = RefPointer { value: Some(10) };
        row237_assign(
            &mut ptr,
            Some(20),
            &mut |v| released.push(v),
            &mut |v| increfed.push(v),
        );
        assert_eq!(ptr.value, Some(20));
        assert_eq!(released, vec![10]);
        assert_eq!(increfed, vec![20]);
        // 同値代入は何もしない
        row237_assign(&mut ptr, Some(20), &mut |v| released.push(v), &mut |v| increfed.push(v));
        assert_eq!(released.len(), 1);
        assert_eq!(increfed.len(), 1);
    }

    #[test]
    fn row152_scale() {
        let mut got = (0.0f32, 0.0f32, 0.0f32);
        row152_set_body_scale(
            true,
            &Point3 { x: 7.0, y: 0.0, z: -7.0 },
            &mut |x, y, z| got = (x, y, z),
        );
        assert!((got.0 - 1.0001371).abs() < 1e-5);
        assert_eq!(got.1, 0.0);
        assert!((got.2 + 1.0001371).abs() < 1e-5);
    }

    #[test]
    fn row269_mask() {
        let entries = vec![
            Entry269 { payload_value: Some(0b0100), is_last: false },
            Entry269 { payload_value: Some(0b0010), is_last: false },
            Entry269 { payload_value: None, is_last: true },
        ];
        let (acc, hit) = row269_accumulate(&entries, true, 0b0010);
        assert_eq!(acc, 0b0110);
        assert!(hit);
        let (_acc2, hit2) = row269_accumulate(&entries, true, 0b1000);
        assert!(!hit2);
    }
