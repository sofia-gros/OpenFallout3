//! B009 バンドル（3 軸スイープ広域判定）の下書き移植。
//!
//! 1 軸分のビット集合構築と、AABB と重なる対象のペア列挙を収める。

/// スイープの端点（対象の番号とフィルタ値）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepEndpoint {
    /// 対象の番号。
    pub index: u16,
    /// フィルタ値（最下位ビットが立っている端点は素通りする）。
    pub filter_value: u32,
}

/// スイープのマーカー（代表番号と、その配下の対象番号の並び）。
#[derive(Clone, Debug, Default)]
pub struct SweepMarker {
    /// マーカー自身の番号。
    pub index: u16,
    /// 配下の対象番号（格納順に処理する）。
    pub node_indices: Vec<u16>,
}

/// スイープ対象の軸方向の端点範囲。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepNodeRange {
    /// 開始端点の位置。
    pub min_position: u32,
    /// 終了端点の位置。
    pub max_position: u32,
}

/// ビット集合の 1 ビットを反転させる。
fn flip_bit(bits: &mut [u32], index: u16) {
    bits[(index >> 5) as usize] ^= 1u32 << (index & 31);
}

/// ビット集合の 1 ビットを消す。
fn clear_bit(bits: &mut [u32], index: u16) {
    bits[(index >> 5) as usize] &= !(1u32 << (index & 31));
}

/// 1 軸分のスイープで重なる対象のビット集合を作る。
///
/// まず対象数の 128 分の 1（切り捨て）に 1 を足した回数だけ
/// 4 ワードずつ 0 で埋める。マーカーがある場合はキーから
/// マーカーを引き、その配下と代表を反転させ、マーカー対象の
/// 範囲内にあるフィルタ対象外の端点を消す。最後に最小端点まで
/// 反転させ、最小端点自体を飛ばし、最大端点まではフィルタ
/// 対象外だけを反転させる。
#[allow(clippy::too_many_arguments)]
pub fn axis_sweep_collect_axis_bits(
    num_nodes: i32,
    key: i32,
    node_min: u32,
    node_max: u32,
    skip: u16,
    endpoints: &[SweepEndpoint],
    markers: &[SweepMarker],
    marker_shift: i32,
    has_markers: bool,
    nodes: &[SweepNodeRange],
    bits: &mut [u32],
) {
    let zero_words = ((num_nodes >> 7) + 1) as usize * 4;
    for word in bits.iter_mut().take(zero_words) {
        *word = 0;
    }
    let mut ep = 1usize;
    if has_markers {
        let marker_key = key >> (16 - marker_shift);
        if marker_key > 0 {
            let marker = &markers[(marker_key - 1) as usize];
            flip_bit(bits, marker.index);
            for &node_index in &marker.node_indices {
                if node_index != skip {
                    flip_bit(bits, node_index);
                }
            }
            let range = &nodes[marker.index as usize];
            let mut position = range.min_position as usize + 1;
            let end = range.max_position as usize;
            while position < end {
                if (endpoints[position].filter_value & 1) == 0 {
                    clear_bit(bits, endpoints[position].index);
                }
                position += 1;
            }
            ep = range.min_position as usize + 1;
        }
    }
    let min_end = node_min as usize;
    while ep < min_end {
        flip_bit(bits, endpoints[ep].index);
        ep += 1;
    }
    ep += 1;
    let max_end = node_max as usize;
    while ep < max_end {
        if (endpoints[ep].filter_value & 1) == 0 {
            flip_bit(bits, endpoints[ep].index);
        }
        ep += 1;
    }
}

/// ペア列挙用のスイープ対象（各軸の端点位置とハンドル）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepQueryNode {
    /// X 軸の最小端点位置。
    pub x_min_position: u16,
    /// Y 軸の最小端点位置。
    pub y_min_position: u16,
    /// Z 軸の最小端点位置。
    pub z_min_position: u16,
    /// X 軸の最大端点位置。
    pub x_max_position: u16,
    /// Y 軸の最大端点位置。
    pub y_max_position: u16,
    /// Z 軸の最大端点位置。
    pub z_max_position: u16,
    /// 対象のハンドル。
    pub handle: u32,
    /// マーカーかどうか。
    pub is_marker: bool,
}

/// 端点キー列の中から、値以上になる最初の位置を探す。
fn lower_bound_entry(keys: &[u16], low: usize, high: usize, value: u16) -> usize {
    let mut low = low;
    let mut high = high;
    while low < high {
        let mid = (low + high) / 2;
        if keys[mid] < value {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    low
}

/// キー付き端点（キーの最下位ビットがフィルタ標識、値が対象番号）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepKeyEndpoint {
    /// ソートキー（最下位ビットは開始/終了の標識を兼ねる）。
    pub key: i32,
    /// 対象の番号。
    pub value: u16,
}

/// AABB と重なる対象のペアを列挙する。
///
/// X 軸は端点を歩いてビット集合を作り、Y・Z 軸は二分探索で
/// 参照範囲を求める。ビットが立っている対象のうち、参照範囲と
/// YZ が重なり、マーカーでないものをペアとして押し出す。
/// AABB の整数化と YZ 重なり判定、ペアの受け取りは継ぎ目として
/// 外から受け取る。
#[allow(clippy::too_many_arguments)]
pub fn axis_sweep_query_pairs(
    nodes: &[SweepQueryNode],
    axis0_endpoints: &[SweepKeyEndpoint],
    axis1_keys: &[u16],
    axis2_keys: &[u16],
    markers: &[SweepMarker],
    marker_shift: i32,
    has_markers: bool,
    convert_aabb: &dyn Fn() -> ([i32; 3], [i32; 3]),
    yz_disjoint: &dyn Fn(&SweepQueryNode, &SweepQueryNode) -> bool,
    push_pair: &mut dyn FnMut(u32),
) {
    let mut bit_field = vec![0u32; (nodes.len() >> 5) + 1];
    let (aabb_min, aabb_max) = convert_aabb();
    let mut ep = 1usize;
    if has_markers {
        let position = aabb_min[0] >> (16 - marker_shift);
        if position > 0 {
            let marker = &markers[(position - 1) as usize];
            flip_bit(&mut bit_field, marker.index);
            for &node_index in &marker.node_indices {
                flip_bit(&mut bit_field, node_index);
            }
            let node = &nodes[marker.index as usize];
            let mut scan = node.x_min_position as usize + 1;
            let end = node.x_max_position as usize;
            while scan < end {
                if (axis0_endpoints[scan].key & 1) == 0 {
                    clear_bit(&mut bit_field, axis0_endpoints[scan].value);
                }
                scan += 1;
            }
            ep = node.x_min_position as usize + 1;
        }
    }
    while axis0_endpoints[ep].key < aabb_min[0] {
        flip_bit(&mut bit_field, axis0_endpoints[ep].value);
        ep += 1;
    }
    while axis0_endpoints[ep].key < aabb_max[0] {
        if (axis0_endpoints[ep].key & 1) == 0 {
            flip_bit(&mut bit_field, axis0_endpoints[ep].value);
        }
        ep += 1;
    }
    let mut reference = SweepQueryNode::default();
    reference.y_min_position =
        (lower_bound_entry(axis1_keys, 1, axis1_keys.len() - 2, aabb_min[1] as u16) - 0) as u16;
    reference.y_max_position =
        (lower_bound_entry(axis1_keys, 1, axis1_keys.len() - 2, aabb_max[1] as u16) - 1) as u16;
    reference.z_min_position =
        (lower_bound_entry(axis2_keys, 1, axis2_keys.len() - 2, aabb_min[2] as u16) - 0) as u16;
    reference.z_max_position =
        (lower_bound_entry(axis2_keys, 1, axis2_keys.len() - 2, aabb_max[2] as u16) - 1) as u16;
    for (word_index, word) in bit_field.iter().enumerate() {
        let mut bits = *word;
        if bits == 0 {
            continue;
        }
        let mut node_index = word_index * 32;
        loop {
            if bits & 0xf != 0 {
                for offset in 0..4 {
                    if bits & (1 << offset) != 0 {
                        let node = &nodes[node_index + offset];
                        if !yz_disjoint(node, &reference) && !node.is_marker {
                            push_pair(node.handle);
                        }
                    }
                }
            }
            node_index += 4;
            bits >>= 4;
            if bits == 0 {
                break;
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_bits_flip_range() {
        // 端点 1..3 を反転対象とし、最小位置 3、最大位置 4 とする。
        let endpoints = vec![
            SweepEndpoint { index: 0, filter_value: 0 },
            SweepEndpoint { index: 5, filter_value: 0 },
            SweepEndpoint { index: 6, filter_value: 0 },
            SweepEndpoint { index: 7, filter_value: 0 },
            SweepEndpoint { index: 8, filter_value: 0 },
        ];
        let mut bits = [0u32; 8];
        axis_sweep_collect_axis_bits(128, 0, 3, 4, 0, &endpoints, &[], 0, false, &[], &mut bits);
        // 最小端点 (位置 3) の手前まで = 対象 5, 6 が反転する。
        assert_eq!(bits[0], (1 << 5) | (1 << 6));
    }
}

