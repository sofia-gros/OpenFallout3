//! B110 ナビメッシュ状態まわりの下書き。
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として分離し、
//! 制御構造・代入順序・定数は正典トレース通りに写す。検証は後段フェーズ。

use crate::b110_geom::Pt3;

/// グリッドセル（三角形インデックスの集合）。
#[derive(Clone, Debug, Default)]
pub struct GridCell {
    pub items: Vec<u16>,
}

/// 三角形グリッドのモデル。
#[derive(Clone, Debug, Default)]
pub struct TriGrid {
    pub stride: usize,
    pub cells: Vec<GridCell>,
}

/// 台帳 G013:2 — 三角形範囲をグリッドへ登録する。
/// 点→(行,列) 変換はシーム。mn/mx の z はループ前に 0、x/y は反復ごとに最大値で初期化。
pub fn grid_register_triangles(
    first: u16,
    last: u16,
    vertices: &[Pt3],
    triangles: &[[u16; 3]],
    grid: &mut TriGrid,
    point_to_cell: &dyn Fn(&Pt3) -> (u32, u32),
) -> bool {
    let mut i = first;
    if i <= last {
        let mut mn = Pt3::default();
        let mut mx = Pt3::default();
        mn.z = 0.0;
        mx.z = 0.0;
        loop {
            mn.x = f32::MAX;
            mn.y = f32::MAX;
            mx.x = -f32::MAX;
            mx.y = -f32::MAX;
            let t = &triangles[i as usize];
            for k in 0..3 {
                let v = vertices[t[k] as usize];
                if v.x < mn.x {
                    mn.x = v.x;
                }
                if v.y < mn.y {
                    mn.y = v.y;
                }
                if v.z < mn.z {
                    mn.z = v.z;
                }
                if v.x > mx.x {
                    mx.x = v.x;
                }
                if v.y > mx.y {
                    mx.y = v.y;
                }
                if v.z > mx.z {
                    mx.z = v.z;
                }
            }
            let (row0, col0) = point_to_cell(&mn);
            let (row1, col1) = point_to_cell(&mx);
            let mut r = row0;
            while r <= row1 {
                let mut c = col0;
                while c <= col1 {
                    let idx = grid.stride * r as usize + c as usize;
                    if idx < grid.cells.len() {
                        grid.cells[idx].items.push(i);
                    }
                    c += 1;
                }
                r += 1;
            }
            i = i.wrapping_add(1);
            if i > last {
                break;
            }
        }
    }
    true
}

/// 台帳 G013:3 — 円盤内のランダム点探索（最大8回試行）。
/// 乱数・包含判定・射影はシーム。offset の z は初期値（全域点シーム）を保持する。
pub fn random_point_in_disc(
    origin: Pt3,
    radius: f32,
    initial_offset: Pt3,
    output: &mut Pt3,
    random_range: &mut dyn FnMut(f32, f32) -> f32,
    find_triangle: &dyn Fn(&Pt3) -> u16,
    project: &dyn Fn(Pt3, f32) -> Pt3,
    project_constant: f32,
) -> bool {
    let mut found = false;
    let mut offset = initial_offset;
    let mut candidate = Pt3::default();
    for _attempt in 0..8 {
        if found {
            break;
        }
        let x = random_range(-radius, radius);
        let extent = (radius * radius - x * x).sqrt();
        let y = random_range(-extent, extent);
        offset.x = x;
        offset.y = y;
        candidate.x = origin.x + offset.x;
        candidate.y = origin.y + offset.y;
        candidate.z = origin.z + offset.z;
        found = find_triangle(&candidate) != 0xffff;
    }
    if !found {
        return false;
    }
    offset.x = origin.x + offset.x;
    offset.y = origin.y + offset.y;
    offset.z = origin.z + offset.z;
    *output = project(offset, project_constant);
    true
}

/// 台帳 G013:8 — 面の3インデックスのうち集合に存在するものを集める。
pub fn collect_found_indices(
    face_indices: [u16; 3],
    out: &mut Vec<u16>,
    find: &dyn Fn(u16) -> i32,
) -> u32 {
    out.clear();
    let mut found: u32 = 0;
    for i in 0..3 {
        let value = face_indices[i];
        if find(value) != -1 {
            out.push(value);
            found += 1;
        }
    }
    found
}

/// 台帳 G013:17 — 境界マップ版の収集。マップ未構築なら構築シームを呼ぶ。
/// 末尾の追加スロット（0xFFFF でない場合）は out の末尾位置へ直接書く。
pub fn collect_boundary_indices(
    face_indices: [u16; 3],
    extra_slot: Option<u16>,
    map_empty: bool,
    out: &mut Vec<u16>,
    build_map: &mut dyn FnMut(),
    map_contains: &dyn Fn(u16) -> bool,
) -> u32 {
    if map_empty {
        build_map();
    }
    out.clear();
    let mut found: u32 = 0;
    for i in 0..3 {
        let value = face_indices[i];
        if map_contains(value) {
            out.push(value);
            found += 1;
        }
    }
    if let Some(p) = extra_slot {
        if p != 0xffff {
            out.push(p);
            return found + 1;
        }
    }
    found
}

/// 台帳 G013:12 — 全要素を末尾から先頭へ除去シームで処理する。
pub fn remove_all_reverse(count: i32, remove_at: &mut dyn FnMut(i32)) {
    let mut pair = ();
    let _ = &mut pair;
    let mut i = count - 1;
    while i != -1 {
        remove_at(i);
        i -= 1;
    }
}

/// 台帳 G013:15 — キーからインデックスを引き、-1 なら false、 else 除去結果を返す。
pub fn lookup_then_remove(
    key: i32,
    value: i32,
    find_index: &dyn Fn(i32) -> i32,
    remove_at: &dyn Fn(i32, i32) -> bool,
) -> bool {
    let index = find_index(key);
    if index == -1 {
        return false;
    }
    remove_at(index, value)
}

/// 台帳 G013:18 — マップが空なら構築してから引く。
pub fn map_lookup_with_build<K: Copy, V>(
    map_count: usize,
    key: K,
    build: &mut dyn FnMut(),
    lookup: &dyn Fn(K) -> Option<V>,
) -> Option<V> {
    if map_count == 0 {
        build();
    }
    lookup(key)
}

/// 台帳 G013:14（部分）— ドア障害物のオフセット方向決定までの中核。
/// extent の最小成分軸に負方向オフセットを作る。scale は未特定定数のシーム。
/// 収集・登録部分は未モデル化のため部分着地として分離する。
pub fn door_obstacle_offset(bounds_min: Pt3, bounds_max: Pt3, scale: f32) -> Pt3 {
    let extent = Pt3::new(
        bounds_max.x - bounds_min.x,
        bounds_max.y - bounds_min.y,
        bounds_max.z - bounds_min.z,
    );
    let mut offset = Pt3::default();
    let x = (extent.x as f64).abs() as f32;
    let compare_x = x;
    let y = (extent.y as f64).abs();
    if compare_x < y as f32 {
        let minimum = x;
        let z = (extent.z as f64).abs() as f32;
        if minimum < z {
            offset.x = -x * scale;
        } else {
            offset.z = -z * scale;
        }
    } else {
        let minimum = y as f32;
        let z = (extent.z as f64).abs() as f32;
        if minimum < z {
            offset.y = -(y as f32) * scale;
        } else {
            offset.z = -z * scale;
        }
    }
    offset
}

/// 台帳 G013:24 — 境界ボックス＋三角形高さによる点包含。
/// z には全域許容値（シーム引数）の余裕があり、メッシュがある場合は
/// 各面について高さ差テスト（G013:314、深さ=上下z差）を通れば true。
pub fn bounds_contains(
    lower: Pt3,
    upper: Pt3,
    point: Pt3,
    z_tolerance: f32,
    faces: Option<&[(Pt3, Pt3, Pt3)]>,
) -> bool {
    if point.x >= lower.x
        && point.x <= upper.x
        && point.y >= lower.y
        && point.y <= upper.y
        && point.z >= lower.z - z_tolerance
        && point.z <= upper.z + z_tolerance
    {
        if let Some(faces) = faces {
            let depth = upper.z - lower.z;
            let mut i = 0usize;
            if i >= faces.len() {
                return false;
            }
            loop {
                let (a, b, c) = faces[i];
                let mut result = 0.0f32;
                if crate::b110_geom::triangle_height_diff(a, b, c, point, &mut result, depth, depth) {
                    return true;
                }
                i += 1;
                if i >= faces.len() {
                    break;
                }
            }
            return false;
        }
        return true;
    }
    false
}

/// 台帳 G013:44 — short 配列に値が含まれるか（1/0）。不在は内部で 0xFFFFFFFF を使う。
pub fn short_array_contains(values: &[i16], needle: i16) -> u8 {
    let n = values.len();
    let mut i: usize = 0;
    let mut result: u32 = 0xffff_ffff;
    if n > 0 {
        loop {
            if values[i] == needle {
                result = i as u32;
                break;
            }
            i += 1;
            if i >= n {
                result = 0xffff_ffff;
                break;
            }
        }
    }
    if result != 0xffff_ffff {
        1
    } else {
        0
    }
}

/// 台帳 G013:45 — 配列群のうち index 番目にキーが含まれるか。
pub fn key_in_nth_array(arrays: &[Vec<u16>], index: usize, key: u16) -> bool {
    arrays[index].iter().any(|&v| v == key)
}

/// 台帳 G013:52 — ゼロでない先頭と 0xffff でない第2フィールドの複合判定。
pub fn header_pair_valid(first: u32, second: u16) -> u8 {
    if first == 0 {
        return 0;
    }
    (second != 0xffff) as u8
}

