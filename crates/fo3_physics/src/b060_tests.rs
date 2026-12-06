//! B060 下書きのテスト（期待値はトレース由来の独立リテラル）。
#[cfg(test)]
mod tests {
    use fo3_gamebryo_core::b060_path::*;
    use fo3_gamebryo_core::b060_path2::*;
    use fo3_gamebryo_core::b060_path3::*;
    use crate::b060_staging_ba::*;
    use crate::b060_staging_da::*;
    use crate::b060_staging_da2::*;
    use crate::b060_staging_dc::*;
    use std::cell::Cell;

    #[test]
    fn channel_index_values() {
        assert_eq!(channel_index(0), 1);
        assert_eq!(channel_index(1), 0);
        assert_eq!(channel_index(2), 6);
        assert_eq!(channel_index(7), 6);
    }

    #[test]
    fn shell_accessors() {
        let s = PathShell {
            slot0: Some(ChannelData { value_at_08: 11, value_at_0c: 12, value_at_10: 13, byte_at_14: 14 }),
            slot1: None,
        };
        assert_eq!(s.channel_value_at_08(0), 11);
        assert_eq!(s.channel_value_at_08(1), 0);
        assert_eq!(s.channel_value_at_08(5), 0);
        assert_eq!(s.value_by_index(0), 13);
        assert_eq!(s.value_at_0c(0), 12);
        assert_eq!(s.byte_by_index(0), 14);
        assert_eq!(s.byte_by_index(1), 0);
    }

    #[test]
    fn destroy_if_odd_order() {
        let log = Cell::new(0);
        let deleted = destroy_if_odd(3, || log.set(1), || log.set(2));
        assert!(deleted);
        assert_eq!(log.get(), 2);
        assert!(!destroy_if_odd(4, || {}, || panic!("must not delete")));
    }

    #[test]
    fn range_expand_and_sentinel() {
        assert_eq!(compute_range(10.0, 20.0, 3, Some(5.0), Some(25.0), 1.0, 2.0), (5.0, 25.0));
        assert_eq!(compute_range(10.0, 20.0, 0, Some(5.0), Some(25.0), 1.0, 2.0), (10.0, 20.0));
        assert_eq!(compute_range(10.0, 20.0, 3, Some(1.0), Some(30.0), 1.0, 30.0), (0.0, 0.0));
        assert_eq!(compute_range(10.0, 20.0, 3, None, Some(25.0), 1.0, 2.0), (10.0, 20.0));
    }

    #[test]
    fn find_key_pair_time_scan() {
        let times = [0.0, 1.0, 2.0, 4.0];
        let mut cache = 0u32;
        let eval = |_: u32, _: u32, _: f32| 0.0;
        let sl = |_: u32, _: u32, _: f32| 1.0;
        assert_eq!(find_key_pair(0.0, &times, &mut cache, false, &[], 0.0, &eval, &sl, 0.001), (0, 1, 0.0));
        assert_eq!(find_key_pair(9.0, &times, &mut cache, false, &[], 0.0, &eval, &sl, 0.001), (2, 3, 1.0));
        let r = find_key_pair(3.0, &times, &mut cache, false, &[], 0.0, &eval, &sl, 0.001);
        assert_eq!(r, (2, 3, 0.5));
    }

    #[test]
    fn find_key_pair_distance_cases() {
        let lengths = [0.0, 10.0, 30.0, 60.0];
        let eval = |_: u32, _: u32, l: f32| l * 20.0;
        let sl = |_: u32, _: u32, _: f32| 20.0;
        assert_eq!(find_key_pair_by_distance(0.0, &lengths, 60.0, &eval, &sl, 0.001), (0, 1, 0.0));
        assert_eq!(find_key_pair_by_distance(1.0, &lengths, 60.0, &eval, &sl, 0.001), (2, 3, 1.0));
        let (i1, i2, local) = find_key_pair_by_distance(0.5, &lengths, 60.0, &eval, &sl, 0.001);
        assert_eq!((i1, i2), (1, 2));
        assert!((local - 1.0).abs() < 0.01);
        let (a, b, c) = find_key_pair_by_distance(1.5, &lengths, 60.0, &eval, &sl, 0.001);
        assert_eq!((a, b), (1, 2));
        assert!((c - 1.0).abs() < 0.01);
    }

    #[test]
    fn stream_roundtrip_order() {
        let data = PathStreamData { channel: 0x0201, value38: 3, value28: 4, value2c: 5, channel30: 6 };
        let mut bytes = Vec::new();
        let mut links = 0;
        write_path_stream(&data, &mut |b| bytes.extend_from_slice(b), &mut || links += 1);
        assert_eq!(links, 2);
        assert_eq!(bytes.len(), 16);
        let mut pos = 0usize;
        let mut read_bytes = 0usize;
        let mut link_reads = 0;
        let got = read_path_stream(
            &mut |n| {
                let v = bytes[pos..pos + n].to_vec();
                pos += n;
                v
            },
            &mut || link_reads += 1,
            &mut read_bytes,
        );
        assert_eq!(got, data);
        assert_eq!(read_bytes, 16);
        assert_eq!(link_reads, 2);
    }

    #[test]
    fn new_interpolator_defaults() {
        let s = new_path_interpolator(true, false);
        assert_eq!(s.total_length, -1.0);
        assert_eq!(s.last_value, -f32::MAX);
        assert_eq!(s.point_count, 1);
        assert_eq!(s.flags, 3);
        assert_eq!(s.previous_time, 0.0);
    }

    #[test]
    fn table_and_gate() {
        assert_eq!(table_value(1), 1);
        assert_eq!(table_value(2), 0);
        assert_eq!(table_value(5), 6);
        assert_eq!(table_value(11), 10);
        assert_eq!(evaluate_gate(true, false), 1);
        assert_eq!(evaluate_gate(false, false), 0);
        assert_eq!(evaluate_gate(false, true), 1);
    }

    #[test]
    fn scaled_and_curve() {
        let mut v = ScaledValue::default();
        assert!(update_scaled_value(&mut v, 8.0, 2.0, 3.0));
        assert_eq!(v.scaled, 12.0);
        let curve = [
            CurvePoint { cumulative: 0.25, value: 0.1 },
            CurvePoint { cumulative: 0.75, value: 0.4 },
            CurvePoint { cumulative: 1.0, value: 0.9 },
        ];
        // rand 0.6: first cum >= 0.6 is index1 (0.75) -> value of index0 = 0.1; 0.1*10+100=101
        assert_eq!(sample_curve(0.6, &curve, 100.0, 10.0), 101.0);
        // rand 0.4 (<0.5): r=0.6 -> same index -> 1-0.1=0.9; 0.9*10+100=109
        assert_eq!(sample_curve(0.4, &curve, 100.0, 10.0), 109.0);
    }

    #[test]
    fn float_bits_and_fallback() {
        assert_eq!(float_from_shifted_bits(0), 1.0);
        assert_eq!(float_from_shifted_bits(8).to_bits(), 1.0f32.to_bits() | (8 << 28));
        assert_eq!(fallback_one(0), 1);
        assert_eq!(fallback_one(-7), -7);
    }

    #[test]
    fn radix_sort_orders() {
        let mut recs: Vec<RadixRecord> = [5u32, 1, 300, 2, 65536, 0]
            .iter()
            .enumerate()
            .map(|(i, &k)| RadixRecord { key: k, value: i as u32 })
            .collect();
        let mut scratch = vec![RadixRecord::default(); recs.len()];
        radix_sort(&mut recs, &mut scratch);
        let keys: Vec<u32> = recs.iter().map(|r| r.key).collect();
        assert_eq!(keys, vec![0, 1, 2, 5, 300, 65536]);
    }

    #[test]
    fn duplicates_and_transform() {
        assert_eq!(check_duplicate_values(&[1, 2, 1]), 1);
        assert_eq!(check_duplicate_values(&[1, 2, 3]), 0);
        let t = transform_values(&[0, -1, 2, 99, 0, -1, 2], 42);
        assert_eq!(t.fields[3], 42);
        assert_eq!(t.fields[0], transform_expected(0));
        assert_eq!(t.fields[4], transform_expected(0) + 1);
    }

    fn transform_expected(v: i32) -> i32 {
        (((v >> 31) | (0x8000_0001u32 as i32)) ^ v) >> 1
    }

    #[test]
    fn mask_bits_cases() {
        let mut m = 0u32;
        set_mask_bits(&mut m, 0, 0);
        assert_eq!(m, 0);
        // key 0 -> s=0,u=0,x=1,y=1,z=1; flag=1: cell y+2z=3 -> bit 1<<(2*3)=64
        set_mask_bits(&mut m, 0, 1);
        assert_eq!(m, 64);
        // 再度呼ぶと bit*2 側は未設定のためもう一度加わる（トレースどおりの挙動）
        set_mask_bits(&mut m, 0, 1);
        assert_eq!(m, 128);
        let mut m2 = 0u32;
        update_axis_mask(&mut m2, 0);
        // axis0, bits0 -> x=y=z=1, cell=1+2=3 -> 64
        assert_eq!(m2, 64);
    }

    #[test]
    fn sign_and_max() {
        assert_eq!(get_sign_mask(&[-1.0, 2.0, -3.0, 4.0], 0), (0b101 << 4));
        assert_eq!(get_sign_mask(&[1.0, 2.0, 3.0, 4.0], 0x8000_0000), 8);
        assert_eq!(find_max_component(&[1.0, 3.0, 2.0]), (1, 0x20));
        assert_eq!(find_max_component(&[5.0, 3.0, 9.0]), (2, 0x40));
        assert_eq!(find_max_component(&[5.0, 3.0, 2.0]), (0, 0x10));
    }

    #[test]
    fn mode_and_unit_init() {
        let m0 = mode_init(0, 10, 20, 30);
        assert_eq!((m0.vtable_id, m0.field08, m0.field04), (20, 10, 1000));
        let m1 = mode_init(1, 10, 20, 30);
        assert_eq!((m1.vtable_id, m1.field08), (30, 30));
        let m9 = mode_init(9, 10, 20, 30);
        assert_eq!(m9.vtable_id, 10);
        assert_eq!(unit_init(7.0), [1.0, 1.0, 1.0, 1.0, 1.0, 7.0]);
        assert_eq!(size8_init(), (8, 8));
    }

    #[test]
    fn factor_tridiagonal_values() {
        // diag=10, non_diag=2, cfm=0: row0 diag=10 upper=0.2; row1 diag=10-2*0.2=9.6 upper=0
        let t = factor_tridiagonal(2, 0.0, &|_| 10.0, &|_| 2.0);
        assert_eq!(t[0].lower, 0.0);
        assert!((t[0].diag - 10.0).abs() < 1e-6);
        assert!((t[0].upper - 0.2).abs() < 1e-6);
        assert!((t[1].lower - 2.0).abs() < 1e-6);
        assert!((t[1].diag - 9.6).abs() < 1e-5);
        assert_eq!(t[1].upper, 0.0);
    }

    #[test]
    fn schema_size_formula() {
        let sizes = SchemaSizes { jacobian: 10, triple: 12, float_size: 4, accumulator_offset: 4, schema: 20 };
        let r = build_schema(2, 1.0, 2.0, 0.0, 0.0, sizes, &[7, 8, 9], |a| a + 1.0, |b| b * 2.0, &|_| 10.0, &|_| 2.0);
        // (2*(10+12+4+4)+20+4+4+15)&!15 = (60+43)=103 -> 96
        assert_eq!(r.schema_size, 96);
        assert_eq!(r.kind, 0x1a);
        assert_eq!(r.accumulators, vec![7, 8, 9]);
        assert_eq!(r.tau, 2.0);
        assert_eq!(r.damping, 4.0);
    }

    #[test]
    fn six_values_kind3() {
        let a = ObjA { kind: 3, f0c: 1.0, f10: 2.0, u14: 0.5, f18: 0.25, ..Default::default() };
        let b = ObjB { f00: 4.0, f0c: 3.0, f10: 5.0, f14: 7.0, p4: [2.0, 0.0, 0.0] };
        let mut out = [0.0; 6];
        compute_six_values(&a, &b, &mut out, &|_, _, _| panic!("no delegate"));
        // recip=0.25, P=2: t18=clamp(0.5*4*0.25=0.5)=0.5, s0=clamp(2*0.25*0.25=0.125)
        assert_eq!(out, [12.0, 0.0, 2.0, 1.0, 0.5, 0.125]);
    }

    #[test]
    fn blend_rows_select() {
        let mut c = [[0.0; 4]; 3];
        let mut o = [[9.0; 4]; 3];
        let b = [[1.0; 4]; 3];
        let a = [[2.0; 4]; 3];
        blend_rows(&b, &a, &mut c, &mut o, [3.0; 4], [4.0; 4], [f32::from_bits(0xffff_ffff); 4], [0.0; 4]);
        // value = 1*4+2*3=10; m1 all bits -> c=10; m2 zero -> o unchanged
        assert_eq!(c[0], [10.0; 4]);
        assert_eq!(o[0], [9.0; 4]);
    }

    #[test]
    fn sort_records_and_shape() {
        let mut recs = [[3, 0, 0, 0], [1, 0, 0, 0], [2, 0, 0, 0]];
        sort_records_by_key(&mut recs);
        assert_eq!(recs[0][0], 1);
        assert_eq!(recs[2][0], 3);
        let s = shape_holder(4, 5, 6);
        assert_eq!(s, ShapeHolder { flag: 6, shape: (4, 5, 2) });
    }

    #[test]
    fn tri_area_zero_and_plane() {
        let verts = [[0.0; 4]; 3];
        let recs = [TriRecord { i0: 0, i4: 1, i8: 2 }];
        assert_eq!(tri_area_sum(&verts, &recs, 3.0), 0.0);
        let (pt, _n, code) = plane_from_quad(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]], [0.0, 0.0, 1.0]);
        assert_eq!(pt, [0.0, 0.0, 0.0]);
        assert!((0..=7).contains(&code));
    }

    #[test]
    fn path_equals_cases() {
        let base = PathSnapshot {
            base_equal: true,
            path: None,
            pct: Some(true),
            lengths: Some(vec![1.0, 2.0]),
            total_length: 3.0,
            flags: 5,
            point_count: 2,
            previous_time: 0.5,
            last_percent: 0.25,
            last_index: 1,
        };
        assert!(path_equals(&base, &base.clone()));
        let mut other = base.clone();
        other.total_length = 4.0;
        assert!(!path_equals(&base, &other));
        let mut other2 = base.clone();
        other2.path = Some(true);
        assert!(!path_equals(&base, &other2));
    }

    #[test]
    fn construct_and_clone() {
        let c = construct_4080(77, || {});
        assert_eq!(c, Constructed { vtable_id: 77, field7c: 0, field58: 0x10, field1c: 3 });
        let v: Vec<i32> = clone_fog(|t: &mut Vec<i32>| t.push(5));
        assert_eq!(v, vec![5]);
    }
}
