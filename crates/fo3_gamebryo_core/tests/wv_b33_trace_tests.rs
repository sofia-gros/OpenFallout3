use fo3_gamebryo_core::wv_b33::m01::*;
use fo3_gamebryo_core::wv_b33::m02::*;
use fo3_gamebryo_core::wv_b33::m04::*;
use fo3_gamebryo_core::wv_b33::m05::*;
use fo3_gamebryo_core::wv_b33::m06::*;
use fo3_gamebryo_core::wv_b33::model::{Vec3, Vec4};

#[test]
fn tcb_tangents_match_flat_offsets() {
    // Two keys: key0 out=(1,2,3), key1 in=(10,20,30), pos delta=(4,5,6).
    let mut keys = vec![
        TcbKey {
            time: 0.0,
            pos: Vec3::new(0.0, 0.0, 0.0),
            in_tan: Vec3::default(),
            out_tan: Vec3::new(1.0, 2.0, 3.0),
            extra: [0.0; 6],
        },
        TcbKey {
            time: 1.0,
            pos: Vec3::new(4.0, 5.0, 6.0),
            in_tan: Vec3::new(10.0, 20.0, 30.0),
            out_tan: Vec3::default(),
            extra: [0.0; 6],
        },
    ];
    compute_tcb_key_tangents(&mut keys);
    // extra[0..3] = delta*3 - (next_in + out*2) = (12,15,18) - (12,24,36)
    assert_eq!(keys[0].extra[0], 0.0);
    assert_eq!(keys[0].extra[1], -9.0);
    assert_eq!(keys[0].extra[2], -18.0);
    // extra[3..6] = (next_in + out) - delta*2 = (11,22,33) - (8,10,12)
    assert_eq!(keys[0].extra[3], 3.0);
    assert_eq!(keys[0].extra[4], 12.0);
    assert_eq!(keys[0].extra[5], 21.0);
}

#[test]
fn find_key_index_semantics() {
    // Three keys, stride 8: times 1.0, 2.0, 3.0.
    let mut buf = Vec::new();
    for t in [1.0f32, 2.0, 3.0] {
        buf.extend_from_slice(&t.to_le_bytes());
        buf.extend_from_slice(&[0u8; 4]);
    }
    assert_eq!(find_key_index(&buf, 0.5, 3, 8), (true, 0));
    assert_eq!(find_key_index(&buf, 2.0, 3, 8), (false, 1));
    assert_eq!(find_key_index(&buf, 2.5, 3, 8), (true, 2));
    assert_eq!(find_key_index(&buf, 9.0, 3, 8), (true, 3));
}

#[test]
fn insert_tcb_key_trace() {
    let mut keys: Vec<TcbKey> = vec![
        TcbKey {
            time: 0.0,
            pos: Vec3::new(0.0, 0.0, 0.0),
            ..Default::default()
        },
        TcbKey {
            time: 2.0,
            pos: Vec3::new(2.0, 2.0, 2.0),
            ..Default::default()
        },
    ];
    let mut released = false;
    let ok = {
        let mut find = |_: f32, _: &[TcbKey]| Some(1usize);
        let mut interp = |_: f32, _: &[TcbKey]| Vec3::new(1.0, 1.0, 1.0);
        let mut repair = |_: f32, _: f32, tan0: f32, _: f32, _: f32, tan1: f32, _: f32, _: f32| {
            (tan0, 7.0, 8.0, tan1)
        };
        let mut rel = || released = true;
        insert_tcb_key(
            &mut keys,
            1.0,
            [0, 0, 0],
            &mut find,
            &mut interp,
            &mut repair,
            &mut rel,
        )
    };
    assert!(ok && released);
    assert_eq!(keys.len(), 3);
    assert_eq!(keys[1].time, 1.0);
    assert_eq!(keys[1].pos, Vec3::new(1.0, 1.0, 1.0));
    assert_eq!(keys[1].in_tan, Vec3::new(7.0, 7.0, 7.0));
    assert_eq!(keys[1].out_tan, Vec3::new(8.0, 8.0, 8.0));
}

#[test]
fn registration_rows() {
    let mut row = KeyOpRow::default();
    register_float_key_ops(&mut row);
    assert_eq!(row.slots[0], OpRef::FillDerived);
    assert_eq!(row.slots[6], OpRef::None);
    register_tcb_key_ops(&mut row);
    assert_eq!(row.slots[0], OpRef::FillDerivedB);
    assert_eq!(row.slots[6], OpRef::InsertTcbKey);
    register_curve_ops(&mut row);
    assert_eq!(row.slots[4], OpRef::HelperEqual);
    register_lin_pos_ops(&mut row);
    assert_eq!(row.slots[6], OpRef::InsertLinPosKey);
}

#[test]
fn invert_transform_sentinel() {
    let input = Transform {
        scale: -f32::MAX,
        rot: Vec4::new(0.0, -f32::MAX, 0.0, 1.0),
        pos: Vec3::new(-f32::MAX, 5.0, 6.0),
    };
    let mut out = Transform {
        scale: 9.0,
        rot: Vec4::new(9.0, 9.0, 9.0, 9.0),
        pos: Vec3::new(9.0, 9.0, 9.0),
    };
    let mut conj = |q: Vec4| q;
    invert_transform(&input, &mut out, &mut conj);
    assert_eq!(out.scale, -f32::MAX);
    assert_eq!(out.rot.y, -f32::MAX);
    // Only pos.x is written in the sentinel branch.
    assert_eq!(out.pos, Vec3::new(-f32::MAX, 9.0, 9.0));

    let input2 = Transform {
        scale: 2.0,
        rot: Vec4::new(1.0, 2.0, 3.0, 4.0),
        pos: Vec3::new(1.0, -2.0, 3.0),
    };
    invert_transform(&input2, &mut out, &mut conj);
    assert_eq!(out.scale, 0.5);
    assert_eq!(out.pos, Vec3::new(-1.0, 2.0, -3.0));
}

#[test]
fn scalar_spline_and_tangents() {
    let mut key = ScalarTcbKey {
        value: 10.0,
        tension: 0.0,
        continuity: 0.0,
        bias: 0.0,
        ds: 0.0,
        dd: 0.0,
    };
    compute_scalar_tcb_tangents(&mut key, 4.0, 16.0, 2.0, 2.0);
    // om_tension=0.5, a=b=0.5, adj=2/4=0.5; ds = 0.5*6 + 0.5*6 = 6 -> *2*0.5 = 6
    assert_eq!(key.ds, 6.0);
    assert_eq!(key.dd, 6.0);

    let mut keys: Vec<ScalarSplineKey> = (0..3)
        .map(|i| ScalarSplineKey {
            time: i as f32,
            key: ScalarTcbKey {
                value: (i * i) as f32,
                ..Default::default()
            },
        })
        .collect();
    scalar_spline_pass(&mut keys);
    assert_eq!(keys.len(), 3);
}

#[test]
fn fix_rotation_keys_clamps() {
    // Two keys, stride 8: time + rotation.x at +4.
    let mut buf = Vec::new();
    for (t, x) in [(0.0f32, 2.5f32), (1.0, -3.0)] {
        buf.extend_from_slice(&t.to_le_bytes());
        buf.extend_from_slice(&x.to_le_bytes());
    }
    let mut fixed: Vec<(usize, usize)> = Vec::new();
    {
        let mut fix = |_: &mut [u8], a: usize, b: usize| fixed.push((a, b));
        fix_rotation_keys(&mut buf, 2, 8, &mut fix);
    }
    assert_eq!(fixed, vec![(8, 0)]);
    let x0 = f32::from_le_bytes(buf[4..8].try_into().unwrap());
    let x1 = f32::from_le_bytes(buf[12..16].try_into().unwrap());
    assert_eq!(x0, 1.0);
    assert_eq!(x1, -1.0);
}

#[test]
fn sparse_array_assign_counts() {
    let mut slots = [0u32; 4];
    let mut array = SparseObjectArray::default();
    let mut globals = SparseArrayGlobals::default();
    let mut registered = 0;
    let mut dec = |_| 1i32;
    let mut del = |_| {};
    let mut inc = |_| {};
    {
        let mut reg = || registered += 1;
        sparse_array_assign(
            &mut slots,
            &mut array,
            &mut globals,
            2,
            55,
            &mut reg,
            &mut dec,
            &mut del,
            &mut inc,
        );
    }
    assert_eq!(registered, 1);
    assert_eq!(globals.init_word & 1, 1);
    assert_eq!(array.max_index, 3);
    assert_eq!(array.element_count, 1);
    assert_eq!(slots[2], 55);
}
