//! メッシュ形状: 退化三角形の走査・ページ値検索・境界拡充・三角形生成。
//!
//! 形状取得や変換の実体は呼び出し側シームとし、
//! ここではトレースで確定したキー計算と中核計算を担う。

/// キーの分割: 上位が部分添字、下位が三角形添字。
pub fn split_key(key: u32, num_bits_for_subpart: u32) -> (u32, u32) {
    let subpart = key >> (32 - num_bits_for_subpart);
    let tri = key & (0xffff_ffffu32 >> num_bits_for_subpart);
    (subpart, tri)
}

/// キーの合成。
pub fn compose_key(subpart: u32, tri: u32, num_bits_for_subpart: u32) -> u32 {
    (subpart << (32 - num_bits_for_subpart)) | tri
}

/// 次の非退化三角形キーを探す走査の中核。
/// 三角形添字を進め、部分末尾では次部分の 0 へ進み、
/// 全部分を使い切れば 0xffffffff を返す。
/// 退化判定は呼び出し側シーム（キーを渡して退化なら真）。
pub fn next_nondegenerate_key(
    start_key: u32,
    num_bits_for_subpart: u32,
    triangle_counts: &[i32],
    is_degenerate: &dyn Fn(u32) -> bool,
) -> u32 {
    let (mut subpart, mut tri) = split_key(start_key, num_bits_for_subpart);
    loop {
        tri += 1;
        if tri as i32 >= triangle_counts[subpart as usize] {
            subpart += 1;
            if subpart as usize >= triangle_counts.len() {
                return 0xffff_ffff;
            }
            tri = 0;
        }
        let key = compose_key(subpart, tri, num_bits_for_subpart);
        if !is_degenerate(key) {
            return key;
        }
    }
}

/// 縮小 z 成分のビットが 0 なら -1（退化扱いの早期判定）。
pub fn scaling_z_is_zero(scaling_z_bits: u32) -> bool {
    scaling_z_bits == 0
}

/// ページ構造の値検索の中核: 要素添字が -1 なら無し、
/// ページ値列の (値ストライド * 添字) 位置の値を返す。
pub fn find_page_value(values: &[usize], value_stride: usize, element_index: i32) -> Option<usize> {
    if element_index == -1 {
        return None;
    }
    let slot = value_stride * element_index as usize;
    values.get(slot).copied()
}

/// ページ要素の読み取り: データがなければ -1、
/// 要素サイズ 1 なら 1 バイト値、それ以外は 2 バイト値を返す。
pub fn get_page_element(data: Option<&[u8]>, elem_size: u8, offset: usize) -> i32 {
    match data {
        None => -1,
        Some(bytes) => {
            if elem_size == 1 {
                bytes[offset] as i32
            } else {
                u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) as i32
            }
        }
    }
}

/// キーからページ添字と要素位置を引く: ページは上位ビット側。
pub fn page_of_key(key: u32, shift: u32) -> u32 {
    key >> (32 - shift)
}

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 境界へ頂点を 1 つ取り込む: 拡縮した頂点を変換シームで移し、
/// 最小・最大を成分ごとに更新する。
pub fn expand_aabb_with_vertex(
    min: &mut Vec4,
    max: &mut Vec4,
    vertex: Vec4,
    scaling: Vec4,
    transform: &dyn Fn(Vec4) -> Vec4,
) {
    let scaled = [
        vertex[0] * scaling[0],
        vertex[1] * scaling[1],
        vertex[2] * scaling[2],
        vertex[3],
    ];
    let v = transform(scaled);
    for c in 0..4 {
        min[c] = min[c].min(v[c]);
        max[c] = max[c].max(v[c]);
    }
}

/// メッシュ境界の初期値と最終パディング。
/// 初期最小は (最大値, 最大値, 最大値, 0)、初期最大は (最小値, 最小値, 最小値, 0)。
/// パディングは球半径 + 許容を全 4 成分へ加減する。
pub fn aabb_init_and_pad(min: &mut Vec4, max: &mut Vec4, sphere_radius: f32, tolerance: f32) {
    *min = [f32::MAX, f32::MAX, f32::MAX, 0.0];
    *max = [f32::MIN, f32::MIN, f32::MIN, 0.0];
    let pad = sphere_radius + tolerance;
    for c in 0..4 {
        min[c] -= pad;
        max[c] += pad;
    }
}

/// 三角形生成の頂点選択: 反転フラグは「反転設定 & 三角形添字」。
/// 戻り値は (第一, 第二, 第三) の元添字位置。反転時は後ろ 2 つが入れ替わる。
pub fn triangle_index_positions(flip_alternate: i32, triangle_index: u32) -> (usize, usize, usize) {
    let flip = (flip_alternate & triangle_index as i32) as usize;
    (0, 1 + flip, 1 + (flip ^ 1))
}

/// 拡縮済み頂点 (w は 0)。
pub fn scaled_vertex(v: &[f32], scaling: Vec4) -> Vec4 {
    [v[0] * scaling[0], v[1] * scaling[1], v[2] * scaling[2], 0.0]
}

/// 溶接情報: 溶接情報列が空なら 0、そうでなければ
/// 部分オフセット + 三角形添字の位置の値。
pub fn welding_info(welding: &[u16], offset: usize, triangle_index: u32) -> u16 {
    if welding.is_empty() {
        0
    } else {
        welding[offset + triangle_index as usize]
    }
}

/// 拡縮設定の複写（4 成分そのまま）。
pub fn set_scaling(value: Vec4) -> Vec4 {
    value
}

/// 統計収集へ渡す配列名。
pub const SUBPARTS_ARRAY_NAME: &str = "SubParts";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_split_compose() {
        assert_eq!(split_key(0x2000_0003, 3), (1, 3));
        assert_eq!(compose_key(1, 3, 3), 0x2000_0003);
        assert_eq!(page_of_key(0x2000_0003, 3), 1);
    }

    #[test]
    fn next_nondegenerate_scan() {
        let counts = [2, 1];
        // 開始 (0,0) → (0,1) 退化 → 部分1の0 → 非退化
        let key = next_nondegenerate_key(0, 3, &counts, &|k| k == compose_key(0, 1, 3));
        assert_eq!(key, compose_key(1, 0, 3));
        // 最後から進めると枯渇
        let end = next_nondegenerate_key(compose_key(1, 0, 3), 3, &counts, &|_| false);
        assert_eq!(end, 0xffff_ffff);
    }

    #[test]
    fn page_reads() {
        assert_eq!(find_page_value(&[10, 20, 30], 2, 1), Some(30));
        assert_eq!(find_page_value(&[10], 1, -1), None);
        assert_eq!(get_page_element(None, 1, 0), -1);
        assert_eq!(get_page_element(Some(&[7, 0]), 1, 0), 7);
        assert_eq!(get_page_element(Some(&[0x34, 0x12]), 2, 0), 0x1234);
        assert!(scaling_z_is_zero(0));
        assert!(!scaling_z_is_zero(1));
    }

    #[test]
    fn aabb_and_triangle() {
        let mut min = [0.0; 4];
        let mut max = [0.0; 4];
        expand_aabb_with_vertex(&mut min, &mut max, [2.0, 1.0, 3.0, 0.0], [2.0, 1.0, 1.0, 1.0], &|v| v);
        assert_eq!(min, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(max, [4.0, 1.0, 3.0, 0.0]);
        let mut mn = [0.0; 4];
        let mut mx = [0.0; 4];
        aabb_init_and_pad(&mut mn, &mut mx, 1.0, 0.5);
        assert_eq!(mn[3], -1.5);
        assert_eq!(mx[3], 1.5);
        assert_eq!(triangle_index_positions(1, 3), (0, 2, 1));
        assert_eq!(triangle_index_positions(1, 4), (0, 1, 2));
        assert_eq!(triangle_index_positions(0, 3), (0, 1, 2));
        assert_eq!(scaled_vertex(&[1.0, 2.0, 3.0], [2.0, 2.0, 2.0, 0.0]), [2.0, 4.0, 6.0, 0.0]);
        assert_eq!(welding_info(&[], 0, 0), 0);
        assert_eq!(welding_info(&[5, 6], 1, 0), 6);
        assert_eq!(set_scaling([1.0, 2.0, 3.0, 4.0]), [1.0, 2.0, 3.0, 4.0]);
    }
}
