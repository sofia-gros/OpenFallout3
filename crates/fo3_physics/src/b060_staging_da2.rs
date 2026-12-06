//! ステージング領域 DA の下書き（後半: 値変換・掃引衝突・マスク・幾何補助）。
//! 配置先: crates/fo3_physics/src/b060_staging_da2.rs

use super::b060_staging_da::{radix_sort, RadixRecord, V3};

fn vsub(a: V3, b: V3) -> V3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn vcross(a: V3, b: V3) -> V3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
fn vdot(a: V3, b: V3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn vneg(v: V3) -> V3 { [-v[0], -v[1], -v[2]] }

/// 値変換の対象（G350:250）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformedValues {
    /// 変換後の 7 値。
    pub fields: [i32; 7],
}

fn transform_one(v: i32) -> i32 {
    let t = ((v >> 31) | (0x8000_0001u32 as i32)) ^ v;
    t >> 1
}

/// 値を変換する（G350:250）: 先頭 3 つと末尾 3 つ（添字 4..6）を変換し、末尾側は +1、
/// 添字 3 の位置には引数の値をそのまま置く。
pub fn transform_values(values: &[i32; 7], param3: i32) -> TransformedValues {
    TransformedValues {
        fields: [
            transform_one(values[0]),
            transform_one(values[1]),
            transform_one(values[2]),
            param3,
            transform_one(values[4]) + 1,
            transform_one(values[5]) + 1,
            transform_one(values[6]) + 1,
        ],
    }
}

/// 掃引境界。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepBounds {
    /// 最小 X。
    pub min_x: f32,
    /// 最大 X。
    pub max_x: f32,
}

/// 掃引衝突（G350:251、部分着地: マージ走査の制御を着地し、1 対の判定は名前つきシーム）。
pub fn collide_sweep_bounds(
    a: &[SweepBounds],
    b: &[SweepBounds],
    capacity: usize,
    collide_one: &dyn Fn(&SweepBounds, &SweepBounds, &mut Vec<(usize, usize)>, &mut i32),
) -> (Vec<(usize, usize)>, i32) {
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    let mut skipped = 0i32;
    let (mut ia, mut ib) = (0usize, 0usize);
    let (mut ca, mut cb) = (a.len() as i32, b.len() as i32);
    loop {
        if pairs.len() >= capacity {
            break;
        }
        if a[ia].min_x > b[ib].min_x {
            collide_one(&b[ib], &a[ia], &mut pairs, &mut skipped);
            ib += 1;
            cb -= 1;
            if cb <= 0 {
                break;
            }
        } else {
            collide_one(&a[ia], &b[ib], &mut pairs, &mut skipped);
            ia += 1;
            ca -= 1;
            if ca <= 0 {
                break;
            }
        }
    }
    (pairs, skipped)
}

/// 同一列の掃引ペア（G350:252、部分着地: 先頭から順に隣接判定シームを呼ぶ）。
pub fn sweep_collide_pairs(
    bounds: &[SweepBounds],
    capacity: usize,
    collide_one: &dyn Fn(&SweepBounds, &SweepBounds, &mut Vec<(usize, usize)>, &mut i32),
) -> (Vec<(usize, usize)>, i32) {
    let mut pairs = Vec::new();
    let mut skipped = 0i32;
    let mut count = bounds.len() as i32 - 1;
    let mut i = 0usize;
    while count > 0 {
        if pairs.len() < capacity {
            collide_one(&bounds[i], &bounds[i + 1], &mut pairs, &mut skipped);
        }
        i += 1;
        count -= 1;
    }
    (pairs, skipped)
}

/// キーでレコードを並べ替える（G350:253）: 4 の倍数へ切り上げた件数でキー配列を作り基数ソートし、
/// 元の順序へ戻す。レコードは 16 バイト塊として扱う。
pub fn sort_records_by_key(records: &mut [[u32; 4]]) {
    let count = records.len();
    let rounded = (count + 3) & !3;
    let mut keys: Vec<RadixRecord> = (0..rounded)
        .map(|i| RadixRecord {
            key: if i < count { records[i][0] } else { u32::MAX },
            value: i as u32,
        })
        .collect();
    let mut scratch = vec![RadixRecord::default(); rounded];
    radix_sort(&mut keys, &mut scratch);
    let sorted: Vec<[u32; 4]> = (0..count).map(|i| records[keys[i].value as usize]).collect();
    records.copy_from_slice(&sorted);
}

/// マスクビットを設定する（G350:255）: キーの上位ビットから 3 組のビット位置を決め、
/// フラグに応じて最大 3 セル分を、未設定のときだけ加える。
pub fn set_mask_bits(mask: &mut u32, key: i32, flag: i32) {
    let s = key >> 4;
    let u = s as u32;
    let x = !u & 1;
    let y = !(u >> 1) & 1;
    let z = !(u >> 2) & 1;
    if flag != 0 {
        add_mask_cell(mask, 1 << (2 * (y + 2 * z)));
        if flag != 1 {
            add_mask_cell(mask, 1 << (2 * (x + 2 * z + 4)));
            if flag != 2 {
                add_mask_cell(mask, 1 << (2 * (x + 2 * y + 8)));
            }
        }
    }
}

fn add_mask_cell(mask: &mut u32, bit: u32) {
    if *mask & (bit * 2) == 0 {
        *mask += bit;
    }
}

/// 軸マスクを更新する（G350:256）: パック値の下位 4 ビットが軸、上位がビット群。
pub fn update_axis_mask(mask: &mut u32, packed: i32) {
    let axis = packed & 15;
    let bits = packed >> 4;
    let x = (!bits) & 1;
    let y = (!(bits >> 1)) & 1;
    let z = (!(bits >> 2)) & 1;
    let cell = if axis == 0 {
        y + 2 * z
    } else if axis == 1 {
        x + 2 * z + 4
    } else {
        x + 2 * y + 8
    };
    let bit = 1u32 << (2 * cell);
    if *mask & (bit * 2) == 0 {
        *mask += bit;
    }
}

/// 機能キャッシュのエントリ。
#[derive(Clone, Copy, Debug, Default)]
pub struct CacheEntry {
    /// 第 1 値。
    pub first: i32,
    /// 第 2 値。
    pub second: i32,
    /// ペア値。
    pub pair: i32,
}

/// 機能キャッシュの被覆判定（G350:257、部分着地: 除外軸と辺追加は名前つきシーム）。
/// 件数が 3 未満なら何もせず、次元が 4 以上なら結果を真にする。
pub fn check_feature_cache_coverage(
    count: usize,
    dimension: i32,
    entries: &[CacheEntry],
    first_flags: i32,
    second_flags: i32,
    excluded_axis: &dyn Fn(i32) -> i32,
    add_edge: &dyn Fn(&mut u32, i32),
) -> Option<bool> {
    if count < 3 {
        return None;
    }
    if dimension >= 4 {
        return Some(true);
    }
    let first_axis = excluded_axis(first_flags);
    let second_axis = excluded_axis(second_flags);
    let _ = second_axis;
    let mut first_mask = 0u32;
    let mut second_mask = 0u32;
    for e in entries.iter().take(count) {
        if e.first <= 2 {
            update_axis_mask(&mut second_mask, e.second ^ (second_axis << 4));
        } else if e.first <= 6 {
            update_axis_mask(&mut first_mask, e.second ^ (first_axis << 4));
        } else {
            add_edge(&mut first_mask, e.first);
            add_edge(&mut second_mask, (e.pair >> 8) as u8 as i32);
        }
    }
    let occupied = (first_mask & 0x555555) > 0 || (second_mask & 0x555555) > 0;
    Some(!occupied)
}

/// 符号マスクを得る（G350:259）: 各成分が負かどうかのマスクを 4 ビットずらし、フラグのビット 3 を混ぜる。
pub fn get_sign_mask(vector: &[f32; 4], flags: u32) -> u32 {
    let mut signs = 0u32;
    for (i, v) in vector.iter().enumerate() {
        if *v < 0.0 {
            signs |= 1 << i;
        }
    }
    ((signs & 7) << 4) | ((flags >> 28) & 8)
}

/// 最大成分を探す（G350:260）: 添字と対応フラグ（0x10/0x20/0x40）を返す。
pub fn find_max_component(values: &[f32; 3]) -> (usize, u32) {
    let (mut idx, mut flag) = if values[0] > values[1] {
        (0usize, 0x10u32)
    } else {
        (1usize, 0x20u32)
    };
    if values[2] > values[idx] {
        idx = 2;
        flag = 0x40;
    }
    (idx, flag)
}

/// 外積長による和（G350:261）: 2 つの外積の長さに係数を掛けて合計し、内積も返す。
pub fn cross_length_sum(
    self_a: V3,
    pair_b: V3,
    pair_d: V3,
    coef_a: f32,
    coef_b: f32,
    vec: V3,
) -> (f32, f32) {
    let cross_a = vcross(pair_b, self_a);
    let cross_b = vcross(pair_d, self_a);
    let len = |v: V3| vdot(v, v).sqrt();
    let first = coef_a * len(cross_a);
    let second = coef_b * len(cross_b);
    (first + second, vdot(self_a, vec))
}

/// スラブ補間の末尾計算（G350:262、部分着地: 補間ベクトル A/C は名前つきシーム、
/// 外積・差分・内積の横和は着地）。
pub fn slab_tail(a_vec: V3, c_vec: V3, e1: V3, e2: V3, neg_c_source: V3, b_vec: V3) -> f32 {
    let r1 = vcross(a_vec, e1);
    let r2 = vcross(c_vec, e2);
    let neg_c = vneg(neg_c_source);
    let r = [r1[0] + neg_c[0], r1[1] + neg_c[1], r1[2] + neg_c[2]];
    let delta = vsub(r, r2);
    vdot(delta, b_vec)
}
