    use super::*;
    use crate::b121::prelude::*;

    #[test]
    fn load_ops_row80() {
        assert_eq!(va007c7360_load_ops(0x10).len(), 6);
        assert_eq!(va007c7360_load_ops(0x11).len(), 8);
    }

    #[test]
    fn create_rows() {
        let mut log = CallLog::new();
        assert!(va007c7c30_create(true, &mut log));
        assert_eq!(log.0[0], "unregister_old");
        let mut log = CallLog::new();
        assert!(va007c7d00_create(false, &mut log));
        assert_eq!(log.0[0], "create_process_a");
    }

    #[test]
    fn impulse_row111() {
        let mut log = CallLog::new();
        va007c8be0_impulse(1, 3, 2.0, Vec3::new(0.0, 3.0, 4.0), Vec3::ZERO, &mut log);
        assert_eq!(log.0.len(), 1);
        va007c8be0_impulse(1, 6, 2.0, Vec3::ZERO, Vec3::ZERO, &mut log);
        assert_eq!(log.0.len(), 1);
    }

    #[test]
    fn move_row108() {
        let mut log = CallLog::new();
        let mut acc = 0.0;
        let d = va007c89a0_move(Vec3::ZERO, Vec3::new(3.0, 4.0, 0.0), &mut acc, &mut log);
        assert_eq!(d, Vec3::new(3.0, 4.0, 0.0));
        assert_eq!(acc, 5.0);
    }
