//! # 有向境界箱の辺・三角形接触と木照合
//!
//! 辺と三角形の交差、接触時刻、軸投影シーム、境界木の照合、光線照合を実装する。

use crate::b042_obb_leaf::{compute_barycentric, intersect_plane, Point3};

/// 三角形（3 頂点）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Triangle3 {
    /// 第 1 頂点
    pub a: Point3,
    /// 第 2 頂点
    pub b: Point3,
    /// 第 3 頂点
    pub c: Point3,
}

/// 辺の組（3 辺の端点対）。
#[derive(Clone, Copy, Debug, Default)]
pub struct EdgeSet {
    /// 辺 0 の端点対
    pub e0: (Point3, Point3),
    /// 辺 1 の端点対
    pub e1: (Point3, Point3),
    /// 辺 2 の端点対
    pub e2: (Point3, Point3),
}

/// 1 本の移動辺と三角形平面の交差を調べ、重心座標の符号で切り取る。
/// 最近接距離が更新された場合だけ当たり点を書き込む。当たれば 1。
#[allow(clippy::too_many_arguments)]
pub fn intersect_edge_triangle(
    a: Point3,
    b: Point3,
    tri: &Triangle3,
    normal: Point3,
    d: f32,
    velocity: Point3,
    duration: f32,
    nearest_distance: &mut f32,
    hit_point: &mut Point3,
) -> i32 {
    let mut time_a = 0.0f32;
    let mut coord_a = Point3::default();
    let mut time_b = 0.0f32;
    let mut coord_b = Point3::default();
    if intersect_plane(
        duration,
        normal,
        d,
        velocity,
        a,
        b,
        &mut time_a,
        &mut coord_a,
        &mut time_b,
        &mut coord_b,
    ) == 0
    {
        return 0;
    }
    let mut bary_a = Point3::default();
    let mut bary_b = Point3::default();
    compute_barycentric(tri.a, tri.b, tri.c, coord_a, &mut bary_a);
    compute_barycentric(tri.a, tri.b, tri.c, coord_b, &mut bary_b);
    // 各重心成分について、始点側が負なら終点側との交点で切り取る。
    let components = [
        (bary_a.x, bary_b.x, bary_a.y, bary_b.y, bary_a.z, bary_b.z),
        (bary_a.y, bary_b.y, bary_a.x, bary_b.x, bary_a.z, bary_b.z),
        (bary_a.z, bary_b.z, bary_a.x, bary_b.x, bary_a.y, bary_b.y),
    ];
    for (idx, &(ca, cb, o1a, o1b, o2a, o2b)) in components.iter().enumerate() {
        if ca < 0.0 {
            if cb < 0.0 {
                return 0;
            }
            let t = ca / (ca - cb);
            let clipped1 = t * o1b + (1.0 - t) * o1a;
            if !(clipped1 >= 0.0) {
                return 0;
            }
            let clipped2 = t * o2b + (1.0 - t) * o2a;
            if !(clipped2 >= 0.0) {
                return 0;
            }
            let interp = if idx == 2 {
                t * time_b + time_a * (1.0 - t)
            } else {
                t * time_b + (1.0 - t) * time_a
            };
            if interp < *nearest_distance {
                *nearest_distance = interp;
                let scaled_b = coord_b.scale(t);
                let rest = 1.0 - t;
                let scaled_a = coord_a.scale(rest);
                *hit_point = scaled_a.add(scaled_b);
            }
            return 1;
        }
    }
    if *nearest_distance > time_a {
        *nearest_distance = time_a;
        *hit_point = coord_a;
    }
    1
}

/// 辺の組全体と三角形の交差（3 辺の結果の OR）。
pub fn intersect_edges_triangle(
    edges: &EdgeSet,
    tri: &Triangle3,
    velocity: Point3,
    duration: f32,
    nearest_distance: &mut f32,
    hit_point: &mut Point3,
) -> i32 {
    let u = tri.b.sub(tri.a);
    let v = tri.c.sub(tri.a);
    let n = u.cross(v);
    let d = tri.a.dot(n);
    let mut r = intersect_edge_triangle(
        edges.e0.0, edges.e0.1, tri, n, d, velocity, duration, nearest_distance, hit_point,
    );
    r |= intersect_edge_triangle(
        edges.e0.0, edges.e2.1, tri, n, d, velocity, duration, nearest_distance, hit_point,
    );
    r |= intersect_edge_triangle(
        edges.e1.0, edges.e2.1, tri, n, d, velocity, duration, nearest_distance, hit_point,
    );
    r
}

/// 接触判定に参加する物理オブジェクトの要約。
#[derive(Clone, Copy, Debug, Default)]
pub struct ContactObject {
    /// 辺の組
    pub edges: EdgeSet,
    /// 三角形
    pub triangle: Triangle3,
    /// 速度
    pub velocity: Point3,
    /// 区間の長さ
    pub duration: f32,
}

/// 2 物体の接触時刻と接触点を求める。接触すれば真。
pub fn compute_contact_time(
    obj_a: &ContactObject,
    obj_b: &ContactObject,
    time_out: &mut f32,
    contact_out: &mut Point3,
) -> bool {
    let mut time_a = f32::MAX;
    let mut contact_a = Point3::default();
    let relative = obj_a.velocity.sub(obj_b.velocity);
    let hit_a = intersect_edges_triangle(
        &obj_a.edges,
        &obj_b.triangle,
        relative,
        obj_a.duration,
        &mut time_a,
        &mut contact_a,
    ) != 0;
    let mut time_b = f32::MAX;
    let mut contact_b = Point3::default();
    let relative = obj_b.velocity.sub(obj_a.velocity);
    let hit_b = intersect_edges_triangle(
        &obj_b.edges,
        &obj_a.triangle,
        relative,
        obj_a.duration,
        &mut time_b,
        &mut contact_b,
    ) != 0;
    if hit_a {
        if hit_b {
            if time_a <= time_b {
                *time_out = time_a;
                *contact_out = contact_a.add(obj_b.velocity.scale(time_a));
            } else {
                *time_out = time_b;
                *contact_out = contact_b.add(obj_a.velocity.scale(time_b));
            }
        } else {
            *time_out = time_a;
            *contact_out = contact_a.add(obj_b.velocity.scale(time_a));
        }
    } else if hit_b {
        *time_out = time_b;
        *contact_out = contact_b.add(obj_a.velocity.scale(time_b));
    }
    hit_a || hit_b
}

/// 軸投影と交換テストのシーム。
pub trait SwapTestSeam {
    /// 接触点を各形状の軸へ投影する。
    fn project_onto_axes(&self, contact: Point3, out: &mut [Point3; 3]);
    /// 交換テストを実行する。
    fn run_swap_tests(&self, node: &ContactNode) -> i32;
}

/// 接触ノード（形状参照と接触情報）。
#[derive(Clone, Debug, Default)]
pub struct ContactNode {
    /// 形状参照 4 件
    pub shapes: [u64; 4],
    /// 接触時刻
    pub time: f32,
    /// 接触点
    pub contact: Point3,
    /// 自形状の投影
    pub projection_self: [Point3; 3],
    /// 相手形状の投影
    pub projection_other: [Point3; 3],
    /// 自形状への参照
    pub self_shape_ref: u64,
    /// 相手形状への参照
    pub other_shape_ref: u64,
}

/// 接触時刻が求まれば投影と交換テストへ進む一連の判定。
pub fn phys_object_contact<S: SwapTestSeam>(
    seam: &S,
    this_obj: &ContactObject,
    other_obj: &ContactObject,
    other_shape_ref: u64,
    shapes: [u64; 4],
    result_flag: &mut u8,
) -> i32 {
    let mut node = ContactNode {
        shapes,
        ..Default::default()
    };
    if compute_contact_time(this_obj, other_obj, &mut node.time, &mut node.contact) {
        *result_flag = 1;
        node.self_shape_ref = this_obj.triangle.a.x.to_bits() as u64;
        node.other_shape_ref = other_shape_ref;
        seam.project_onto_axes(node.contact, &mut node.projection_self);
        seam.project_onto_axes(node.contact, &mut node.projection_other);
        return seam.run_swap_tests(&node);
    }
    0
}

/// 境界木ノードのシーム（ワールド境界更新・重なり判定・子走査）。
pub trait ObbTreeSeam {
    /// 印が変わった場合にワールド境界を更新する。
    fn update_world_bounds(&mut self, transform_id: u64);
    /// 境界同士が重なるか。
    fn overlaps(&self, other: &ObbTreeNode) -> bool;
    /// 葉同士の詳細判定。
    fn leaf_test(&mut self, node: &mut ObbTreeNode, other: &mut ObbTreeNode) -> i32;
    /// 移動を伴う詳細判定。
    fn moving_test(&mut self, node: &mut ObbTreeNode, other: &mut ObbTreeNode) -> i32;
}

/// 境界木のノード。
#[derive(Clone, Debug, Default)]
pub struct ObbTreeNode {
    /// 更新印
    pub stamp: i32,
    /// 葉かどうか
    pub is_leaf: bool,
    /// 子 A
    pub child_a: Option<Box<ObbTreeNode>>,
    /// 子 B
    pub child_b: Option<Box<ObbTreeNode>>,
    /// 参照数式の対象データへの参照
    pub data_ref: u64,
    /// 子の有無フラグ（参照先オブジェクト用）
    pub has_child_refs: bool,
    /// 葉判定フラグ（参照先オブジェクト用）
    pub is_virtual_leaf: bool,
}

/// 参照先オブジェクト同士の木照合。再帰の深さと参照で打ち切る。
pub fn obb_object_try<S: ObbTreeSeam>(
    seam_self: &mut S,
    seam_other: &mut S,
    self_node: &mut ObbTreeNode,
    other: &mut ObbTreeNode,
    stamp_self: i32,
    stamp_other: i32,
    count: u32,
    try_child: &dyn Fn(&mut ObbTreeNode, u32) -> bool,
) -> bool {
    if stamp_self != self_node.stamp {
        seam_self.update_world_bounds(self_node.data_ref);
        self_node.stamp = stamp_self;
    }
    if stamp_other != other.stamp {
        seam_other.update_world_bounds(other.data_ref);
        other.stamp = stamp_other;
    }
    if !seam_self.overlaps(other) {
        return false;
    }
    if other.is_virtual_leaf || count == 0 || !other.has_child_refs {
        return true;
    }
    try_child(other, count - 1) || try_child(other, count - 1)
}

/// ノード同士の照合。子を深さ分だけ辿り、末端では詳細判定へ分岐する。
#[allow(clippy::too_many_arguments)]
pub fn obb_node_test<S: ObbTreeSeam>(
    seam: &mut S,
    node: &mut ObbTreeNode,
    other: &mut ObbTreeNode,
    stamp_self: i32,
    stamp_other: i32,
    mode: i32,
    depth: i32,
) -> i32 {
    if stamp_self != node.stamp {
        seam.update_world_bounds(node.data_ref);
        node.stamp = stamp_self;
    }
    if stamp_other != other.stamp {
        seam.update_world_bounds(other.data_ref);
        other.stamp = stamp_other;
    }
    if !seam.overlaps(other) {
        return 0;
    }
    if !other.is_leaf {
        if depth != 0 && (other.child_a.is_some() || other.child_b.is_some()) {
            if let Some(mut child) = other.child_a.take() {
                let result = obb_node_test(seam, node, &mut child, stamp_self, stamp_other, mode, depth - 1);
                other.child_a = Some(child);
                if result >= 1 {
                    return result;
                }
            }
            if let Some(mut child) = other.child_b.take() {
                let result = obb_node_test(seam, node, &mut child, stamp_self, stamp_other, mode, depth - 1);
                other.child_b = Some(child);
                if result >= 1 {
                    return result;
                }
            }
            return 0;
        }
        return seam.leaf_test(node, other);
    }
    if mode < 0 && depth < 0 {
        return seam.moving_test(node, other);
    }
    seam.leaf_test(node, other)
}

/// 光線と葉三角形の照合結果を記録する先。
#[derive(Clone, Debug, Default)]
pub struct RayHitRecord {
    /// 当たり点
    pub point: Point3,
    /// 距離パラメータ
    pub t: f32,
    /// 法線
    pub normal: Point3,
}

/// 葉への光線照合。印が変われば境界を更新し、三角形判定シームの結果を記録へ写す。
#[allow(clippy::too_many_arguments)]
pub fn obb_leaf_ray(
    node: &mut ObbTreeNode,
    seam_update: &mut dyn FnMut(u64),
    ray_start: Point3,
    ray_end: Point3,
    tri: &Triangle3,
    need_normal: bool,
    stamp: i32,
    ray_triangle: &dyn Fn(Point3, Point3, &Triangle3) -> Option<(Point3, f32, u32, u32)>,
    hit_flag: &mut u8,
    record: &mut RayHitRecord,
) -> i32 {
    if stamp != node.stamp {
        seam_update(node.data_ref);
        node.stamp = stamp;
    }
    let result = ray_triangle(ray_start, ray_end, tri);
    *hit_flag = if result.is_some() { 1 } else { 0 };
    if result.is_none() {
        return 0;
    }
    let (point, t, _u, _index) = result.unwrap();
    record.point = point;
    record.t = t;
    if need_normal {
        let ub = tri.b.sub(tri.a);
        let wa = tri.c.sub(tri.a);
        let mut cross = ub.cross(wa);
        cross.unitize();
        record.normal = cross;
    }
    0
}

