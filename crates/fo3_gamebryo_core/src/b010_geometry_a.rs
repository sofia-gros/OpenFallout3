//! B010 ドラフト: ジオメトリ・距離計算の行群。
//!
//! 頂点・添字の生成、距離場、境界計算など、原典トレースで
//! 計算内容が完全に追える行を再現する。乱数や正規化などの
//! 外部要素はシームとして注入する。


/// 3 成分ベクトル。
pub type Vec3f = [f32; 3];

/// 稲妻形状の生成に必要な数。区間数は設定値が無ければ
/// (レベル < 2 ? 0 : 0xa0) + 0x4b で初期化される。
pub fn bolt_segment_count(cached: &mut u32, quality_level: u32) -> u32 {
    if *cached == 0 {
        *cached = (if quality_level < 2 { 0 } else { 0xa0 }) + 0x4b;
    }
    *cached
}

/// 稲妻形状の頂点と添字を生成する。総数は係数 × 区間数。
/// 三角形数は (総数 + 総数) を 16 ビットへ切り捨て、頂点数は
/// (総数 × 4) を 16 ビットへ切り捨てる。各区間は
/// (-1,-1,0), (1,-1,0), (1,1,0), (-1,1,0) の 4 頂点と
/// (基点, +1, +2, +3, 基点, +2) の 6 添字を持つ。
pub fn build_bolt_shape(per_segment: u32, segments: u32) -> (Vec<Vec3f>, Vec<u16>, u16, u16) {
    let total = per_segment * segments;
    let num_triangles = (total + total) as u16;
    let num_vertices = (total * 4) as u16;
    let corners: [Vec3f; 4] = [
        [-1.0, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [1.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
    ];
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..total {
        let base = (i * 4) as u16;
        vertices.extend_from_slice(&corners);
        indices.extend_from_slice(&[base, base + 1, base + 2, base + 3, base, base + 2]);
    }
    (vertices, indices, num_triangles, num_vertices)
}

/// 草グループのリセット。2 本のバッファを 0 で埋め、各要素の
/// 第 3 成分 (16 バイト要素の +8) を -10.0 にし、共有カウンタから
/// 自身の寄与を引いて寄与を 0 にし、境界更新を行う。
pub fn reset_grass_group(
    counts: &mut [u32],
    blocks: &mut [[f32; 4]],
    shared_total: &mut u32,
    contribution: &mut u32,
    update_bounds: &mut dyn FnMut(),
) {
    for c in counts.iter_mut() {
        *c = 0;
    }
    for b in blocks.iter_mut() {
        *b = [0.0; 4];
    }
    for b in blocks.iter_mut() {
        b[2] = -10.0;
    }
    *shared_total -= *contribution;
    *contribution = 0;
    update_bounds();
}

/// 草グループの破棄前処理。保持ノードへ参照対象を挿入し、親があれば
/// 親へノードを挿入し、参照類を全て空にして、2 件のバッファを解放する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GrassGroupRefs {
    /// 参照対象があるかどうか。
    pub has_referenced: bool,
    /// ノードがあるかどうか。
    pub has_node: bool,
    /// 親があるかどうか。
    pub has_parent: bool,
    /// 予備参照 1。
    pub has_aux_a: bool,
    /// 予備参照 2。
    pub has_aux_b: bool,
    /// バッファ 1 があるかどうか。
    pub has_buffer_a: bool,
    /// バッファ 2 があるかどうか。
    pub has_buffer_b: bool,
}

/// 破棄処理で記録されるイベント。
#[derive(Clone, Debug, PartialEq)]
pub enum GrassDestroyEvent {
    /// ノードへ参照対象を挿入。
    InsertReferenced,
    /// 親へノードを挿入。
    InsertIntoParent,
    /// リセット処理。
    Reset,
    /// バッファ 1 の解放。
    FreeBufferA,
    /// バッファ 2 の解放。
    FreeBufferB,
}

/// 草グループの破棄シーケンス。
pub fn destroy_grass_group(refs: &mut GrassGroupRefs) -> Vec<GrassDestroyEvent> {
    let mut events = vec![GrassDestroyEvent::InsertReferenced];
    if refs.has_parent {
        events.push(GrassDestroyEvent::InsertIntoParent);
    }
    refs.has_referenced = false;
    refs.has_node = false;
    refs.has_aux_a = false;
    refs.has_aux_b = false;
    events.push(GrassDestroyEvent::Reset);
    if refs.has_buffer_a {
        events.push(GrassDestroyEvent::FreeBufferA);
        refs.has_buffer_a = false;
    }
    events.push(GrassDestroyEvent::FreeBufferB);
    refs.has_buffer_b = false;
    events
}

/// 距離場レコードの評価。半径の二乗と比べ、内部なら
/// (1 - 距離 / 半径二乗) × 強さを返す。
/// 種別 0 と 2 は開始点からの距離二乗、種別 1 は線分への射影を使い、
/// 射影が範囲外なら初期値 (大きな値) のままにする。
pub fn falloff_value(
    kind: u32,
    start: Vec3f,
    end: Vec3f,
    point: Vec3f,
    radius: f32,
    strength: f32,
) -> f32 {
    let radius_squared = radius * radius;
    let mut distance = f32::MAX;
    match kind {
        0 | 2 => {
            let offset = [
                start[0] - point[0],
                start[1] - point[1],
                start[2] - point[2],
            ];
            distance = offset[0] * offset[0] + offset[1] * offset[1] + offset[2] * offset[2];
        }
        1 => {
            let direction = [
                end[0] - start[0],
                end[1] - start[1],
                end[2] - start[2],
            ];
            let offset = [
                point[0] - start[0],
                point[1] - start[1],
                point[2] - start[2],
            ];
            let length = direction[0] * direction[0]
                + direction[1] * direction[1]
                + direction[2] * direction[2];
            let projection = direction[0] * offset[0]
                + direction[1] * offset[1]
                + direction[2] * offset[2];
            if !(projection < 0.0 || length < projection) {
                let offset_sq = offset[0] * offset[0]
                    + offset[1] * offset[1]
                    + offset[2] * offset[2];
                distance = offset_sq - projection * projection / length;
            }
        }
        _ => {}
    }
    if distance < radius_squared {
        (1.0 - distance / radius_squared) * strength
    } else {
        0.0
    }
}

/// 重心からの距離で要素を並べ替える。重心は原点初期値に各位置を
/// 加えた合計を件数で割ったもの。並べ替えは選択ソートで、
/// 距離列と要素列を同時に交換する。
pub fn sort_entries_by_centroid_distance(entries: &mut Vec<(Vec3f, i32)>) {
    let n = entries.len();
    if n == 0 {
        return;
    }
    let mut center = [0.0_f32; 3];
    let mut points = Vec::with_capacity(n);
    for (pos, _) in entries.iter() {
        points.push(*pos);
        center[0] += pos[0];
        center[1] += pos[1];
        center[2] += pos[2];
    }
    let reciprocal = 1.0 / n as f32;
    center[0] *= reciprocal;
    center[1] *= reciprocal;
    center[2] *= reciprocal;
    let mut distances: Vec<f32> = points
        .iter()
        .map(|p| {
            let d = [p[0] - center[0], p[1] - center[1], p[2] - center[2]];
            d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
        })
        .collect();
    for i in 0..n - 1 {
        let mut best = distances[i];
        let mut k = i;
        for j in i + 1..n {
            if best > distances[j] {
                best = distances[j];
                k = j;
            }
        }
        if i != k {
            distances.swap(i, k);
            entries.swap(i, k);
        }
    }
}

/// 箱の軸方向への切り取り。主軸方向の面で点を切り、他 2 軸について
/// 範囲外なら二乗距離へ寄与を加えて範囲端へ寄せる。
pub fn clip_point_to_box_axis(
    extents: &[f32; 3],
    direction: &[f32; 3],
    point: &mut [f32; 3],
    axis0: usize,
    axis1: usize,
    axis2: usize,
    param: &mut f32,
    sqr_distance: &mut f32,
) {
    let dir = direction[axis0];
    *param = (extents[axis0] - point[axis0]) / dir;
    point[axis0] = extents[axis0];
    for axis in [axis1, axis2] {
        if point[axis] < -extents[axis] {
            let mut delta = point[axis];
            delta += extents[axis];
            *sqr_distance += delta * delta;
            point[axis] = -extents[axis];
        } else if point[axis] > extents[axis] {
            let delta = point[axis] - extents[axis];
            *sqr_distance += delta * delta;
            point[axis] = extents[axis];
        }
    }
}

/// 有向箱に対する線分の二乗距離。差分を箱軸へ射影し、方向成分が
/// 負の軸は符号を反転させる。方向の正負の組合わせで面・辺・頂点の
/// 各処理へ分岐し、パラメータが [下限, 1] に入れば反射を戻して
/// 接触点を出力し、1 を超えれば終点で再評価する。下限未満なら
/// パラメータ 0 で始点を評価する。下限値はシームとして受ける。
#[allow(clippy::too_many_arguments)]
pub fn segment_obb_sqr_distance(
    origin: Vec3f,
    dir: Vec3f,
    center: Vec3f,
    axes: [Vec3f; 3],
    extents: [f32; 3],
    lower_bound: f32,
    face_case: &mut dyn FnMut(&[f32; 3], &mut [f32; 3], &mut f32, &mut f32),
    edge_case: &mut dyn FnMut(usize, usize, usize, &[f32; 3], &mut [f32; 3], &mut f32, &mut f32),
    point_case: &mut dyn FnMut(&[f32; 3], &mut [f32; 3], &mut f32),
    out_l: &mut f32,
    out_b: &mut [f32; 3],
) -> f32 {
    let diff = [
        origin[0] - center[0],
        origin[1] - center[1],
        origin[2] - center[2],
    ];
    let dot = |a: Vec3f, b: Vec3f| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut pnt = [
        dot(axes[0], diff),
        dot(axes[1], diff),
        dot(axes[2], diff),
    ];
    let mut world = [dot(axes[0], dir), dot(axes[1], dir), dot(axes[2], dir)];
    let mut reflect = [false; 3];
    for i in 0..3 {
        if world[i] < 0.0 {
            pnt[i] = -pnt[i];
            world[i] = -world[i];
            reflect[i] = true;
        }
    }
    let mut sqr_distance = 0.0_f32;
    *out_l = 0.0;
    if world[0] > 0.0 {
        if world[1] > 0.0 {
            if world[2] > 0.0 {
                face_case(&extents, &mut pnt, out_l, &mut sqr_distance);
            } else {
                edge_case(0, 1, 2, &extents, &mut pnt, out_l, &mut sqr_distance);
            }
        } else if world[2] > 0.0 {
            edge_case(0, 2, 1, &extents, &mut pnt, out_l, &mut sqr_distance);
        } else {
            clip_point_to_box_axis(&extents, &world, &mut pnt, 0, 1, 2, out_l, &mut sqr_distance);
        }
    } else if world[1] > 0.0 {
        if world[2] > 0.0 {
            edge_case(1, 2, 0, &extents, &mut pnt, out_l, &mut sqr_distance);
        } else {
            clip_point_to_box_axis(&extents, &world, &mut pnt, 1, 0, 2, out_l, &mut sqr_distance);
        }
    } else if world[2] > 0.0 {
        clip_point_to_box_axis(&extents, &world, &mut pnt, 2, 0, 1, out_l, &mut sqr_distance);
    } else {
        point_case(&extents, &mut pnt, &mut sqr_distance);
    }
    if *out_l >= lower_bound {
        if *out_l <= 1.0 {
            for i in 0..3 {
                if reflect[i] {
                    pnt[i] = -pnt[i];
                }
            }
            out_b[0] = pnt[0];
            out_b[1] = pnt[1];
            out_b[2] = pnt[2];
        } else {
            *out_l = 1.0;
            let end = [
                origin[0] + dir[0],
                origin[1] + dir[1],
                origin[2] + dir[2],
            ];
            sqr_distance = point_case_distance(&end, center, axes, extents, out_b);
        }
    } else {
        *out_l = 0.0;
        sqr_distance = point_case_distance(&origin, center, axes, extents, out_b);
    }
    sqr_distance
}

/// 点と有向箱の二乗距離 (接触点つき)。軸射影して範囲へ寄せ、
/// 寄与の合計を返す素朴な評価をシーム既定として使う。
pub fn point_case_distance(
    point: &Vec3f,
    center: Vec3f,
    axes: [Vec3f; 3],
    extents: [f32; 3],
    out_b: &mut [f32; 3],
) -> f32 {
    let diff = [
        point[0] - center[0],
        point[1] - center[1],
        point[2] - center[2],
    ];
    let dot = |a: Vec3f, b: Vec3f| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut total = 0.0_f32;
    for i in 0..3 {
        let mut v = dot(axes[i], diff);
        if v < -extents[i] {
            let d = v + extents[i];
            total += d * d;
            v = -extents[i];
        } else if v > extents[i] {
            let d = v - extents[i];
            total += d * d;
            v = extents[i];
        }
        out_b[i] = v;
    }
    total
}

