//! B061 staging系（G352）その2: インデックス源、三頂点平面、凸包面歩行。

use crate::b061_vec_inertia::{cross, dot3, normalize3, sub4, Vec4};

/// インデックス源からの3添字取得（G352:381）。
/// 種別1: 3つ組、種別2: 連続3つ。short列優先、無ければ int列。
/// 取れなければ (0xffffffff, 0xffffffff, 0xffffffff) と false。
pub fn index_source_fetch(
    short_indices: &[u16],
    int_indices: &[u32],
    source_type: i32,
    index: usize,
) -> (u32, u32, u32, bool) {
    let fail = (0xffff_ffff, 0xffff_ffff, 0xffff_ffff, false);
    if !short_indices.is_empty() {
        return match source_type {
            1 => (short_indices[index * 3] as u32, short_indices[index * 3 + 1] as u32, short_indices[index * 3 + 2] as u32, true),
            2 => (short_indices[index] as u32, short_indices[index + 1] as u32, short_indices[index + 2] as u32, true),
            _ => fail,
        };
    }
    if !int_indices.is_empty() {
        return match source_type {
            1 => (int_indices[index * 3], int_indices[index * 3 + 1], int_indices[index * 3 + 2], true),
            2 => (int_indices[index], int_indices[index + 1], int_indices[index + 2], true),
            _ => fail,
        };
    }
    fail
}

/// 三頂点から平面を作る（G352:384）:
/// a = p0 - p1, b = p1 - p2, normal = normalize(a x b),
/// offset = normal・p0。
pub fn triangle_plane_from_points(p0: Vec4, p1: Vec4, p2: Vec4) -> (Vec4, f32) {
    let a = sub4(p0, p1);
    let b = sub4(p1, p2);
    let n = normalize3(cross(a, b));
    (n, dot3(n, p0))
}

/// 凸包の面。
#[derive(Debug, Clone, PartialEq)]
pub struct HullFace {
    /// 内容数（歩行で3に設定される）。
    pub content_count: u32,
    /// ヒット法線。
    pub hit_normal: Vec4,
    /// 最接近距離の二乗。
    pub closest_distance_squared: f32,
    /// 3つの辺: (始点, 終点, 双対先の面添字, 双対辺の全域識別子)。
    /// 全域識別子は 面添字*3+辺番号 で、辺自身の識別子も同じ規則。
    pub edges: [(Vec4, Vec4, usize, usize); 3],
}

/// 凸包面の歩行（G352:386 の中核）。
/// 開始面から、辺の符号付き量 side*|side| が
/// 長さ二乗 * -9.99999949475751e-11 未満の辺を辿って隣面へ進む。
/// 移動は「開始面の最接近距離二乗が正でない、または隣面のそれが
/// 開始面の 0.8999999761581421 倍未満でない」ときだけ起きる。
/// 訪問した面の content_count は 3 に設定され、
/// 既に3の面へ到達したら終了する。戻り値: 最終面の添字。
pub fn hull_walk(faces: &mut [HullFace], start: usize) -> usize {
    let mut face = start;
    let mut from_edge: Option<usize> = None;
    loop {
        let done_check = faces[face].content_count == 3 && face != start;
        if done_check {
            break;
        }
        faces[face].content_count = 3;
        let mut moved = false;
        for i in 0..3 {
            let (ray_start, ray_end, twin_face, twin_id) = faces[face].edges[i];
            if Some(face * 3 + i) == from_edge {
                continue;
            }
            let d = sub4(ray_end, ray_start);
            let length_sq = dot3(d, d);
            let n = faces[face].hit_normal;
            let cr = cross(d, n);
            let side = dot3(cr, ray_start);
            if side * side.abs() < length_sq * -9.99999949475751e-11f32 {
                let next = twin_face;
                // 移動条件はトレースどおり:
                // !(開始面の最接近距離二乗 > 0) || !(隣面 < 開始面 * 0.8999999761581421)
                let can_move = !(faces[start].closest_distance_squared > 0.0)
                    || !(faces[next].closest_distance_squared
                        < faces[start].closest_distance_squared * 0.8999999761581421);
                if !can_move {
                    continue;
                }
                // 来た辺（相手面側の双対辺）へは戻らない。
                from_edge = Some(twin_id);
                let done = faces[next].content_count == 3;
                face = next;
                moved = true;
                if done {
                    return face;
                }
                break;
            }
        }
        if !moved {
            break;
        }
    }
    face
}
