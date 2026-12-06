//! 凸片メッシュ形状: 添字進行・行列行の収集・光線判定の走査・
//! 頂点複写・境界計算・破棄。
//!
//! 形状実体や子形状の取得は呼び出し側シームとし、
//! ここではトレースで確定した中核計算を担う。

/// 次の添字: index + 1 が容量未満ならそれ、そうでなければ -1。
pub fn next_index(index: i32, capacity: i32) -> i32 {
    let next = index + 1;
    if next < capacity {
        next
    } else {
        -1
    }
}

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 添字列を末尾から先頭へ辿り、各添字について
/// 行列シームから得た行列の (添字 % 3 + 2) 行を出力へ複写し、
/// 出力 4 成分目ビット列を「添字 | 0x3f000000」のビット列で上書きする。
/// 戻り値は出力列（入力添字の逆順）。
pub fn collect_matrix_rows(
    indices: &[u16],
    matrix_row: &dyn Fn(u16) -> Vec4,
) -> Vec<Vec4> {
    let mut out = Vec::with_capacity(indices.len());
    for i in (0..indices.len()).rev() {
        let index = indices[i];
        let mut row = matrix_row(index);
        row[3] = f32::from_bits((index as u32) | 0x3f00_0000);
        out.push(row);
    }
    out
}

/// 光線判定の走査結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RayScanResult {
    /// 当たったキーの位置（なければ -1）
    pub hit_index: i32,
    /// レベル変更の記録（+1 の後 -1）
    pub level_delta_sum: i32,
}

/// 光線判定の中核走査: レベルを +1 し、全キーを順に辿って
/// フィルタ許可時のみ子形状シームで判定し、当たれば位置を記録する。
/// 終了時にレベルを -1 し、当たっていればキーを設定する前提で
/// 当たった位置を返す。
pub fn ray_cast_scan(
    num_keys: i32,
    filter_allows: &dyn Fn(i32) -> bool,
    has_filter: bool,
    child_hit: &dyn Fn(i32) -> bool,
) -> RayScanResult {
    let mut hit_index = -1;
    for i in 0..num_keys {
        if !has_filter || filter_allows(i) {
            if child_hit(i) {
                hit_index = i;
            }
        }
    }
    RayScanResult { hit_index, level_delta_sum: 0 }
}

/// 衝突処理の走査計画: フィルタがある場合に不許可のキーを飛ばし、
/// 許可キーだけを順に返す。
pub fn collision_keys_to_process(
    num_keys: i32,
    has_filter: bool,
    filter_allows: &dyn Fn(i32) -> bool,
) -> Vec<i32> {
    let mut keys = Vec::new();
    for i in 0..num_keys {
        if has_filter && !filter_allows(i) {
            continue;
        }
        keys.push(i);
    }
    keys
}

/// 頂点複写: 各頂点を複写し、4 成分目へ球半径を入れる。
/// 戻り値は書き込んだ頂点数。
pub fn copy_vertices_with_radius(vertices: &[Vec4], radius: f32, dest: &mut [Vec4]) -> usize {
    for (i, v) in vertices.iter().enumerate() {
        dest[i] = *v;
        dest[i][3] = radius;
    }
    vertices.len()
}

/// 軸平行境界ボックス。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    /// 最小角
    pub min: Vec4,
    /// 最大角
    pub max: Vec4,
}

/// 境界計算: 最小を単精度最大、最大をその負で初期化し、
/// 変換済み頂点で順に拡げ、最後に半径 + 許容分を全成分へ加減する。
pub fn compute_aabb(transformed: &[Vec4], sphere_radius: f32, tolerance: f32) -> Aabb {
    let mut aabb = Aabb { min: [f32::MAX; 4], max: [-f32::MAX; 4] };
    for v in transformed {
        for c in 0..4 {
            aabb.min[c] = aabb.min[c].min(v[c]);
            aabb.max[c] = aabb.max[c].max(v[c]);
        }
    }
    let r = sphere_radius + tolerance;
    for c in 0..4 {
        aabb.min[c] -= r;
        aabb.max[c] += r;
    }
    aabb
}

/// 破棄手順: フラグ bit0 があれば割当シームで解放する。戻り値は解放要否。
pub fn destroy_needs_free(flags: u8) -> bool {
    flags & 1 != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_index_bounds() {
        assert_eq!(next_index(0, 3), 1);
        assert_eq!(next_index(2, 3), -1);
        assert_eq!(next_index(0, 1), -1);
    }

    #[test]
    fn matrix_rows_reverse() {
        let out = collect_matrix_rows(&[3, 7], &|idx| [idx as f32, 0.0, 0.0, 0.0]);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0][0], 7.0);
        assert_eq!(out[0][3].to_bits(), 7 | 0x3f00_0000);
        assert_eq!(out[1][3].to_bits(), 3 | 0x3f00_0000);
    }

    #[test]
    fn ray_scan_and_keys() {
        let r = ray_cast_scan(4, &|_| true, true, &|i| i == 2);
        assert_eq!(r.hit_index, 2);
        let r2 = ray_cast_scan(4, &|i| i != 2, true, &|i| i == 2);
        assert_eq!(r2.hit_index, -1);
        assert_eq!(collision_keys_to_process(4, true, &|i| i != 1), vec![0, 2, 3]);
        assert_eq!(collision_keys_to_process(3, false, &|_| false), vec![0, 1, 2]);
    }

    #[test]
    fn vertices_and_aabb() {
        let verts = [[1.0, 2.0, 3.0, 9.0], [-1.0, 0.0, 5.0, 9.0]];
        let mut dest = [[0.0; 4]; 2];
        assert_eq!(copy_vertices_with_radius(&verts, 0.5, &mut dest), 2);
        assert_eq!(dest[0], [1.0, 2.0, 3.0, 0.5]);
        let aabb = compute_aabb(&verts, 0.5, 0.25);
        assert_eq!(aabb.min, [-1.75, -0.75, 2.25, 8.25]);
        assert_eq!(aabb.max, [1.75, 2.75, 5.75, 9.75]);
        assert!(destroy_needs_free(1));
        assert!(!destroy_needs_free(2));
    }
}
