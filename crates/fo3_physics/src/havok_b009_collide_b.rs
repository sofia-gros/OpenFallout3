//! B009 バンドル（衝突判定まわり第 2 群）の下書き移植。
//!
//! 凸型頂点接続テーブル、三角形形状の溶接情報、球と三角形の接触、
//! 形状コレクションのレイキャストと最大射影、断片コレクションの
//! 境界ボックス、三サンプル高さフィールドまわりの処理を収める。

/// 凸型形状の頂点接続テーブル（面ごとの頂点番号の並び）。
#[derive(Clone, Debug, Default)]
pub struct ConvexVerticesConnectivity {
    /// 全面を通した頂点番号の並び。
    pub vertex_indices: Vec<u16>,
    /// 面ごとの頂点数。
    pub num_vertices_per_face: Vec<u8>,
}

/// 接続テーブルを空にする。頂点番号と面ごとの頂点数の両方を 0 件にする。
pub fn convex_vertices_connectivity_clear(connectivity: &mut ConvexVerticesConnectivity) {
    connectivity.vertex_indices.clear();
    connectivity.num_vertices_per_face.clear();
}

/// 接続テーブルへ 1 面分の頂点番号を書き足す。
///
/// 面の頂点数を 1 バイトで記録し、続けて各頂点番号を 2 バイトで記録する。
pub fn convex_vertices_connectivity_write_face(
    connectivity: &mut ConvexVerticesConnectivity,
    values: &[i32],
) {
    connectivity.num_vertices_per_face.push(values.len() as u8);
    for value in values {
        connectivity.vertex_indices.push(*value as u16);
    }
}

/// 三角形形状の溶接情報から、指定した辺の溶接種別を取り出す。
///
/// 辺ごとに 5 ビットずつ詰め込まれているため、辺番号の 5 倍だけ
/// ずらして下位 5 ビットを読む。
pub fn triangle_welding_type(welding_info: u16, edge: i32) -> i32 {
    let shift = edge * 5;
    (((welding_info as u32) >> shift) & 31) as i32
}

/// 溶接情報のパディング量から、溶接情報全体の大きさを返す。
pub fn triangle_welding_info_size(welding_padding: u8) -> i32 {
    (welding_padding as i32 + 1) * 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welding_type_extracts_five_bits() {
        // 0xABCD を 5 ビットずらすと 0x55E、その下位 5 ビットは 30。
        assert_eq!(triangle_welding_type(0xABCD, 1), 30);
        assert_eq!(triangle_welding_type(0xABCD, 0), 0x0D);
    }

    #[test]
    fn welding_info_size_scales_padding() {
        assert_eq!(triangle_welding_info_size(2), 9);
        assert_eq!(triangle_welding_info_size(0), 3);
    }

    #[test]
    fn connectivity_writer_appends_face() {
        let mut connectivity = ConvexVerticesConnectivity::default();
        convex_vertices_connectivity_write_face(&mut connectivity, &[5, 6, 7]);
        assert_eq!(connectivity.num_vertices_per_face, vec![3u8]);
        assert_eq!(connectivity.vertex_indices, vec![5u16, 6, 7]);
        convex_vertices_connectivity_clear(&mut connectivity);
        assert!(connectivity.vertex_indices.is_empty());
        assert!(connectivity.num_vertices_per_face.is_empty());
    }
}

/// 球と三角形の貫通結果（距離と法線）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereTrianglePenetration {
    /// 球中心から三角形までの距離。
    pub distance: f32,
    /// 接触法線。
    pub normal: [f32; 4],
}

/// 球と三角形の接触出力。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereTriangleContactOut {
    /// 接触点。
    pub point: [f32; 4],
    /// 接触法線。
    pub normal: [f32; 4],
    /// 分離距離。
    pub distance: f32,
}

/// 球と三角形の接触を調べる。
///
/// 三角形の 3 頂点を変換行列の列ベクトルで変換し（頂点番号の
/// 大きい順に処理する）、貫通判定に渡す。貫通距離が
/// 許容距離＋両半径未満なら、接触点・法線・分離距離を書き込み、
/// 貫通判定の戻り値が 0 でないかどうかで 1 か 2 を返す。
/// 貫通判定そのものは未モデル化のため継ぎ目として受け取る。
#[allow(clippy::too_many_arguments)]
pub fn sphere_triangle_contact(
    sphere_center: [f32; 4],
    sphere_radius: f32,
    triangle_vertices: [[f32; 4]; 3],
    triangle_radius: f32,
    transform_columns: [[f32; 4]; 4],
    tolerance_distance: f32,
    penetration: &dyn Fn(&[f32; 4], &[[f32; 4]; 3]) -> (i32, SphereTrianglePenetration),
    out: &mut SphereTriangleContactOut,
) -> i32 {
    let mut transformed = [[0.0f32; 4]; 3];
    let mut index = 2i32;
    loop {
        let vertex = triangle_vertices[index as usize];
        for component in 0..4 {
            transformed[index as usize][component] = transform_columns[0][component] * vertex[0]
                + transform_columns[1][component] * vertex[1]
                + transform_columns[2][component] * vertex[2]
                + transform_columns[3][component];
        }
        index -= 1;
        if index < 0 {
            break;
        }
    }
    let (result, pen) = penetration(&sphere_center, &transformed);
    let combined_radius = sphere_radius + triangle_radius;
    let threshold = tolerance_distance + combined_radius;
    if pen.distance < threshold {
        let residual = triangle_radius - pen.distance;
        let separation = pen.distance as f64 - combined_radius as f64;
        for component in 0..4 {
            out.point[component] = pen.normal[component] * residual + sphere_center[component];
            out.normal[component] = pen.normal[component];
        }
        out.distance = separation as f32;
        return 1 + i32::from(result != 0);
    }
    0
}

/// 形状コレクションのレイキャスト出力。
#[derive(Clone, Debug, Default)]
pub struct ShapeCollectionRayCastOutput {
    /// 現在書き込み中の形状キー位置。
    pub shape_key_index: usize,
    /// ヒットした形状キーの記録先。
    pub shape_keys: Vec<u32>,
}

/// 形状コレクション全体へレイキャストする。
///
/// 子形状のキーを順にたどり、フィルタがある場合は有効なキーだけを
/// 子形状へレイキャストする。ヒットした最後のキーを記録し、
/// ヒットがあったかどうかを返す。子形状のレイキャストとフィルタ
/// 判定は継ぎ目として受け取る。
pub fn shape_collection_ray_cast(
    shape_keys_in_order: &[u32],
    filter: Option<&dyn Fn(u32) -> bool>,
    cast_child: &mut dyn FnMut(u32) -> bool,
    output: &mut ShapeCollectionRayCastOutput,
) -> bool {
    output.shape_key_index += 1;
    let mut hit_key = u32::MAX;
    for &key in shape_keys_in_order {
        if let Some(filter) = filter {
            if !filter(key) {
                continue;
            }
        }
        if cast_child(key) {
            hit_key = key;
        }
    }
    output.shape_key_index -= 1;
    if hit_key != u32::MAX {
        output.shape_keys[output.shape_key_index] = hit_key;
    }
    hit_key != u32::MAX
}

/// 三角形ストリップ形状群の最大射影を返す。
///
/// 初期値は -3.40282e38（原典の負の最大値定数）。各子形状の射影が
/// 現在の最大値以上なら置き換える、という比較の形をそのまま写す。
/// 子形状の列挙と射影取得は継ぎ目として受け取る。
pub fn packed_tri_strips_max_projection(
    shape_indices_in_order: &[i32],
    max_projection_of: &mut dyn FnMut(i32) -> f32,
) -> f32 {
    let mut max_projection: f32 = -3.40282e38;
    for &index in shape_indices_in_order {
        let current = max_projection_of(index);
        if !(max_projection > current) {
            max_projection = current;
        }
    }
    max_projection
}

/// 断片コレクション全体の境界ボックスを求める。
///
/// 初期値は最小側が +3.40282e38、最大側が -3.40282e38。
/// 子形状ごとに境界ボックスを取り、成分ごとの最小・最大で広げる。
/// 子形状の境界ボックス取得は継ぎ目として受け取る。
pub fn piece_collection_get_aabb(
    shape_keys_in_order: &[i32],
    child_aabb: &mut dyn FnMut(i32) -> ([f32; 4], [f32; 4]),
) -> ([f32; 4], [f32; 4]) {
    let mut minimum: [f32; 4] = [3.40282e38, 3.40282e38, 3.40282e38, 0.0];
    let mut maximum: [f32; 4] = [-3.40282e38, -3.40282e38, -3.40282e38, 0.0];
    for &key in shape_keys_in_order {
        let (child_minimum, child_maximum) = child_aabb(key);
        for component in 0..4 {
            minimum[component] = minimum[component].min(child_minimum[component]);
            maximum[component] = maximum[component].max(child_maximum[component]);
        }
    }
    (minimum, maximum)
}

/// 高さフィールド BV ツリー形状の処理バッファ実行。
///
/// 変換から境界ボックスを計算し、その結果を当たり判定の収集へ
/// そのまま渡す。どちらの処理も未モデル化のため継ぎ目として
/// 受け取り、この関数は呼び出し順序だけを固定する。
pub fn tri_sampled_bvtree_process_buffer<Bounds>(
    a: i32,
    b: i32,
    c: f32,
    d: i32,
    compute_bounds: impl FnOnce(i32, i32, f32) -> Bounds,
    collect_hits: impl FnOnce(&Bounds, i32),
) {
    let buffer = compute_bounds(a, b, c);
    collect_hits(&buffer, d);
}

/// 三サンプル高さフィールドコレクションの次のキーを返す。
///
/// キーの最下位ビットが 0 なら立てて返す。立っている場合は
/// X 方向の添字を進め、上限に達したら Z 方向を進めて X を 0 に
/// 戻す。Z も上限に達したら -1 を返す。
pub fn tri_sampled_collection_next_key(key: u32, x_resolution: u32, z_resolution: u32) -> i32 {
    if (key & 1) == 0 {
        return (key | 1) as i32;
    }
    let mut high = key >> 16;
    let mut index = ((key >> 1) & 0x7fff) + 1;
    let x_limit = x_resolution - 1;
    if index == x_limit {
        let z_limit = z_resolution - 1;
        high += 1;
        index = 0;
        if high == z_limit {
            return -1;
        }
    }
    (((high << 15) + index) * 2) as i32
}

/// 三サンプル高さフィールドコレクションの読み取り状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct TriSampledReaderState {
    /// 読み取り済み大きさの記録欄。
    pub stored_size: i32,
    /// 本体直後の内蔵バッファを使うかどうか。
    pub uses_inline_buffer: bool,
}

/// コレクションからの塊読み取り。大きさの上限を守るか確認する。
///
/// 上限は引数 b から 0x24 を引いたもの。仮想関数経由の読み取りが
/// 負か上限超過なら -1 を返す。内蔵バッファ使用時は記録欄を 0 に
/// して読み取り量＋0x24 を返し、そうでなければ記録欄へ読み取り量を
/// 書いて 0x30 を返す。読み取り自体は継ぎ目として受け取る。
pub fn tri_sampled_collection_read_chunk(
    state: &mut TriSampledReaderState,
    a: i32,
    b: i32,
    read_via_vtable: impl FnOnce(i32, i32) -> i32,
) -> i32 {
    let limit = b - 0x24;
    let read_count = read_via_vtable(a, limit);
    if read_count < 0 || read_count > limit {
        return -1;
    }
    if state.uses_inline_buffer {
        state.stored_size = 0;
        return read_count + 0x24;
    }
    state.stored_size = read_count;
    0x30
}

#[cfg(test)]
mod tests_b {
    use super::*;

    #[test]
    fn sphere_triangle_contact_reports_hit() {
        let mut out = SphereTriangleContactOut::default();
        let result = sphere_triangle_contact(
            [0.0, 0.0, 0.0, 0.0],
            1.0,
            [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
            0.25,
            [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 0.0]],
            0.0,
            &|_center, _verts| {
                (
                    1,
                    SphereTrianglePenetration { distance: 0.5, normal: [0.0, 0.0, 1.0, 0.0] },
                )
            },
            &mut out,
        );
        assert_eq!(result, 2);
        assert_eq!(out.point, [0.0, 0.0, -0.25, 0.0]);
        assert_eq!(out.distance, -0.75);
    }

    #[test]
    fn shape_collection_ray_cast_records_last_hit() {
        let mut output = ShapeCollectionRayCastOutput { shape_key_index: 0, shape_keys: vec![0; 4] };
        let hit = shape_collection_ray_cast(&[10, 20, 30], None, &mut |key| key != 20, &mut output);
        assert!(hit);
        assert_eq!(output.shape_keys[0], 30);
        assert_eq!(output.shape_key_index, 0);
    }

    #[test]
    fn max_projection_takes_largest() {
        let values = [2.0f32, 5.0, 3.0];
        let mut iter = values.iter();
        let result = packed_tri_strips_max_projection(&[0, 1, 2], &mut |_i| *iter.next().unwrap());
        assert_eq!(result, 5.0);
    }

    #[test]
    fn piece_collection_aabb_expands() {
        let (minimum, maximum) = piece_collection_get_aabb(&[1, 2], &mut |key| {
            if key == 1 {
                ([0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 1.0, 0.0])
            } else {
                ([-1.0, 2.0, 0.0, 0.0], [0.5, 3.0, 1.0, 0.0])
            }
        });
        assert_eq!(minimum, [-1.0, 0.0, 0.0, 0.0]);
        assert_eq!(maximum, [1.0, 3.0, 1.0, 0.0]);
    }

    #[test]
    fn next_key_walks_and_wraps() {
        assert_eq!(tri_sampled_collection_next_key(4, 10, 10), 5);
        assert_eq!(tri_sampled_collection_next_key(1, 10, 10), 2);
        // X 添字が上限 9 に達するキーは Z を進めて 65536 を返す。
        assert_eq!(tri_sampled_collection_next_key(17, 10, 10), 65536);
    }

    #[test]
    fn read_chunk_respects_limit() {
        let mut state = TriSampledReaderState { stored_size: 7, uses_inline_buffer: false };
        assert_eq!(tri_sampled_collection_read_chunk(&mut state, 0, 0x30, |_a, _limit| 4), 0x30);
        assert_eq!(state.stored_size, 4);
        assert_eq!(tri_sampled_collection_read_chunk(&mut state, 0, 0x30, |_a, _limit| 99), -1);
    }
}
