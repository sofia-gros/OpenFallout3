//! WV-M46B 第 2 束の続き: リスナー登録と包囲箱の下書き群。

/// 4 成分ベクトル。
pub type V4 = [f32; 4];

/// リスナー配列の破棄処理: テーブル値を差し替え、各ペアの登録を条件つきで外し、配列を解放し、基底テーブルへ戻す。
pub fn teardown_pair_list(
    slots: &mut [u32; 6],
    pairs: &[(i32, i32)],
    first_lists: &[Vec<i32>],
    second_lists: &[Vec<i32>],
    capacity_flags: u32,
    mut remove_listener: impl FnMut(bool, i32),
    mut free_array: impl FnMut(i32),
) {
    slots[0] = 0x00e8_1d3c;
    slots[1] = 0x00e8_1d30;
    slots[2] = 0x00e8_1d1c;
    slots[3] = 0x00e8_1d10;
    slots[4] = 0x00e8_1d04;
    slots[5] = 0x00e8_1cec;
    let listener = slots[5] as i32;
    for (i, p) in pairs.iter().enumerate() {
        if first_lists[i].contains(&listener) {
            remove_listener(true, p.0);
        }
        if second_lists[i].contains(&listener) {
            remove_listener(false, p.1);
        }
    }
    if capacity_flags & 0x8000_0000 == 0 {
        free_array(((capacity_flags & 0x3fff_ffff) * 8) as i32);
    }
    slots[5] = 0x00dc_d094;
    slots[4] = 0x00e3_2024;
    slots[3] = 0x00e3_2044;
    slots[2] = 0x00e3_2030;
    slots[1] = 0x00e3_2018;
    slots[0] = 0x00dc_c494;
}

/// 単一相手版の破棄処理: テーブル値を差し替え、各相手の登録を条件つきで外し、配列を解放し、基底テーブルへ戻す。
pub fn teardown_single_list(
    slots: &mut [u32; 6],
    actors: &[i32],
    lists: &[Vec<i32>],
    capacity_flags: u32,
    mut remove_listener: impl FnMut(i32),
    mut free_array: impl FnMut(i32),
) {
    slots[0] = 0x00e8_3cbc;
    slots[1] = 0x00e8_3cb0;
    slots[2] = 0x00e8_3c9c;
    slots[3] = 0x00e8_3c90;
    slots[4] = 0x00e8_3c84;
    slots[5] = 0x00e8_3c6c;
    let listener = slots[5] as i32;
    for (i, a) in actors.iter().enumerate() {
        if lists[i].contains(&listener) {
            remove_listener(*a);
        }
    }
    if capacity_flags & 0x8000_0000 == 0 {
        free_array(((capacity_flags & 0x3fff_ffff) * 4) as i32);
    }
    slots[5] = 0x00dc_d094;
    slots[4] = 0x00e3_2024;
    slots[3] = 0x00e3_2044;
    slots[2] = 0x00e3_2030;
    slots[1] = 0x00e3_2018;
    slots[0] = 0x00dc_c494;
}

/// ペア登録: 大小をそろえ、既存なら先頭一致のときだけ素通りし、無ければ追加して両側へリスナーを登録する。
pub fn register_pair(
    pairs: &mut Vec<(i32, i32)>,
    capacity_flags: u32,
    a: i32,
    b: i32,
    listener_id: i32,
    a_listeners: &[i32],
    b_listeners: &[i32],
    mut grow: impl FnMut(),
    mut register: impl FnMut(bool),
) {
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    let mut i = 0usize;
    if !pairs.is_empty() {
        loop {
            if pairs[i] == (hi, lo) {
                if i > 0 {
                    return;
                }
                break;
            }
            i += 1;
            if i >= pairs.len() {
                break;
            }
        }
    }
    if pairs.len() as i32 == (capacity_flags & 0x3fff_ffff) as i32 {
        grow();
    }
    pairs.push((hi, lo));
    if !a_listeners.contains(&listener_id) {
        register(true);
    }
    if !b_listeners.contains(&listener_id) {
        register(false);
    }
}

/// ペア解除: 大小をそろえて探し、あれば詰めて消し、両側のリスナー登録を条件つきで外す。
pub fn unregister_pair(
    pairs: &mut Vec<(i32, i32)>,
    a: i32,
    b: i32,
    listener_id: i32,
    a_listeners: &[i32],
    b_listeners: &[i32],
    mut remove: impl FnMut(bool),
) {
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    let mut idx: i32 = -1;
    for (i, p) in pairs.iter().enumerate() {
        if *p == (hi, lo) {
            idx = i as i32;
            break;
        }
    }
    if idx < 0 {
        return;
    }
    let last = pairs.pop().unwrap();
    if (idx as usize) < pairs.len() {
        pairs[idx as usize] = last;
    }
    if a_listeners.contains(&listener_id) {
        remove(true);
    }
    if b_listeners.contains(&listener_id) {
        remove(false);
    }
}

/// 頂点群の包囲箱: 全頂点を変換シームで写し、最小・最大を取り、半径+許容で膨らませる。
pub fn vertices_aabb(vertices: &[V4], radius: f32, tolerance: f32, out_min: &mut V4, out_max: &mut V4, mut transform: impl FnMut(&V4, &mut V4)) {
    *out_min = [3.40282e38, 3.40282e38, 3.40282e38, 0.0];
    *out_max = [-3.40282e38, -3.40282e38, -3.40282e38, 0.0];
    for v in vertices {
        let mut t = [0.0; 4];
        transform(v, &mut t);
        for k in 0..4 {
            if !(out_min[k] < t[k]) {
                out_min[k] = t[k];
            }
            if !(out_max[k] > t[k]) {
                out_max[k] = t[k];
            }
        }
    }
    let s = radius + tolerance;
    for k in 0..4 {
        out_min[k] -= s;
        out_max[k] += s;
    }
}

/// 子形状の包囲箱統合: キーをたどって各子の包囲箱を取り、最小・最大へ統合する。
pub fn collection_aabb(
    out_min: &mut V4,
    out_max: &mut V4,
    mut first_key: impl FnMut() -> u32,
    mut next_key: impl FnMut(u32) -> u32,
    mut child_aabb: impl FnMut(u32, &mut V4, &mut V4),
) {
    *out_min = [3.40282e38, 3.40282e38, 3.40282e38, 0.0];
    *out_max = [-3.40282e38, -3.40282e38, -3.40282e38, 0.0];
    let mut key = first_key();
    while key != 0xffff_ffff {
        let (mut cmin, mut cmax) = ([0.0; 4], [0.0; 4]);
        child_aabb(key, &mut cmin, &mut cmax);
        for k in 0..4 {
            if !(out_min[k] < cmin[k]) {
                out_min[k] = cmin[k];
            }
            if !(out_max[k] > cmax[k]) {
                out_max[k] = cmax[k];
            }
        }
        key = next_key(key);
    }
}

/// 経路長つき点追加: 点を足し、初回は長さ 0、それ以外は前点からの距離を累積して足す。
pub fn append_path_point(points: &mut Vec<V4>, lengths: &mut Vec<f32>, point: &V4, cap_p: u32, cap_l: u32, mut grow: impl FnMut(bool)) {
    if points.len() as i32 == (cap_p & 0x3fff_ffff) as i32 {
        grow(true);
    }
    points.push(*point);
    if points.len() == 1 {
        if lengths.len() as i32 == (cap_l & 0x3fff_ffff) as i32 {
            grow(false);
        }
        lengths.push(0.0);
    } else {
        let prev = points[points.len() - 2];
        let d = [point[0] - prev[0], point[1] - prev[1], point[2] - prev[2]];
        let length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() + lengths[lengths.len() - 1];
        if lengths.len() as i32 == (cap_l & 0x3fff_ffff) as i32 {
            grow(false);
        }
        lengths.push(length);
    }
}

/// エントリ列の書き出し: 件数を 1 バイトで出し、各エントリのキーを 2 バイト列へ出す。
pub fn write_entry_keys(entries: &[(u16, u16)], words: &mut Vec<u16>, bytes: &mut Vec<u8>, cap_w: u32, cap_b: u32, mut grow: impl FnMut(bool)) {
    if bytes.len() as i32 == (cap_b & 0x3fff_ffff) as i32 {
        grow(false);
    }
    bytes.push(entries.len() as u8);
    for e in entries {
        if words.len() as i32 == (cap_w & 0x3fff_ffff) as i32 {
            grow(true);
        }
        words.push(e.0);
    }
}

/// 箱形状の表示形状構築: 8 頂点を半幅から作って変換し、12 三角形を決まった順で作る。
pub fn build_box_display(
    half: &V4,
    vertices: &mut Vec<V4>,
    triangles: &mut Vec<[i32; 3]>,
    cap_v: u32,
    cap_t: u32,
    mut grow: impl FnMut(bool),
    mut transform: impl FnMut(&mut V4),
) {
    let signs: [(f32, f32, f32); 8] = [
        (-1.0, 1.0, 1.0), (1.0, 1.0, 1.0), (1.0, -1.0, 1.0), (-1.0, -1.0, 1.0),
        (-1.0, 1.0, -1.0), (1.0, 1.0, -1.0), (1.0, -1.0, -1.0), (-1.0, -1.0, -1.0),
    ];
    for s in signs {
        if vertices.len() as i32 == (cap_v & 0x3fff_ffff) as i32 {
            grow(true);
        }
        vertices.push([s.0 * half[0], s.1 * half[1], s.2 * half[2], 0.0]);
    }
    for v in vertices.iter_mut() {
        transform(v);
    }
    let tris: [[i32; 3]; 12] = [
        [3, 2, 1], [3, 1, 0], [6, 7, 4], [6, 4, 5], [4, 7, 3], [4, 3, 0],
        [2, 6, 5], [2, 5, 1], [7, 6, 2], [7, 2, 3], [1, 5, 4], [1, 4, 0],
    ];
    for t in tris {
        if triangles.len() as i32 == (cap_t & 0x3fff_ffff) as i32 {
            grow(false);
        }
        triangles.push(t);
    }
}

/// 箱の辺ライン生成: 隅 8 点を変換シームで作り、辺の組を順に出す。
pub fn box_corner_lines(half: &V4, out: &mut Vec<V4>, capacity_flags: u32, mut grow: impl FnMut(i32), mut transform: impl FnMut(&V4, &mut V4)) {
    let capacity = (capacity_flags & 0x3fff_ffff) as i32;
    if capacity < 24 {
        let g = capacity * 2;
        grow(if g > 24 { g } else { 24 });
    }
    let mut corners = [[0.0; 4]; 8];
    for i in 0..8 {
        let mut v = *half;
        if i & 1 != 0 {
            v[0] *= -1.0;
        }
        if i & 2 != 0 {
            v[1] *= -1.0;
        }
        if i & 4 != 0 {
            v[2] *= -1.0;
        }
        transform(&v, &mut corners[i]);
    }
    out.clear();
    for i in 0..8 {
        for bit in [1usize, 2, 4] {
            let j = bit ^ i;
            if i < j {
                out.push(corners[i]);
                out.push(corners[j]);
            }
        }
    }
}

/// 円弧点列の生成: 開始角で回し、刻み角で回しながら区間数+2 点を出す。
pub fn arc_points(
    axis: &V4,
    start_dir: &V4,
    center: &V4,
    start_angle: f32,
    end_angle: f32,
    radius: f32,
    num_segments: i32,
    out: &mut Vec<V4>,
    capacity_flags: u32,
    mut set_rotation: impl FnMut(&V4, f32),
    mut apply_rotation: impl FnMut(&mut V4),
    mut grow: impl FnMut(i32),
) {
    let step = (end_angle - start_angle) / num_segments as f32;
    set_rotation(axis, start_angle);
    let mut current: V4 = [start_dir[0] * radius, start_dir[1] * radius, start_dir[2] * radius, start_dir[3] * radius];
    apply_rotation(&mut current);
    for k in 0..4 {
        current[k] = center[k] + current[k];
    }
    set_rotation(axis, step);
    let count = num_segments + 2;
    let capacity = (capacity_flags & 0x3fff_ffff) as i32;
    if capacity < count {
        let g = capacity * 2;
        grow(if count < g { g } else { count });
    }
    out.clear();
    out.push(current);
    let mut previous = current;
    for _ in 0..=num_segments {
        let mut next: V4 = [previous[0] - center[0], previous[1] - center[1], previous[2] - center[2], previous[3] - center[3]];
        apply_rotation(&mut next);
        for k in 0..4 {
            next[k] = center[k] + next[k];
        }
        out.push(next);
        previous = next;
    }
}

/// 制約データ構築: 子なし・係数 0・有効、両変換を単位化し、橋渡し初期化シームを呼ぶ。
pub fn constraint_data_init(mut init_bridge: impl FnMut()) -> (bool, f32, bool) {
    let result = (false, 0.0, true);
    init_bridge();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::staging_m46b_h::*;
    #[test]
    fn h_checks() {
        let mut out = Vec::new();
        box_edge_lines(&[0.0, 0.0, 0.0, 0.0], &[1.0, 2.0, 3.0, 0.0], 0x8000_0000, &mut out, |_| {});
        assert_eq!(out.len(), 24);
        assert_eq!(out[5], [1.0, 0.0, 0.0, 0.0]);
        let mut bits = [0i32; 40];
        bits[0] = 2;
        bits[3] = 0b100;
        let mut b = false;
        assert!(read_bit(&bits, 2, &mut b));
        let mut words = Vec::new();
        let mut bytes = Vec::new();
        write_entry_keys(&[(5, 0), (7, 0)], &mut words, &mut bytes, 0x8000_0000, 0x8000_0000, |_| {});
        assert_eq!(bytes, [2]);
        assert_eq!(words, [5, 7]);
        let mut pts = Vec::new();
        let mut lens = Vec::new();
        append_path_point(&mut pts, &mut lens, &[0.0, 0.0, 0.0, 0.0], 0x8000_0000, 0x8000_0000, |_| {});
        append_path_point(&mut pts, &mut lens, &[3.0, 4.0, 0.0, 0.0], 0x8000_0000, 0x8000_0000, |_| {});
        assert_eq!(lens, [0.0, 5.0]);
    }
}

