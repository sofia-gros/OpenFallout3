    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn save_ops_order() {
        let ops = va007c93e0_save_ops(false, false, &[true, false, true]);
        assert_eq!(ops[0], "base_save");
        assert!(ops.contains(&"write(cause_ref=0xFFFFFFFF,4,0)".to_string()));
        assert!(ops.contains(&"write_count_back(2)".to_string()));
        assert_eq!(ops.last().unwrap(), "write(byte90,1,0)");
        let ops2 = va007c93e0_save_ops(true, true, &[]);
        assert!(ops2.contains(&"save_unk144".to_string()));
    }

    #[test]
    fn load_ops_versions() {
        let v7 = va007cb6a0_load_ops(7, false, 0, 0);
        assert!(!v7.iter().any(|s| s.contains("m_e4")));
        let v16 = va007cb6a0_load_ops(16, true, 0, 2);
        assert!(v16.iter().any(|s| s == "delete_extra"));
        assert_eq!(v16.iter().filter(|s| *s == "load_impact").count(), 2);
        assert!(v16.contains(&"read(m_88,1)".to_string()));
    }

    #[test]
    fn cross_row138() {
        assert_eq!(va007cbc10_cross(true, 2, 10.0, 20.0, 5.0, 1.0), Some((10.0 - 20.0) / (5.0 - 20.0)));
        assert_eq!(va007cbc10_cross(true, 0, 10.0, 20.0, 5.0, 1.0), None);
        assert_eq!(va007cbc10_cross(true, 2, 10.0, 5.0, 5.0, 1.0), None);
    }

    #[test]
    fn find_row125() {
        let leaf = SearchNode { is_kind: true, world_translate: Vec3::new(1.0, 2.0, 3.0), is_node: false, children: vec![] };
        let root = SearchNode { is_kind: false, world_translate: Vec3::ZERO, is_node: true, children: vec![SearchNode { is_kind: false, world_translate: Vec3::ZERO, is_node: false, children: vec![] }, leaf] };
        let mut out = Vec3::ZERO;
        assert!(va007c9cd0_find(&root, &mut out));
        assert_eq!(out, Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn move_row130() {
        let mut log = CallLog::new();
        let v = va007ca970_move(1.0, 10.0, 99.0, 2.0, 3.0, &mut log);
        assert_eq!(v, Vec3::new(0.0, 60.0, 0.0));
        let v0 = va007ca970_move(0.0, 10.0, 5.0, 2.0, 3.0, &mut log);
        assert_eq!(v0, Vec3::new(0.0, 30.0, 0.0));
    }
