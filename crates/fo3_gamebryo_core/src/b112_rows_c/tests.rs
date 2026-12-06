use crate::b112_seams::Events;
    use super::*;

    #[test]
    fn row130_defaults() {
        let mut ev = Events::new();
        let r = row130_construct(&mut ev);
        assert_eq!(r.m20, -1.0);
        assert_eq!(r.m28, 3);
        assert_eq!(r.m1c, 0.0);
        assert_eq!(r.mb0, 0);
    }

    #[test]
    fn row37_queue() {
        let mut ev = Events::new();
        let mut q = SimpleQueue {
            nodes: vec![QueueNode { value: Some(5), id: 1 }, QueueNode { value: None, id: 2 }],
        };
        let mut out = 0usize;
        assert!(row37_dequeue(&mut q, &mut ev, &mut |id| out = id));
        assert_eq!(out, 1);
        assert!(!row37_dequeue(&mut q, &mut ev, &mut |id| out = id));
        assert_eq!(out, 2);
        assert!(!row37_dequeue(&mut q, &mut ev, &mut |_| {}));
    }

    #[test]
    fn row60_61_double_modifier() {
        // Get=10, modifier=2 → 10+2+2 = 14
        assert_eq!(row60_actor_value(false, &mut || 10.0, &mut || 2.0, true), 14.0);
        assert_eq!(row60_actor_value(true, &mut || 10.0, &mut || 2.0, true), 10.0);
        assert_eq!(row61_actor_value(false, &mut || 10.0, &mut || 2.0, true), 14.0);
        assert_eq!(row61_actor_value(true, &mut || 10.0, &mut || 2.0, true), 10.0);
    }

    #[test]
    fn row59_wrap() {
        // now=5 < start=10 → now=5+100=105、elapsed=95、(200/4)*95=4750
        assert_eq!(row59_scaled_elapsed(4.0, 5.0, 10.0, 100.0, 200.0), 4750.0);
        // now>=start: (200/4)*(30-10)=1000
        assert_eq!(row59_scaled_elapsed(4.0, 30.0, 10.0, 100.0, 200.0), 1000.0);
    }

    #[test]
    fn row105_clamp_and_finish() {
        let mut ev = Events::new();
        let mut st = ProcedureState { index: 0, done: false };
        row105_advance_procedure(&mut st, -3, Some((2, 5)), &|_, _| 0, &mut ev);
        assert_eq!(st.index, 0);
        row105_advance_procedure(&mut st, 99, Some((2, 5)), &|_, _| 53, &mut ev);
        assert_eq!(st.index, 4);
        assert!(st.done);
    }

    #[test]
    fn row228_floor_minus_one() {
        // data なし → 0
        assert_eq!(row228_weapon_value(None, 0.0, &mut || 0.0, &mut |a, _| a, 1.0), 0);
        // weapon なし、value=5.7、scale=1 → floor=5 → 4
        assert_eq!(
            row228_weapon_value(Some((5.7, None)), 0.0, &mut || 0.0, &mut |a, _| a, 1.0),
            4
        );
        // value=1.2 → floor=1 → そのまま 1
        assert_eq!(
            row228_weapon_value(Some((1.2, None)), 0.0, &mut || 0.0, &mut |a, _| a, 1.0),
            1
        );
    }

    #[test]
    fn row44_sizes() {
        let r = row44_construct(10, 4, 7);
        assert_eq!(r.references_len, 4);
        assert_eq!(r.coordinates_len, 30);
        assert_eq!(r.type_, 7);
    }

    #[test]
    fn row282_fields() {
        let mut ev = Events::new();
        let e = row282_add_entry(
            false,
            false,
            (1, true, 3, 4, 5, true, false, true, false, true, false),
            &mut ev,
        )
        .unwrap();
        assert_eq!(
            e,
            Entry282 {
                f00: 3,
                f0c: true,
                f08: 4,
                f04: 5,
                f0d: true,
                f0e: false,
                f10: false,
                f11: true,
                f0f: false,
                init_arg: 1,
            }
        );
        assert!(row282_add_entry(true, false, (0, false, 0, 0, 0, false, false, false, false, false, false), &mut ev).is_none());
    }
