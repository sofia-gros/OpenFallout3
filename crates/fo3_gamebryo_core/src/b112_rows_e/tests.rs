use crate::b112_seams::{Events, InterlockedCounter};
    use super::*;

    #[test]
    fn row22_free_only_with_flag() {
        let mut ev = Events::new();
        let mut c = InterlockedCounter(3);
        row22_destruct(1, &mut c, &mut ev);
        assert_eq!(c.0, 2);
        assert!(ev.0.iter().any(|s| s.contains("free(this,0x1c)")));
        let mut ev2 = Events::new();
        row22_destruct(0, &mut c, &mut ev2);
        assert!(!ev2.0.iter().any(|s| s.contains("free(this")));
    }

    #[test]
    fn row65_ownership_move() {
        let mut ev = Events::new();
        let mut src = Row65 { field_64: 9, extra68: Some(3), value20: 5, ..Default::default() };
        let mut dst = Row65::default();
        row65_transfer(&mut dst, &mut src, &mut ev);
        assert_eq!(dst.field_64, 9);
        assert_eq!(src.field_64, 0);
        assert_eq!(dst.extra68, Some(3));
        assert_eq!(src.extra68, None);
        assert_eq!(dst.value20, 5);
    }

    #[test]
    fn row149_drains() {
        let mut ev = Events::new();
        let flags = row149_reset(Some(1), Some(2), vec![3, 4], 0x40, &mut ev);
        assert_eq!(flags, 0);
        assert!(ev.0.iter().any(|s| s == "list6c.clear"));
    }

    #[test]
    fn row91_early_false() {
        let mut ev = Events::new();
        assert!(!row91_handle(None, None, &mut ev));
        assert!(!row91_handle(Some((true, None)), Some((0x1c, None, false)), &mut ev));
        assert!(!row91_handle(Some((false, None)), Some((0x10, None, false)), &mut ev));
    }

    #[test]
    fn row212_face_gate() {
        assert_eq!(row212_face(false, Some(9), &mut || 3), 0);
        assert_eq!(row212_face(true, Some(9), &mut || 3), 9);
        assert_eq!(row212_face(true, None, &mut || 3), 3);
    }
