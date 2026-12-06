//! 形状生成系（子配列コピー、部分形状コピー、境界再計算）。
use crate::b097_vec4::V4;

/// VA 009e4220: 子ポインタ列コピー後の参照加算と恒等判定。
/// 確保はシーム（戻り値の列を受け取る）。delta と epsilon の比較で m_18 を決める。
pub fn f009e4220_flag(v: V4, identity_seam: V4) -> bool {
    let delta = V4::new(
        (v.x - identity_seam.x).abs(),
        (v.y - identity_seam.y).abs(),
        (v.z - identity_seam.z).abs(),
        (v.w - identity_seam.w).abs(),
    );
    let mask = (if delta.x <= 0.001 { 8 } else { 0 })
        | (if delta.y <= 0.001 { 4 } else { 0 })
        | (if delta.z <= 0.001 { 2 } else { 0 })
        | (if delta.w <= 0.001 { 1 } else { 0 });
    (mask & 0xe) != 0xe
}

/// VA 009e4220 のスカラー初期化値。
pub fn f009e4220_scalars() -> (u8, u8, i32, u8, u8, i32, i32, V4, bool) {
    (1, 1, 0, 0, 1, 0, 0, V4::new(0.0, 0.0, 0.0, 1.0), false)
}

/// VA 009e43d0: アクティブな項目のみ参照を増やす＋恒等判定マスク。
pub fn f009e43d0(active: &[bool], refs: &mut [i32], v: V4, identity_seam: V4) -> (bool, i32) {
    for (i, a) in active.iter().enumerate() {
        if *a {
            refs[i] += 1;
        }
    }
    let d = V4::new(
        (v.x - identity_seam.x).abs(),
        (v.y - identity_seam.y).abs(),
        (v.z - identity_seam.z).abs(),
        (v.w - identity_seam.w).abs(),
    );
    let mask = (if d.x <= 0.001 { 8 } else { 0 })
        | (if d.y <= 0.001 { 4 } else { 0 })
        | (if d.z <= 0.001 { 2 } else { 0 })
        | (if d.w <= 0.001 { 1 } else { 0 });
    ((mask & 0xe) != 0xe, mask)
}

/// VA 009e4660 の初期化レコード（スカラー部分）。
#[derive(Clone, Copy, Debug)]
pub struct Init4660 {
    pub unk68: u32,
    pub unk6c: i32,
    pub scale: V4,
    pub min_init: V4,
    pub zero4: V4,
    pub radius_value: f32,
    pub flag71: u8,
    pub flag7a: u8,
}

/// VA 009e4660 本体（スカラー初期化部分、ポインタ表はシーム）。
pub fn f009e4660(value: f32) -> Init4660 {
    Init4660 {
        unk68: 0x8000_0000,
        unk6c: 6,
        scale: V4::new(1.0, 1.0, 1.0, 1.0),
        min_init: V4::set_all(-3.40282e38),
        zero4: V4::default(),
        radius_value: value,
        flag71: 1,
        flag7a: 1,
    }
}

/// 部分形状の転置コピー用レコード（009e4720）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SubpartSrc {
    pub f: [f32; 16],
    pub material_index_type: i32,
}

/// VA 009e4720 のフィールド転置規則: 出力スロットへ入力の別オフセット値を写す写像を適用する。
/// 写像はトレース記載の対応（out.unk10<-in.unk1c 等）をインデックス表で表す。
pub fn f009e4720_map() -> [(usize, usize); 15] {
    // (出力スロット, 入力スロット) — トレースの代入順
    [
        (4, 7), (1, 8), (2, 9), (3, 10), (0, 12), (5, 13), (6, 14), (12, 0), (13, 1), (14, 2),
        (10, 3), (15, 4), (11, 5), (8, 6), (7, 11),
    ]
}

/// VA 009e4a80: materialIndexType が 0 の要素を 1 に直す走査＋最終 type=0xf。
pub fn f009e4a80(types1: &mut [i32], types2: &mut [i32], flag: i32) -> i32 {
    if flag != 0 {
        for t in types1.iter_mut() {
            if *t == 0 {
                *t = 1;
            }
        }
        for t in types2.iter_mut() {
            if *t == 0 {
                *t = 1;
            }
        }
    }
    0xf
}

/// VA 009e4c80: lo/hi と box の成分比較で境界を締め、ext/ctr を再計算する。
pub fn f009e4c80(ctr: &mut [f32; 4], ext: &mut [f32; 4], box8: [f32; 8], margin: f32) {
    let mut lo = [
        ctr[0] - ext[0],
        ctr[1] - ext[1],
        ctr[2] - ext[2],
        ctr[3] - ext[3],
    ];
    let mut hi = [
        ctr[0] + ext[0],
        ctr[1] + ext[1],
        ctr[2] + ext[2],
        ctr[3] + ext[3],
    ];
    let mut b = box8;
    for i in 0..4 {
        b[i] -= margin;
    }
    for i in 0..4 {
        b[i + 4] += margin;
    }
    for i in 0..4 {
        if !(lo[i] < b[i]) {
            lo[i] = b[i];
        }
    }
    for i in 0..4 {
        if !(hi[i] > b[i + 4]) {
            hi[i] = b[i + 4];
        }
    }
    for i in 0..4 {
        ext[i] = (hi[i] - lo[i]) * 0.5;
    }
    for i in 0..4 {
        ctr[i] = (hi[i] + lo[i]) * 0.5;
    }
}

/// VA 009e4ef0: 境界和集合から center/halfExtent を再計算する後半部。
pub fn f009e4ef0_recompute(
    center: &mut [f32; 4],
    half: &mut [f32; 4],
    bound_min: [f32; 4],
    bound_max: [f32; 4],
) {
    let mut mn = [
        center[0] - half[0],
        center[1] - half[1],
        center[2] - half[2],
        center[3] - half[3],
    ];
    let mut mx = [
        half[0] + center[0],
        half[1] + center[1],
        half[2] + center[2],
        half[3] + center[3],
    ];
    for j in 0..4 {
        if !(mn[j] < bound_min[j]) {
            mn[j] = bound_min[j];
        }
    }
    for j in 0..4 {
        if !(mx[j] > bound_max[j]) {
            mx[j] = bound_max[j];
        }
    }
    for j in 0..4 {
        half[j] = (mx[j] - mn[j]) * 0.5;
    }
    for j in 0..4 {
        center[j] = (mn[j] + mx[j]) * 0.5;
    }
}

/// VA 009e4ef0 前半: 非零フラグ要素の参照相当カウンタを増やす走査。
pub fn f009e4ef0_bump(flags: &[u8], counters: &mut [i32]) {
    for (i, f) in flags.iter().enumerate() {
        if *f != 0 {
            counters[i] += 1;
        }
    }
}
