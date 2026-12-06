//! B026 ドラフト: 平面形状レイキャスト・AABB 拡張・外接球・OBB 構築・
//! 変換形状レイキャストの関数群。
//!
//! 純粋計算はトレースの式そのままに実装し、行列変換・ジオメトリ構築・
//! 固有値分解などの外部処理は名前つきシームとして明示する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn cross3(a: Vec4, b: Vec4) -> Vec4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length3(v: Vec4) -> f32 {
    dot3(v, v).sqrt()
}
fn length_squared3(v: Vec4) -> f32 {
    dot3(v, v)
}
fn add_mul4(acc: Vec4, s: f32, v: Vec4) -> Vec4 {
    [
        acc[0] + s * v[0],
        acc[1] + s * v[1],
        acc[2] + s * v[2],
        acc[3] + s * v[3],
    ]
}

/// 平面 (x,y,z,w) と点 (x,y,z,1) のドット積。
fn dot4_xyz1(plane: Vec4, point: Vec4) -> f32 {
    plane[0] * point[0] + plane[1] * point[1] + plane[2] * point[2] + plane[3]
}

/// 平面形状へのレイキャスト結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    /// ヒット位置のパラメータ (0..1 の補間係数)。
    pub hit_fraction: f32,
    /// ヒット面の法線 (= 平面そのもの)。
    pub normal: Vec4,
    /// キー値。常に -1。
    pub key: i32,
}

/// 平面形状へのレイキャスト: 始点が平面の正側 (f >= 0) で終点が負側
/// (t < 0) の場合のみ交差候補とし、補間点から中心を引いた絶対値が
/// 半径 (半extent) 以下かを成分マスク (0xe) で判定する。
pub fn raycast_plane_shape(
    plane: Vec4,
    center: Vec4,
    half_extents: Vec4,
    from: Vec4,
    to: Vec4,
) -> Option<RayHit> {
    let f = dot4_xyz1(plane, from);
    let t = dot4_xyz1(plane, to);
    if f >= 0.0 && t < 0.0 {
        let hit_fraction = f / (f - t);
        let mut hit_point = [
            from[0] + (to[0] - from[0]) * hit_fraction,
            from[1] + (to[1] - from[1]) * hit_fraction,
            from[2] + (to[2] - from[2]) * hit_fraction,
            from[3] + (to[3] - from[3]) * hit_fraction,
        ];
        hit_point = sub4(hit_point, center);
        let mut mask: u32 = 0;
        for i in 0..4 {
            if hit_point[i].abs() <= half_extents[i] {
                mask |= 1 << i;
            }
        }
        if mask & 0xe == 0xe {
            return Some(RayHit { hit_fraction, normal: plane, key: -1 });
        }
    }
    None
}

/// AABB (最小・最大の組)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    /// 最小点。
    pub minimum: Vec4,
    /// 最大点。
    pub maximum: Vec4,
}

/// スケール済み点を行列変換シームで変換し、AABB の最小/最大を更新する。
/// 点は a*b の成分積 (w は 0) を作ってから変換する。
pub fn expand_aabb_by_scaled_point(
    aabb: &mut Aabb,
    a: Vec4,
    b: Vec4,
    mut transform_point: impl FnMut(Vec4) -> Vec4,
) {
    let p = [a[0] * b[0], a[1] * b[1], a[2] * b[2], 0.0];
    let r = transform_point(p);
    for i in 0..4 {
        aabb.minimum[i] = if aabb.minimum[i] < r[i] { aabb.minimum[i] } else { r[i] };
        aabb.maximum[i] = if aabb.maximum[i] > r[i] { aabb.maximum[i] } else { r[i] };
    }
}

/// 三角形群の AABB を構築する: 最小を 3.40282e38 の全成分で、最大をその
/// 符号反転で初期化し、各三角形の 3 頂点を (16 ビット/32 ビットの
/// インデックス列から引き) スケール変換つきで取り込む。
pub fn build_aabb_from_triangles(
    short_indices: bool,
    indices_u16: &[u16],
    indices_u32: &[u32],
    triangle_count: usize,
    stride_elems: usize,
    vertices: &[Vec4],
    scale: Vec4,
    transform_point: impl FnMut(Vec4) -> Vec4,
) -> Aabb {
    let mut aabb = Aabb { minimum: [3.402_82e38; 4], maximum: [-3.402_82e38; 4] };
    let mut transform_point = transform_point;
    for tri in 0..triangle_count {
        let base = tri * stride_elems;
        let row: [u32; 3] = if short_indices {
            [
                indices_u16[base] as u32,
                indices_u16[base + 1] as u32,
                indices_u16[base + 2] as u32,
            ]
        } else {
            [indices_u32[base], indices_u32[base + 1], indices_u32[base + 2]]
        };
        for k in 0..3 {
            let v = vertices[row[k] as usize];
            expand_aabb_by_scaled_point(&mut aabb, v, scale, &mut transform_point);
        }
    }
    aabb
}

/// 球 (中心・半径)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    /// 中心。
    pub center: Vec4,
    /// 半径。
    pub radius: f32,
}

/// 三角形 (c, a, b) の外接円を球として求め、半径へ r を加える。
pub fn circumscribed_sphere_of_triangle(c: Vec4, a: Vec4, b: Vec4, r: f32) -> Sphere {
    let u = sub4(a, c);
    let v = sub4(b, c);
    let n = cross3(u, v);
    let mut t = [0.0; 4];
    let t1 = cross3(n, u);
    let v2 = dot3(v, v);
    t = add_mul4(t, v2, t1);
    let t2 = cross3(v, n);
    let u2 = dot3(u, u);
    t = add_mul4(t, u2, t2);
    let scale = 0.5 / length_squared3(n);
    let offset = [
        t[0] * scale,
        t[1] * scale,
        t[2] * scale,
        t[3] * scale,
    ];
    let center = [
        c[0] + offset[0],
        c[1] + offset[1],
        c[2] + offset[2],
        c[3] + offset[3],
    ];
    Sphere { center, radius: length3(offset) + r }
}

/// 四面体 (pA, pB, pC, pD) の外接球を求め、半径へ epsilon を加える。
pub fn circumscribed_sphere_of_tetrahedron(
    pa: Vec4,
    pb: Vec4,
    pc: Vec4,
    pd: Vec4,
    radius_epsilon: f32,
) -> Sphere {
    let b = sub4(pb, pa);
    let c = sub4(pc, pa);
    let d = sub4(pd, pa);
    let det = b[0] * (c[1] * d[2] - c[2] * d[1]) - b[1] * (c[0] * d[2] - c[2] * d[0])
        + b[2] * (c[0] * d[1] - c[1] * d[0]);
    let mut radius_v = [0.0; 4];
    let x1 = cross3(b, c);
    radius_v = add_mul4(radius_v, length_squared3(d), x1);
    let x2 = cross3(d, b);
    radius_v = add_mul4(radius_v, length_squared3(c), x2);
    let x3 = cross3(c, d);
    radius_v = add_mul4(radius_v, length_squared3(b), x3);
    let scale = 0.5 / det;
    let offset = [
        radius_v[0] * scale,
        radius_v[1] * scale,
        radius_v[2] * scale,
        radius_v[3] * scale,
    ];
    let center = [
        pa[0] + offset[0],
        pa[1] + offset[1],
        pa[2] + offset[2],
        pa[3] + offset[3],
    ];
    Sphere { center, radius: length3(offset) + radius_epsilon }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raycast_plane_hits_through_center() {
        // 平面 z=0 (法線 +z)、中心原点、半extent 1。
        let hit = raycast_plane_shape(
            [0.0, 0.0, 1.0, 0.0],
            [0.0; 4],
            [1.0, 1.0, 1.0, 0.0],
            [0.5, 0.5, 2.0, 0.0],
            [0.5, 0.5, -2.0, 0.0],
        );
        let hit = hit.expect("hit");
        assert_eq!(hit.hit_fraction, 0.5);
        assert_eq!(hit.key, -1);
    }

    #[test]
    fn raycast_plane_misses_outside_extents_and_same_side() {
        let plane = [0.0, 0.0, 1.0, 0.0];
        // 交差点が extent の外 (マスク 0xe は y/z/w 成分を見る)。
        assert!(raycast_plane_shape(plane, [0.0; 4], [1.0; 4], [0.0, 5.0, 1.0, 0.0], [0.0, 5.0, -1.0, 0.0]).is_none());
        // x 成分はマスク対象外なので、x が外でも他成分が内ならヒットする。
        assert!(raycast_plane_shape(plane, [0.0; 4], [1.0; 4], [5.0, 0.0, 1.0, 0.0], [5.0, 0.0, -1.0, 0.0]).is_some());
        // 両端とも正側。
        assert!(raycast_plane_shape(plane, [0.0; 4], [1.0; 4], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 2.0, 0.0]).is_none());
    }

    #[test]
    fn circumscribed_sphere_of_right_triangle() {
        // c=(0,0,0), a=(2,0,0), b=(0,2,0): 外接円中心 (1,1,0), 半径 sqrt(2)。
        let s = circumscribed_sphere_of_triangle([0.0; 4], [2.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0], 0.25);
        assert!((s.center[0] - 1.0).abs() < 1e-5);
        assert!((s.center[1] - 1.0).abs() < 1e-5);
        assert!((s.radius - (2.0f32.sqrt() + 0.25)).abs() < 1e-5);
    }

    #[test]
    fn circumscribed_sphere_of_tetrahedron_unit() {
        // 原点と各軸 2 の点: 外接球中心 (1,1,1), 半径 sqrt(3)。
        let s = circumscribed_sphere_of_tetrahedron(
            [0.0; 4],
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 2.0, 0.0],
            0.0,
        );
        assert!((s.center[0] - 1.0).abs() < 1e-5);
        assert!((s.center[1] - 1.0).abs() < 1e-5);
        assert!((s.center[2] - 1.0).abs() < 1e-5);
        assert!((s.radius - 3.0f32.sqrt()).abs() < 1e-5);
    }

    #[test]
    fn build_aabb_from_triangles_identity() {
        let verts = vec![
            [0.0, 0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 3.0, 0.0, 0.0],
        ];
        let aabb = build_aabb_from_triangles(true, &[0, 1, 2], &[], 1, 3, &verts, [1.0, 1.0, 1.0, 0.0], |p| p);
        assert_eq!(aabb.minimum, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(aabb.maximum, [2.0, 3.0, 0.0, 0.0]);
    }
}

