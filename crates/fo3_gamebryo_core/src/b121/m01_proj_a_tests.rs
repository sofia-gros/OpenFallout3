    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn ctor_rows() {
        let mut log = CallLog::new();
        let p = va007c1090_ctor(&mut log, 7);
        assert_eq!((p.f140, p.f144, p.type_tag), (0.0, 0.0, 0x40));
        let g = va007c1c80_ctor(&mut log, 1);
        assert_eq!(g.type_tag, 0x3e);
    }

    #[test]
    fn flag_recalc() {
        let mut log = CallLog::new();
        let mut p = Proj { flags: 0xffff, ..Default::default() };
        va007c1140_recalc(&mut p, &mut log);
        assert_eq!(p.flags, (0xffff & !0x33u32) | 0x188);
    }

    #[test]
    fn save_load_order() {
        let mut log = CallLog::new();
        let p = Proj { f140: 1.5, f144: -2.5, ..Default::default() };
        va007c1160_save(&p, &mut log);
        assert_eq!(log.0, vec!["base_save", "write(f140=1.5,4,0)", "write(f144=-2.5,4,0)"]);
    }

    #[test]
    fn add_gate() {
        let log = &mut CallLog::new();
        assert!(!va007c13d0_try_add(&AddCtx { gate_ok: false, contains: false, add_ok: true, ref_is_actor: false, ref_present: false }, log));
        assert!(!va007c13d0_try_add(&AddCtx { gate_ok: true, contains: true, add_ok: true, ref_is_actor: true, ref_present: true }, log));
        assert!(va007c13d0_try_add(&AddCtx { gate_ok: true, contains: true, add_ok: true, ref_is_actor: false, ref_present: true }, log));
        assert!(va007c13d0_try_add(&AddCtx { gate_ok: true, contains: false, add_ok: true, ref_is_actor: false, ref_present: false }, log));
    }

    #[test]
    fn max_search() {
        let leaf = |v: f32| NodeC { is_kind_a: false, children: vec![], child_is_kind_b: vec![], child_val24: vec![], sub_list: vec![], has_sub_list: false };
        let _ = leaf(0.0);
        let root = NodeC {
            is_kind_a: true,
            children: vec![leaf(0.0), leaf(0.0)],
            child_is_kind_b: vec![true, true],
            child_val24: vec![3.0, 9.0],
            sub_list: vec![],
            has_sub_list: false,
        };
        // 最初の種別Bの子で走査が止まる（0.0 でないため）
        assert_eq!(va007c1460_max(Some(&root)), 3.0);
        assert_eq!(va007c1460_max(None), 0.0);
    }

    #[test]
    fn pred_rows() {
        assert_eq!(va007c1db0_pred(true, false), 1);
        assert_eq!(va007c1db0_pred(false, true), 0);
        assert_eq!(va007c1db0_pred(false, false), 1);
        assert_eq!(va007c2750_pred(0b100, 1.0), 1);
        assert_eq!(va007c2750_pred(0b100, 0.0), 0);
        assert_eq!(va007c2750_pred(0, 1.0), 0);
    }

    #[test]
    fn flags_row19() {
        let mut log = CallLog::new();
        let mut f = 0u32;
        va007c1e00_flags(&mut f, true, true, false, &mut log);
        assert_eq!(f, 4 | 2 | 0x2000 | 0x48000);
        let mut f2 = 0u32;
        va007c1e00_flags(&mut f2, false, false, false, &mut log);
        assert_eq!(f2, 4 | 0x100 | 0x48000);
    }

    #[test]
    fn hit_copy_and_max() {
        let src = HitData { damage: 5.0, hit_value_5c: 9.0, ..Default::default() };
        let mut dst = HitData::default();
        va007c28f0_copy(&mut dst, &src);
        assert_eq!(dst, src);
        let mut h = 1.0f32;
        va007c3260_keep_max(&mut h, 0.5);
        assert_eq!(h, 1.0);
        va007c3260_keep_max(&mut h, 2.5);
        assert_eq!(h, 2.5);
    }

    #[test]
    fn shot_setup() {
        let mut log = CallLog::new();
        let mut s = ShotState::default();
        va007c3290_setup(Some(&mut s), 3, 4, 2.0, &mut log);
        assert_eq!((s.f00, s.f04, s.f08, s.f14, s.f18), (3, 4, 3, 2.0, 2.0));
        assert_eq!(log.0.len(), 2);
        va007c3290_setup(None, 3, 4, 2.0, &mut log);
        assert_eq!(log.0.len(), 2);
    }

    #[test]
    fn fire_row() {
        let mut log = CallLog::new();
        assert_eq!(va007c2780_fire(true, true, true, false, 0.0, &mut log), (true, true));
        assert_eq!(va007c2780_fire(false, true, true, false, 0.0, &mut log), (false, false));
        assert_eq!(va007c2780_fire(true, true, true, true, 0.0, &mut log), (true, false));
    }
