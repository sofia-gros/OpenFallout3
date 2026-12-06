//! Havok 系エージェント／衝突ディスパッチの下書き。
//! 形状変換・最近接点計算など外部計算は名前つきシームで受ける。

use crate::Vec4;

/// 接触点（位置＋分離法線。w は距離）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactPoint {
    /// 位置
    pub position: Vec4,
    /// 分離法線（w＝距離）
    pub separating_normal: Vec4,
}

/// カプセル vs 三角形：2 点のうち近い方を代表法線に選び、最大 3 点を登録する。
/// 点群計算・接触点 ID 採番はシーム。戻り値は登録数。
#[allow(clippy::too_many_arguments)]
pub fn capsule_vs_triangle_contacts(
    points: [ContactPoint; 3],
    tolerance: f32,
    existing_ids: &mut [u16; 3],
    separating_normal_out: &mut Vec4,
    mut reserve: impl FnMut() -> bool,
    mut add_point: impl FnMut(usize) -> u16,
    mut remove_point: impl FnMut(u16),
    out_points: &mut Vec<ContactPoint>,
    representative: &mut Option<usize>,
) -> usize {
    let closest = if points[0].separating_normal.w < points[1].separating_normal.w {
        *separating_normal_out = points[0].separating_normal;
        0
    } else {
        *separating_normal_out = points[1].separating_normal;
        1
    };
    let mut num = 0usize;
    for i in 0..3 {
        let mut cp_id = existing_ids[i];
        if points[i].separating_normal.w < tolerance {
            if cp_id == 0xffff {
                if reserve() {
                    // 予約成功時は採番シームへ進む流れと等価に扱う
                    cp_id = add_point(i);
                } else {
                    cp_id = add_point(i);
                }
                if cp_id == 0xffff {
                    existing_ids[i] = cp_id;
                    continue;
                }
            }
            out_points.push(points[i]);
            num += 1;
            if i == closest {
                *representative = Some(out_points.len() - 1);
            }
        } else if cp_id != 0xffff {
            remove_point(cp_id);
            cp_id = 0xffff;
        }
        existing_ids[i] = cp_id;
    }
    num
}

/// カプセル同士：3 点全ての距離を許容値で初期化してから最近接計算シームを呼ぶ。
pub fn capsule_capsule_init(points: &mut [ContactPoint; 3], tolerance: f32, collide: impl FnOnce(&mut [ContactPoint; 3])) {
    for p in points.iter_mut() {
        p.separating_normal.w = tolerance;
    }
    collide(points);
}

/// 球 vs 箱：相対ベクトルを箱の半extentで符号付きクランプし、変換して距離二乗が半径和二乗未満なら通知する。
pub fn sphere_box_overlap(
    relative: Vec4,
    half_extents: Vec4,
    transform_row: [[f32; 4]; 4],
    center: Vec4,
    sphere_radius: f32,
    box_radius: f32,
    notify: impl FnOnce(),
) {
    let mut w = Vec4::new(relative.x.abs(), relative.y.abs(), relative.z.abs(), 0.0);
    if !(w.x < half_extents.x) {
        w.x = half_extents.x;
    }
    if !(w.y < half_extents.y) {
        w.y = half_extents.y;
    }
    if !(w.z < half_extents.z) {
        w.z = half_extents.z;
    }
    w.x = f32::from_bits((w.x.to_bits()) ^ (relative.x.to_bits() & 0x8000_0000));
    w.y = f32::from_bits((w.y.to_bits()) ^ (relative.y.to_bits() & 0x8000_0000));
    w.z = f32::from_bits((w.z.to_bits()) ^ (relative.z.to_bits() & 0x8000_0000));
    let t = Vec4::new(
        transform_row[0][0] * w.x + transform_row[1][0] * w.y + transform_row[2][0] * w.z + transform_row[3][0],
        transform_row[0][1] * w.x + transform_row[1][1] * w.y + transform_row[2][1] * w.z + transform_row[3][1],
        transform_row[0][2] * w.x + transform_row[1][2] * w.y + transform_row[2][2] * w.z + transform_row[3][2],
        0.0,
    );
    let df = t.sub3(&center);
    let rad = box_radius + sphere_radius;
    if df.length_squared3() < rad * rad {
        notify();
    }
}

/// 球 vs 箱（コレクタ版）：最近接があればコレクタへ追加する。
pub fn sphere_box_collect(compute_closest: impl FnOnce() -> Option<ContactPoint>, add: impl FnOnce(ContactPoint)) {
    if let Some(cp) = compute_closest() {
        add(cp);
    }
}

/// 箱同士エージェントの半径ベクトル（半extent＋半径を全成分へ）。
pub fn box_radius_vector(half_extents: Vec4, radius: f32) -> Vec4 {
    Vec4::new(
        half_extents.x + radius,
        half_extents.y + radius,
        half_extents.z + radius,
        half_extents.w + radius,
    )
}

/// 形状コレクション走査：有効な子ごとに型表を引き、ルートのフラグで型 11 を 9 へ読み替えてからディスパッチする。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_shape_collection(
    keys: impl Iterator<Item = i32>,
    mut is_enabled: impl FnMut(i32) -> bool,
    mut child_type: impl FnMut(i32) -> u32,
    type_b_initial: u32,
    root_flag_0x2000: bool,
    agent_table: &[[u32; 16]; 16],
    mut dispatch: impl FnMut(i32, u32),
) {
    let mut type_b = type_b_initial;
    for key in keys {
        if key == -1 {
            break;
        }
        if !is_enabled(key) {
            continue;
        }
        let type_a = child_type(key);
        if type_b == 11 && root_flag_0x2000 {
            type_b = 9;
        }
        let agent = agent_table[type_a as usize][type_b as usize];
        dispatch(key, agent);
    }
}

/// マルチ球ディスパッチ（線形キャスト版）：各球を回転させて子球として処理関数へ渡す。早期終了なし。
pub fn dispatch_multi_sphere_linear(
    spheres: &[Vec4],
    rotation: [[f32; 3]; 3],
    origin: Vec4,
    type_b: u32,
    mut dispatch: impl FnMut(usize, Vec4, f32, u32),
) {
    for (i, v) in spheres.iter().enumerate() {
        let rotated = Vec4::new(
            rotation[1][0] * v.y + rotation[0][0] * v.x + rotation[2][0] * v.z,
            rotation[1][1] * v.y + rotation[0][1] * v.x + rotation[2][1] * v.z,
            rotation[1][2] * v.y + rotation[0][2] * v.x + rotation[2][2] * v.z,
            0.0,
        );
        let pos = Vec4::new(origin.x + rotated.x, origin.y + rotated.y, origin.z + rotated.z, 0.0);
        dispatch(i, pos, v.w, type_b);
    }
}

/// マルチ球ディスパッチ（コレクタ版）：コレクタが早期終了を返した時点で止まる。
pub fn dispatch_multi_sphere_collector(
    spheres: &[Vec4],
    rotation: [[f32; 3]; 3],
    origin: Vec4,
    type_b: u32,
    mut dispatch: impl FnMut(usize, Vec4, f32, u32) -> bool,
) {
    for (i, v) in spheres.iter().enumerate() {
        let rotated = Vec4::new(
            rotation[1][0] * v.y + rotation[0][0] * v.x + rotation[2][0] * v.z,
            rotation[1][1] * v.y + rotation[0][1] * v.x + rotation[2][1] * v.z,
            rotation[1][2] * v.y + rotation[0][2] * v.x + rotation[2][2] * v.z,
            0.0,
        );
        let pos = Vec4::new(origin.x + rotated.x, origin.y + rotated.y, origin.z + rotated.z, 0.0);
        if dispatch(i, pos, v.w, type_b) {
            break;
        }
    }
}

/// 拡張メッシュ部分の頂点コピー：ストライド付き入力から xyz を密にコピーする。
pub fn copy_mesh_vertices(src: &[f32], vertex_striding_bytes: usize, num_vertices: usize) -> Vec<Vec4> {
    let stride = vertex_striding_bytes / 4;
    let mut out = Vec::with_capacity(num_vertices);
    for j in 0..num_vertices {
        let base = j * stride.max(3);
        out.push(Vec4::new(src[base], src[base + 1], src[base + 2], 0.0));
    }
    out
}

/// インデックスストライドの正規化：要素サイズ単位で 2 以下ならそのまま、超えれば 4。
pub fn normalize_index_striding(index_striding_bytes: usize, elem_bytes: usize, num_triangles: usize) -> (usize, usize) {
    let stride_in = index_striding_bytes / elem_bytes;
    let out_stride = (if stride_in <= 2 { stride_in } else { 4 }) * elem_bytes;
    (out_stride, stride_in * num_triangles * 3)
}

/// 3×3 行列の 0 行目を角度で回転させる計算（行列オブジェクトの回転シームの中核）。
/// `w_term` は sin に掛かる定数ワードのシーム。
pub fn rotate_matrix_row0(row0: Vec4, row1: Vec4, angle: f32, w_term: f32) -> (Vec4, Vec4) {
    let sn = angle.sin();
    let c = Vec4::new(
        row1.y * row0.z - row1.z * row0.y,
        row1.z * row0.x - row0.z * row1.x,
        row0.y * row1.x - row1.y * row0.x,
        0.0,
    );
    let cs = (1.0f32 - sn * sn).sqrt();
    let mut v = Vec4::new(row0.x * cs, row0.y * cs, row0.z * cs, row0.w * cs);
    v.x += c.x * sn;
    v.y += c.y * sn;
    v.z += c.z * sn;
    v.w += sn * w_term;
    let out2 = Vec4::new(
        v.y * row1.z - row1.y * v.z,
        row1.x * v.z - row1.z * v.x,
        row1.y * v.x - row1.x * v.y,
        0.0,
    );
    (v, out2)
}

/// ストリーム復号の 2 要素処理：インデックス表引き→変換→符号反転して入れ替え→再変換し、復号数を 2 増やす。
pub fn decode_two_elements(
    indices: &[usize],
    cursor: usize,
    table: &[usize],
    stream: &[Vec4],
    mut transform: impl FnMut([Vec4; 3]),
) -> (usize, usize) {
    let idx = table[indices[cursor]];
    let a = stream[idx + 5];
    let b = stream[table[indices[cursor] + 1] + 5];
    let c = stream[indices[cursor] + 8];
    transform([b, a, c]);
    let neg = b.neg4();
    transform([a, neg, c]);
    (cursor + 1, 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn box_radius() {
        assert_eq!(box_radius_vector(Vec4::new(1.0, 2.0, 3.0, 0.0), 0.5), Vec4::new(1.5, 2.5, 3.5, 0.5));
    }
    #[test]
    fn index_striding() {
        assert_eq!(normalize_index_striding(4, 2, 10), (4, 60));
        assert_eq!(normalize_index_striding(12, 2, 10), (8, 180));
    }
    #[test]
    fn multi_sphere_collector_early_out() {
        let spheres = vec![Vec4::new(1.0, 0.0, 0.0, 2.0), Vec4::new(0.0, 1.0, 0.0, 3.0)];
        let ident = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut seen = Vec::new();
        dispatch_multi_sphere_collector(&spheres, ident, Vec4::default(), 0, |i, _p, r, _t| {
            seen.push((i, r));
            true
        });
        assert_eq!(seen, vec![(0usize, 2.0f32)]);
    }
    #[test]
    fn capsule_contacts_closest() {
        let pts = [
            ContactPoint { position: Vec4::default(), separating_normal: Vec4::new(0.0, 0.0, 1.0, 0.5) },
            ContactPoint { position: Vec4::default(), separating_normal: Vec4::new(0.0, 1.0, 0.0, 0.9) },
            ContactPoint { position: Vec4::default(), separating_normal: Vec4::new(1.0, 0.0, 0.0, 5.0) },
        ];
        let mut ids = [0xffff; 3];
        let mut n = Vec4::default();
        let mut out = Vec::new();
        let mut rep = None;
        let num = capsule_vs_triangle_contacts(pts, 1.0, &mut ids, &mut n, || true, |_| 7, |_| {}, &mut out, &mut rep);
        assert_eq!(num, 2);
        assert_eq!(n.w, 0.5);
        assert_eq!(rep, Some(0));
    }
}
