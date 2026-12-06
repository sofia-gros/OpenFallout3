//! B021 ドラフト: 凸浸透の一括処理。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

use crate::b021_penetration::Simplex;

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 出力項目（台帳 G307:6）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct PenetrationOutItem {
    /// 方向（w は深さ）
    pub direction: Vec4,
    /// 点
    pub point: Vec4,
}

/// 作業項目（台帳 G307:6）。
#[derive(Debug, Clone, PartialEq)]
pub struct PenetrationItem {
    /// 第2引数のコピー（トークン）
    pub arg2_copy: usize,
    /// 出力項目の添字
    pub out_index: usize,
    /// ベクトル 0x70
    pub vec70: Vec4,
    /// ベクトル 0xb0
    pub vec_b0: Vec4,
    /// ベクトル 0xf0
    pub vec_f0: Vec4,
    /// シンプレックス
    pub simplex: Simplex,
    /// 作業ベクトル
    pub work_vector: Vec4,
}

impl Default for PenetrationItem {
    fn default() -> Self {
        PenetrationItem {
            arg2_copy: 0,
            out_index: 0,
            vec70: [0.0; 4],
            vec_b0: [0.0; 4],
            vec_f0: [0.0; 4],
            simplex: Simplex {
                entries: Vec::new(),
                num: 0,
                third_value: 0,
            },
            work_vector: [0.0; 4],
        }
    }
}

/// 一括処理のシーム（台帳 G307:6）。
pub struct BatchSeams {
    /// 項目の初期化
    pub init_item: fn(&mut PenetrationItem, usize, usize, f32),
    /// 項目の前進ステップ（成功で 1）
    pub step_item: fn(&PenetrationItem, &mut Vec4, &mut [i32; 2]) -> i32,
    /// 2 項目の対処理
    pub process_pair: fn(&Simplex, &Simplex, &mut Vec4, &mut Vec4, &mut Vec4),
    /// エントリ確保
    pub alloc_entry: fn(&mut Simplex) -> usize,
    /// エントリ充填
    pub fill_entry: fn(Vec4, usize),
    /// 展開（成功で 1）
    pub expand: fn(&mut Simplex, Vec4, usize, &mut i32) -> i32,
    /// 終了処理
    pub finish: fn(&Simplex, Vec4, &mut Vec4),
    /// 半径の取得
    pub radius_of: fn(usize) -> f32,
}

/// 変換（台帳 G307:6）。回転 3 列と平行移動。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BatchTransform {
    /// 回転列
    pub rotation: [Vec4; 3],
    /// 平行移動
    pub translation: Vec4,
}

fn broadcast(v: Vec4, component: usize) -> Vec4 {
    [v[component]; 4]
}

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

/// 凸浸透の一括処理（台帳 G307:6）— 部分着地。
/// TLS スクラッチへ項目を並べて初期化し、成功項目だけを残して
/// 2 件に絞り、対処理の結果から各項目の方向と点を回転変換で
/// 書き出す。中核の流れは着地し、項目内部の処理はシームに残す。
/// トレース末尾の空回りループ（本体が転記されていない）は
/// 未定義相当として対象外にし、ここでは再現しない。
#[allow(clippy::too_many_arguments)]
pub fn process_penetration_batch(
    seams: &BatchSeams,
    scratch_current: &mut usize,
    item_bytes: usize,
    items: &mut Vec<PenetrationItem>,
    arg1_float_at_0x28: f32,
    arg1_token: usize,
    arg2: &[usize],
    outs: &mut [PenetrationOutItem],
    out_indices: &[usize],
    transform: &BatchTransform,
    local_point: &mut Vec4,
) -> i32 {
    let buffer = *scratch_current;
    let mut count = arg2.len() as i32;
    *scratch_current = buffer + ((count as usize * item_bytes + 127) & !127);
    let mut arr = [0i32; 2];
    let mut work_id = 0usize;
    for i in 0..arg2.len() {
        items.push(PenetrationItem {
            arg2_copy: arg2[i],
            out_index: out_indices[i],
            ..PenetrationItem::default()
        });
        let item = &mut items[i];
        (seams.init_item)(item, arg1_token, arg2[i], 0.0001);
        if (seams.step_item)(item, local_point, &mut arr) == 1 {
            count -= 1;
        } else {
            work_id += 1;
            let (a, b, c) = (item.vec70, item.vec_b0, item.vec_f0);
            item.simplex.set_entries(
                &vec![a; 4],
                &vec![b; 4],
                &vec![c; 4],
                || {},
            );
        }
        let _ = work_id;
    }
    if count > 2 {
        count = 2;
    } else if count < 2 {
        *scratch_current = buffer;
        return 1;
    }
    arr = [0, 0];
    let mut out_vec: Vec4 = [0.0; 4];
    {
        let (first, rest) = items.split_at_mut(1);
        (seams.process_pair)(
            &first[0].simplex,
            &rest[0].simplex,
            &mut out_vec,
            &mut first[0].work_vector,
            &mut rest[0].work_vector,
        );
    }
    let mut flag = false;
    for i in 0..count as usize {
        if arr[i] == 2 || items[i].simplex.num < 55 {
            continue;
        }
        let entry = (seams.alloc_entry)(&mut items[i].simplex);
        let work_vector = items[i].work_vector;
        (seams.fill_entry)(work_vector, entry);
        if (seams.expand)(&mut items[i].simplex, work_vector, entry, &mut arr[i]) == 1 {
            if arr[i] == 3 {
                *scratch_current = buffer;
                return 1;
            }
        } else {
            flag = true;
        }
    }
    let _ = flag;
    let neg_w = -out_vec[3];
    let neg_vec: Vec4 = [-out_vec[0], -out_vec[1], -out_vec[2], -out_vec[3]];
    let f10 = arg1_float_at_0x28;
    let normal_y = broadcast(neg_vec, 1);
    let normal_z = broadcast(neg_vec, 2);
    let normal_x = broadcast(neg_vec, 0);
    for i in 0..count as usize {
        let item = &items[i];
        (seams.finish)(&item.simplex, item.work_vector, local_point);
        let direction = add4(
            add4(
                mul4(normal_y, transform.rotation[1]),
                mul4(normal_x, transform.rotation[0]),
            ),
            mul4(normal_z, transform.rotation[2]),
        );
        let pt_y = mul4(broadcast(*local_point, 1), transform.rotation[1]);
        let pt_x = mul4(broadcast(*local_point, 0), transform.rotation[0]);
        let pt_z = add4(
            mul4(broadcast(*local_point, 2), transform.rotation[2]),
            transform.translation,
        );
        let out = &mut outs[item.out_index];
        out.direction = direction;
        out.point = add4(add4(pt_y, pt_x), pt_z);
        out.direction[3] = neg_w - f10 - (seams.radius_of)(item.arg2_copy);
    }
    *scratch_current = buffer;
    0
}
