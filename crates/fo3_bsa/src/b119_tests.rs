use crate::b119_core::*;
use crate::b119_misc::*;
use crate::b119_slice_ops::*;
use crate::b119_vec_ops::*;

#[test] fn t_lerp() { assert_eq!(lerp(6.0, 2.0, 0.25), 3.0); }
#[test] fn t_vec3_zero() { let mut v = Vec3 { x: 9.0, y: 9.0, z: 9.0 }; vec3_zero(&mut v); assert_eq!(v, Vec3::default()); }
#[test] fn t_data_type() {
    let mut f = [0u32; 256]; assert_eq!(detect_data_type(&f), 1);
    f[0] = 10; assert_eq!(detect_data_type(&f), 0);
    f[10] = 100; assert_eq!(detect_data_type(&f), 1);
}
#[test] fn t_flush16() {
    let mut s = DeflateBits { pending: vec![], bi_buf: 0x1234, bi_valid: 16, last_eob_len: 0 };
    flush_bits_06d0(&mut s); assert_eq!(s.pending, vec![0x34, 0x12]); assert_eq!((s.bi_buf, s.bi_valid), (0, 0));
    let mut s2 = DeflateBits { pending: vec![], bi_buf: 0xAB, bi_valid: 8, last_eob_len: 0 };
    flush_bits_06d0(&mut s2); assert_eq!(s2.pending, vec![0xAB]); assert_eq!(s2.bi_valid, 0);
    let mut s3 = DeflateBits { pending: vec![], bi_buf: 0xAB, bi_valid: 4, last_eob_len: 0 };
    flush_bits_06d0(&mut s3); assert!(s3.pending.is_empty());
}
#[test] fn t_flush0750() {
    let mut s = DeflateBits { pending: vec![], bi_buf: 0x123, bi_valid: 9, last_eob_len: 0 };
    flush_bits_0750(&mut s); assert_eq!(s.pending, vec![0x23, 0x01]);
}
#[test] fn t_stored() {
    let mut s = DeflateBits::default();
    stored_block_07d0(&mut s, &[0xAA, 0xBB], 1);
    assert_eq!(s.pending, vec![0x02, 0x00, 0xFD, 0xFF, 0xAA, 0xBB]); assert_eq!(s.last_eob_len, 8);
    let mut s2 = DeflateBits::default(); stored_block_07d0(&mut s2, &[0xAA], 0); assert_eq!(s2.pending, vec![0xAA]);
}
#[test] fn t_gen_codes() {
    let mut bl = [0u16; 16]; bl[1] = 1;
    let mut tree = vec![CtData { code: 0, len: 1 }, CtData { code: 0, len: 0 }];
    let mut rev = |code: u16, _len: u16| code;
    gen_codes_08d0(&mut tree, 1, &bl, &mut rev);
    assert_eq!(tree[0].code, 0);
}
#[test] fn t_level_index() {
    let mut g = || 0.5f32;
    assert_eq!(level_index(-1.0, &mut g, 10), 5);
    let mut g2 = || 0.0f32;
    assert_eq!(level_index(0.0, &mut g2, 10), 9);
    assert_eq!(level_index(1.0, &mut g2, 10), 0);
}
#[test] fn t_reader1a80() {
    let mut r = Reader1a80 { data: vec![0, 5], position: 0 };
    assert!(!reader_next_nonzero(&mut r)); assert_eq!(r.position, 1);
    assert!(reader_next_nonzero(&mut r));
}
#[test] fn t_readers() {
    let mut r = ByteReader { buf: 1.5f32.to_le_bytes().to_vec(), pos: 0, offset: 0, data: 0x11223344u32.to_le_bytes().to_vec() };
    assert_eq!(read_float_92a0(&mut r), 1.5); assert_eq!(r.pos, 4);
    assert_eq!(read_u32_92d0(&mut r), 0x11223344); assert_eq!(r.offset, 4);
    r.offset = 0; assert_eq!(read_u32_9300(&mut r), 0x11223344); assert_eq!(r.offset, 8);
    r.offset = 0; assert_eq!(read_i32_9380(&r), 0x11223344); assert_eq!(r.offset, 0);
}
#[test] fn t_color() {
    let c = ColorF { r: 1.0, g: 0.0, b: 0.0 };
    assert_eq!(pack_color_eba0(&c), 255u32.wrapping_sub(0x1000000));
}
#[test] fn t_angle_norm() {
    let a = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    assert_eq!(point_angle_a4e0(&a, &a), 0.0);
    let mut v = Vec3 { x: 3.0, y: 0.0, z: 4.0 }; normalize_95b0(&mut v);
    assert!((v.x - 0.6).abs() < 1e-6 && (v.z - 0.8).abs() < 1e-6);
}
#[test] fn t_backward_and_fill() {
    let mut d = [0i32; 3]; copy_backward_a390(&[1, 2, 3], &mut d); assert_eq!(d, [1, 2, 3]);
    let mut s = [0u16; 3]; copy_ushorts_f5b0(&mut s, 7); assert_eq!(s, [7, 7, 7]);
    let mut a = 1; let mut b = 2; swap_6600(&mut a, &mut b); assert_eq!((a, b), (2, 1));
}
#[test] fn t_values() {
    let v = ctor_d2f0(1.0, 2.0, 3.0, 4.0, 5.0); assert_eq!(v.count, 5); assert_eq!(v.fifth, 5.0);
    let mut o = ObjD290::default(); ctor_d290(&mut o, 9); assert_eq!(o.unk14, 5);
    let mut o2 = ObjD290::default(); ctor_d290(&mut o2, 3); assert_eq!(o2.unk14, 3);
}
#[test] fn t_vec_math() {
    assert_eq!(vec_add_d400(&[1.0, 2.0], &[10.0, 20.0, 30.0]), vec![11.0, 22.0]);
    assert_eq!(vec_sub_d4e0(&[10.0, 20.0], &[1.0, 2.0, 3.0]), vec![9.0, 18.0]);
    assert_eq!(vec_scale_d5c0(&[2.0, 3.0], 2.0), vec![4.0, 6.0]);
}
#[test] fn t_resize_push() {
    let mut v = vec![1, 2]; resize_pattern(&mut v, 4, &9); assert_eq!(v, vec![1, 2, 9, 9]);
    resize_pattern(&mut v, 1, &9); assert_eq!(v, vec![1]);
    let mut buf: Vec<i32> = Vec::new(); let mut calls = 0;
    {
        let mut ufill = |b: &mut Vec<i32>, val: &i32| { calls += 1; b.push(*val); };
        let mut ins = |b: &mut Vec<i32>, val: &i32| { b.push(*val); };
        push_back_pattern(&mut buf, 10, &5, &mut ufill, &mut ins);
    }
    assert_eq!(buf, vec![5]); assert_eq!(calls, 1);
}
#[test] fn t_misc_small() {
    assert_eq!(deref_or_zero(Some(&42)), 42); assert_eq!(deref_or_zero(None), 0);
    assert_eq!(triangle_count(9), 3);
    assert_eq!(branch_float_1440(Some(2.0), 3.0), 2.0); assert_eq!(branch_float_1440(None, 3.0), 3.0);
    assert_eq!(held_getter_1490(-3), -3); assert_eq!(held_getter_45c0(7), 7);
    assert_eq!(concat_3850("ab", "cd"), "abcd");
    assert_eq!(state_value_d670(0, 9), 0); assert_eq!(state_value_d670(1, 9), 9);
}
