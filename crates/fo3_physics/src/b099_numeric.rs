//! 数値計算系の下書き。
use crate::b099_accessors::Vec4f;

// 行9: 12 成分すべてについて指数ビットが全 1 でないことを調べる。
pub fn has_no_nan_or_inf(values: &[f32; 12], result: &mut u8) {
    for i in 0..12 {
        let f = values[i];
        let bits = f.to_bits();
        if (bits & 0x7f80_0000) == 0x7f80_0000 {
            *result = 0;
            return;
        }
    }
    *result = 1;
}

/// Jacobian 行 (x/y/z 成分)。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct JacRow { pub x: f32, pub y: f32, pub z: f32 }
/// Jacobian ブロック (6 行)。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct JacBlock { pub rows: [JacRow; 6] }

// 行129 / 行490: フラグ群ごとに A をゼロ化し対角 1 を置き、both なら B もゼロ化する。
pub fn reset_jacobian_rows(flags: &u8, both: bool, a: &mut JacBlock, b: &mut JacBlock) {
    if *flags != 0 {
        if *flags & 3 != 0 {
            for i in 0..6 { a.rows[i].x = 0.0; }
            a.rows[3].x = 1.0;
            if both { for i in 0..6 { b.rows[i].x = 0.0; } }
        }
        if *flags & 0xc != 0 {
            for i in 0..6 { a.rows[i].y = 0.0; }
            a.rows[4].y = 1.0;
            if both { for i in 0..6 { b.rows[i].y = 0.0; } }
        }
        if *flags & 0x30 != 0 {
            for i in 0..6 { a.rows[i].z = 0.0; }
            a.rows[5].z = 1.0;
            if both { for i in 0..6 { b.rows[i].z = 0.0; } }
        }
    }
}

// 行132 / 行530: 整数ハッシュ状の乱数。スケール定数はシーム引数。
pub fn va_00df9ae0(state: u32, scale_seam: f64) -> f32 {
    let mut t: u32 = 0x3039u32.wrapping_sub(state.wrapping_mul(0x3e39_b193));
    t &= 0x7fff_ffff;
    ((t as i32 as f64) * scale_seam) as f32
}

// 行133 / 行532: t をシーム (上の関数) から得て (t + a) * (b - a) を 3 成分へ書く。
pub fn write_float_to_vector(a_in: f32, b: f32, out: &mut [f32], rng: &mut dyn FnMut() -> f32) {
    let t = rng();
    let a = (t + a_in) * (b - a_in);
    out[0] = a;
    out[1] = a;
    out[2] = a;
}

/// 距離フィールドを持つエントリ。
#[derive(Clone, Copy)]
pub struct NearEntry { pub distance: f32 }
// 行135: entries[0] を初期最良とし、残りを後ろから走査して最小距離の添字を返す。
pub fn get_nearest_entry(entries: &[NearEntry]) -> usize {
    let mut best = 0usize;
    let mut best_dist = entries[0].distance;
    let mut i: i32 = entries.len() as i32 - 2;
    let mut e = 0usize;
    while i >= 0 {
        e += 1;
        let d = entries[e].distance;
        if d < best_dist { best_dist = d; best = e; }
        i -= 1;
    }
    best
}

// 行482: 転置コピー。トレースの格納順そのままで書く。
pub fn copy_transposed_matrix(dst: &mut [f32; 16], m: &[f32; 16]) {
    dst[0] = m[0]; dst[5] = m[5]; dst[10] = m[10]; dst[15] = m[15];
    dst[1] = m[4]; dst[4] = m[1]; dst[2] = m[8]; dst[8] = m[2];
    dst[3] = m[12]; dst[12] = m[3]; dst[6] = m[9]; dst[9] = m[6];
    dst[7] = m[13]; dst[13] = m[7]; dst[11] = m[14]; dst[14] = m[11];
}

/// 辺 (軸添字とパラメータ)。
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Edge { pub axis: i32, pub t: f32 }
// 行484: 符号変化のある辺を数える。クランプはシーム。
// 注意: トレースの swap はローカル変数同士のみで apEdges へは書き戻されないため、そのまま再現する。
pub fn va_00de9bd0(d: &[f32; 3], edges: &mut [Edge; 2], orientation: f32, clamp: &mut dyn FnMut(f32) -> f32) -> i32 {
    let mut t = [0.0f32; 3];
    let mut ratio;
    let mut mask: i32 = 0;
    let mut prev = 2usize;
    for i in 0..3usize {
        if d[prev] != d[i] && d[prev] * d[i] <= 0.0 {
            mask |= 1 << prev;
            ratio = d[prev] / (d[prev] - d[i]);
            t[prev] = clamp(ratio);
        }
        prev = i;
    }
    match mask {
        6 => {
            let first = Edge { axis: 1, t: t[1] };
            edges[0] = first;
            edges[1] = Edge { axis: 2, t: t[2] };
            let side = d[2];
            if side * orientation < 0.0 {
                let mut a = edges[0]; let mut b = edges[1];
                let tmp = a; a = b; b = tmp;
                let _ = (a, b);
            }
        }
        5 => {
            let first = Edge { axis: 2, t: t[2] };
            edges[0] = first;
            edges[1] = Edge { axis: 0, t: t[0] };
            let side = d[0];
            if side * orientation < 0.0 {
                let mut a = edges[0]; let mut b = edges[1];
                let tmp = a; a = b; b = tmp;
                let _ = (a, b);
            }
        }
        3 => {
            let first = Edge { axis: 0, t: t[0] };
            edges[0] = first;
            edges[1] = Edge { axis: 1, t: t[1] };
            let side = d[1];
            if side * orientation < 0.0 {
                let mut a = edges[0]; let mut b = edges[1];
                let tmp = a; a = b; b = tmp;
                let _ = (a, b);
            }
        }
        _ => { mask = 0; }
    }
    mask
}

// 行503: 16 ビット値の先行ゼロ数え上げ系ビット演算。トレースの各ステップをそのまま写す。
pub fn va_00df3250(arg: i32) -> i32 {
    let mut edx: u32 = arg as u32;
    let mut t: u16 = edx as u16;
    let mut eax: i32 = (((t as i32) - 0x100) >> 16) & 8;
    edx <<= eax as u32;
    t = edx as u16;
    let mut ecx: i32 = (((t as i32) - 0x1000) >> 16) & 4;
    edx <<= ecx as u32;
    eax += ecx;
    t = edx as u16;
    ecx = (((t as i32) - 0x4000) >> 16) & 2;
    edx <<= ecx as u32;
    eax += ecx;
    t = edx as u16;
    ecx = (t >> 14) as i32;
    let mut edx2: i32 = ecx;
    edx2 >>= 1;
    edx2 = !edx2;
    edx2 &= ecx;
    eax -= edx2;
    eax + 2
}

/// 行504 の出力ペア。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Pair8 { pub key: u32, pub array_length: i32 }
/// 16 バイトベクトル源。
#[derive(Clone, Copy, Default)]
pub struct Vec16 { pub u: [u32; 4] }
// 行504: src+n から count 個を 128 ビット塊として dst+n へコピーし、2*count-2 を返す。
pub fn va_00df3330(out: &mut [Pair8], src: &[Vec16], dst: &mut [[u32; 4]], index: usize, n: usize, count: i32) -> i32 {
    let mut s = n;
    out[index].key = (n as u32) & 0x7fff_ffff;
    out[index].array_length = count;
    for i in 0..count as usize {
        let t = src[s].u;
        dst[n + i] = t;
        s += 1;
    }
    count + count - 2
}

// 行491: 2 物体の接触点相対速度の法線成分。各物体の点速度はシーム。
pub fn va_00df2510(
    point_velocity_a: &mut dyn FnMut() -> Vec4f,
    point_velocity_b: &mut dyn FnMut() -> Vec4f,
    normal: &Vec4f,
) -> f32 {
    let va = point_velocity_a();
    let vb = point_velocity_b();
    let rel = Vec4f { x: va.x - vb.x, y: va.y - vb.y, z: va.z - vb.z, w: va.w - vb.w };
    rel.x * normal.x + rel.y * normal.y + rel.z * normal.z
}

// 行506: Jacobian を使った相対ベクトル合成。回転逆変換とスカラ乗算はシーム。
pub fn va_00df5e80(
    a: &[Vec4f; 2], b: &[Vec4f; 2],
    rot_inv_dir: &mut dyn FnMut(&Vec4f) -> Vec4f,
    mul3_m1: &mut dyn FnMut(&Vec4f) -> Vec4f,
    mul3_m0: &mut dyn FnMut(&Vec4f) -> Vec4f,
) -> Vec4f {
    let d = Vec4f { x: a[0].x - b[0].x, y: a[0].y - b[0].y, z: a[0].z - b[0].z, w: a[0].w - b[0].w };
    let ang = rot_inv_dir(&d);
    let lb = mul3_m1(&b[1]);
    let la = mul3_m0(&a[1]);
    let lin = Vec4f { x: la.x - lb.x, y: la.y - lb.y, z: la.z - lb.z, w: la.w - lb.w };
    Vec4f { x: lin.x + ang.x, y: lin.y + ang.y, z: lin.z + ang.z, w: lin.w + ang.w }
}

// 行507: 慣性ホルダの水平加算。回転逆変換はシーム、残りはトレース順の成分演算。
pub fn va_00df6380(
    inv_mass: &Vec4f, max_const_seam: &Vec4f,
    pair_a: &Vec4f, pair_b: &Vec4f,
    rot_inv_dir: &mut dyn FnMut(&Vec4f) -> Vec4f,
) -> f32 {
    let mut v = rot_inv_dir(pair_b);
    let d = Vec4f { x: inv_mass.x.max(max_const_seam.x), y: inv_mass.y.max(max_const_seam.y), z: inv_mass.z.max(max_const_seam.z), w: inv_mass.w.max(max_const_seam.w) };
    let mut inv = Vec4f { x: 1.0 / d.x, y: 1.0 / d.y, z: 1.0 / d.z, w: 1.0 / d.w };
    v = Vec4f { x: v.x * v.x, y: v.y * v.y, z: v.z * v.z, w: v.w * v.w };
    v = Vec4f { x: v.x * inv.x, y: v.y * inv.y, z: v.z * inv.z, w: v.w * inv.w };
    let mut lin = Vec4f { x: pair_a.x * pair_a.x, y: pair_a.y * pair_a.y, z: pair_a.z * pair_a.z, w: pair_a.w * pair_a.w };
    inv = Vec4f { x: inv.w, y: inv.w, z: inv.w, w: inv.w }; // shuffle 0xff
    inv = Vec4f { x: inv.x, y: inv.x, z: inv.x, w: inv.x }; // shuffle 0
    lin = Vec4f { x: lin.x * inv.x, y: lin.y * inv.y, z: lin.z * inv.z, w: lin.w * inv.w };
    lin = Vec4f { x: lin.x + v.x, y: lin.y + v.y, z: lin.z + v.z, w: lin.w + v.w };
    lin.x + lin.y + lin.z
}
