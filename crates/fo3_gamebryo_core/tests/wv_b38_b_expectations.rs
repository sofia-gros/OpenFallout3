//! Trace expectations for wv_b38_b. Expected values are computed
//! from the canon traces/bodies alone.

use fo3_gamebryo_core::wv_b38_b::*;

#[test]
fn nan_inf_scan() {
    let mut r = 9u8;
    let mut v = [1.0f32; 12];
    has_no_nan_or_inf(&v, &mut r);
    assert_eq!(r, 1);
    v[5] = f32::INFINITY;
    has_no_nan_or_inf(&v, &mut r);
    assert_eq!(r, 0);
    v[5] = 1.0;
    v[0] = f32::NAN;
    has_no_nan_or_inf(&v, &mut r);
    assert_eq!(r, 0);
    // Negative infinity also has all exponent bits set.
    v[0] = 1.0;
    v[11] = f32::NEG_INFINITY;
    has_no_nan_or_inf(&v, &mut r);
    assert_eq!(r, 0);
}

#[test]
fn jacobian_reset() {
    let mut a: JacBlock = [[2.0, 3.0, 4.0]; 6];
    let mut b: JacBlock = [[5.0, 6.0, 7.0]; 6];
    // Flag byte zero: nothing changes.
    reset_jacobian_rows(0, true, &mut a, &mut b);
    assert_eq!(a[0], [2.0, 3.0, 4.0]);
    // flags & 3 only, both: A x zeroed with row3 x = 1; B x zeroed.
    reset_jacobian_rows(1, true, &mut a, &mut b);
    assert_eq!(a[0][0], 0.0);
    assert_eq!(a[3][0], 1.0);
    assert_eq!(a[0][1], 3.0);
    assert_eq!(b[2][0], 0.0);
    assert_eq!(b[3][0], 0.0);
    assert_eq!(b[0][1], 6.0);
    // flags & 0xc, not both: A y zeroed, row4 y = 1; B untouched.
    reset_jacobian_rows(4, false, &mut a, &mut b);
    assert_eq!(a[1][1], 0.0);
    assert_eq!(a[4][1], 1.0);
    assert_eq!(b[1][1], 6.0);
    // flags & 0x30, both: z zeroed, A row5 z = 1.
    reset_jacobian_rows_twin(0x10, true, &mut a, &mut b);
    assert_eq!(a[5][2], 1.0);
    assert_eq!(a[0][2], 0.0);
    assert_eq!(b[5][2], 0.0);
}

#[test]
fn transpose() {
    let m: [f32; 16] = [
        0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
    ];
    let mut d = [0.0f32; 16];
    copy_transposed_matrix(&mut d, &m);
    assert_eq!(
        d,
        [0.0, 4.0, 8.0, 12.0, 1.0, 5.0, 9.0, 13.0, 2.0, 6.0, 10.0, 14.0, 3.0, 7.0, 11.0, 15.0]
    );
}

#[test]
fn clip_edges_cases() {
    // d = (+, -, +): crossings at prev=0 (d[2]>0 to d[0]>0? no) --
    // walk: i=0, prev=2: d[2]=1, d[0]=1: product > 0, no.
    // i=1, prev=0: d[0]=1, d[1]=-1: mask |= 1; ratio = 1/(1-(-1)) = 0.5 -> t[0].
    // i=2, prev=1: d[1]=-1, d[2]=1: mask |= 2; ratio = -1/(-1-1) = 0.5 -> t[1].
    // mask = 3: edges (0, t0), (1, t1); side = d[1] = -1; -1 * 1 < 0 -> swap.
    let mut e = [ClipEdge::default(); 2];
    let mask = clip_signed_edges(&[1.0, -1.0, 1.0], &mut e, 1.0);
    assert_eq!(mask, 3);
    assert_eq!(e[0], ClipEdge { index: 1, t: 0.5 });
    assert_eq!(e[1], ClipEdge { index: 0, t: 0.5 });
    // All positive: mask 0 -> default resets to 0, edges untouched.
    let mut e2 = [ClipEdge { index: 9, t: 9.0 }; 2];
    assert_eq!(clip_signed_edges(&[1.0, 2.0, 3.0], &mut e2, 1.0), 0);
    assert_eq!(e2[0].index, 9);
    // d = (-, +, +): i=0 prev=2: d[2]=1,d[0]=-2 no sign change (product<0? -2*1=-2 <=0 and != -> yes!)
    // d[2]=1 != d[0]=-2 and 1 * -2 <= 0 -> mask |= 4; ratio = 1/(1-(-2)) = 1/3 -> t[2].
    // i=1 prev=0: -2 vs 3: mask |= 1; ratio = -2/(-2-3) = 0.4 -> t[0].
    // i=2 prev=1: 3 vs 1: no. mask = 5: edges (2, t2), (0, t0); side = d[0] = -2; -2*1<0 -> swap.
    let mut e3 = [ClipEdge::default(); 2];
    let mask3 = clip_signed_edges(&[-2.0, 3.0, 1.0], &mut e3, 1.0);
    assert_eq!(mask3, 5);
    assert_eq!(e3[0].index, 0);
    assert!((e3[0].t - 0.4).abs() < 1e-6);
    assert_eq!(e3[1].index, 2);
    assert!((e3[1].t - 1.0 / 3.0).abs() < 1e-6);
}

#[test]
fn relative_velocity() {
    // A: linear (1,0,0), no angular. B: zero. Center both origin.
    // Contact at origin, normal (1,0,0): relative = (1,0,0) -> 1.
    let a = VelocityBody { linear: [1.0, 0.0, 0.0, 0.0], angular: [0.0; 4] };
    let b = VelocityBody::default();
    let v = relative_velocity_at_contact(
        &a,
        &b,
        &[0.0; 4],
        &[0.0; 4],
        &[0.0; 4],
        &[1.0, 0.0, 0.0, 0.0],
    );
    assert_eq!(v, 1.0);
    // A angular (0,0,1), contact at (1,0,0) rel to center origin:
    // arm = (1,0,0); cross(ang, arm) = (0*0-1*0, 1*1-0*0, 0) = (0,1,0).
    // Normal (0,1,0) -> 1.
    let a2 = VelocityBody { linear: [0.0; 4], angular: [0.0, 0.0, 1.0, 0.0] };
    let v2 = relative_velocity_at_contact(
        &a2,
        &b,
        &[0.0; 4],
        &[0.0; 4],
        &[1.0, 0.0, 0.0, 0.0],
        &[0.0, 1.0, 0.0, 0.0],
    );
    assert_eq!(v2, 1.0);
}

#[test]
fn combine_terms() {
    let j = JacScales { m0: [2.0; 4], m1: [3.0; 4] };
    let a = [[10.0, 0.0, 0.0, 0.0], [1.0, 1.0, 1.0, 1.0]];
    let b = [[4.0, 0.0, 0.0, 0.0], [1.0, 2.0, 3.0, 4.0]];
    let mut out = [0.0f32; 4];
    combine_jacobian_terms(&j, &a, &b, &|d| d, &mut out);
    // d = (6,0,0,0); lb = 3*b1 = (3,6,9,12); la = 2*a1 = (2,2,2,2);
    // lin = la - lb = (-1,-4,-7,-10); out = lin + d = (5,-4,-7,-10).
    assert_eq!(out, [5.0, -4.0, -7.0, -10.0]);
}

#[test]
fn bit_scan() {
    // Expected values computed by an independent simulation of the
    // trace's u16/i32 shift stages.
    assert_eq!(leading_bit_scan(0), 16);
    assert_eq!(leading_bit_scan(1), 15);
    assert_eq!(leading_bit_scan(2), 14);
    assert_eq!(leading_bit_scan(255), 8);
    assert_eq!(leading_bit_scan(256), 7);
    assert_eq!(leading_bit_scan(4096), 3);
    assert_eq!(leading_bit_scan(16384), 1);
    assert_eq!(leading_bit_scan(65535), 0);
    assert_eq!(leading_bit_scan(65536), 16);
}

#[test]
fn vec16_block() {
    let src: [[u32; 4]; 6] = [
        [0, 0, 0, 0],
        [1, 1, 1, 1],
        [2, 2, 2, 2],
        [3, 3, 3, 3],
        [4, 4, 4, 4],
        [5, 5, 5, 5],
    ];
    let mut out = [Pair8Header::default(); 2];
    let mut dst = [[0u32; 4]; 8];
    let r = copy_vec16_block(&mut out, 1, &src, 2, &mut dst, 3);
    assert_eq!(r, 4);
    assert_eq!(out[1], Pair8Header { key: 2, array_length: 3 });
    assert_eq!(dst[2], [2, 2, 2, 2]);
    assert_eq!(dst[3], [3, 3, 3, 3]);
    assert_eq!(dst[4], [4, 4, 4, 4]);
    assert_eq!(dst[5], [0, 0, 0, 0]);
}

