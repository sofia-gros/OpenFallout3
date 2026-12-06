//! # 有向境界箱の葉と三角形接触判定
//!
//! 三角形から有向境界箱（中心・基底軸・広がり）を構築する処理と、
//! 平面との交差、重心座標、辺と三角形の接触時刻の計算を実装する。
//! 外部オブジェクトへの投影や交換テストは名前付きシームとして分離する。

/// 3 成分の点・ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    /// x 成分
    pub x: f32,
    /// y 成分
    pub y: f32,
    /// z 成分
    pub z: f32,
}

impl Point3 {
    /// 成分から作る。
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Point3 { x, y, z }
    }
    /// 加算。
    pub fn add(self, o: Point3) -> Point3 {
        Point3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    /// 減算。
    pub fn sub(self, o: Point3) -> Point3 {
        Point3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    /// スカラー倍。
    pub fn scale(self, s: f32) -> Point3 {
        Point3::new(self.x * s, self.y * s, self.z * s)
    }
    /// 内積。
    pub fn dot(self, o: Point3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// 外積。
    pub fn cross(self, o: Point3) -> Point3 {
        Point3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    /// 正規化する（長さで各成分を割る）。
    pub fn unitize(&mut self) {
        let len = self.dot(*self).sqrt();
        self.x /= len;
        self.y /= len;
        self.z /= len;
    }
}

/// 有向境界箱の葉。構築結果の中心・基底・広がりと頂点参照を保持する。
#[derive(Clone, Debug, Default)]
pub struct ObbLeaf {
    /// ワールド頂点への参照（頂点番号）
    pub world_vertex_indices: [u16; 3],
    /// 中心
    pub center: Point3,
    /// 基底軸 3 本
    pub basis: [Point3; 3],
    /// 各軸方向の広がり
    pub extents: [f32; 3],
    /// 木の根への参照番号（0 はなし）
    pub tree_root_id: u64,
    /// ワールド境界の更新に使った印
    pub world_stamp: u32,
}

impl ObbLeaf {
    /// 三角形番号が指す 3 頂点から葉を構築する。
    /// 頂点平均を中心とし、第 1 辺と直交化した第 2 辺から基底を作り、
    /// 各頂点の射影の最小・最大から広がりと中心の補正を求める。
    pub fn from_triangle(
        tree_root_id: u64,
        tri_list: &[u16],
        vertices: &[Point3],
        world_vertices: &[Point3],
        triangle_id: u16,
    ) -> Self {
        let mut leaf = ObbLeaf {
            tree_root_id,
            ..Default::default()
        };
        let mut tri_start = 3 * triangle_id as usize;
        let vi = tri_list[tri_start] as usize;
        leaf.world_vertex_indices[0] = vi as u16;
        let _ = world_vertices[vi];
        let p0 = vertices[vi];
        tri_start += 1;
        let vi = tri_list[tri_start] as usize;
        leaf.world_vertex_indices[1] = vi as u16;
        let p1 = vertices[vi];
        tri_start += 1;
        let vi = tri_list[tri_start] as usize;
        leaf.world_vertex_indices[2] = vi as u16;
        let mid = vertices[vi];
        let _ = world_vertices;
        let mut center = p0.add(p1).add(mid).scale(1.0 / 3.0);
        let mut axis = [Point3::default(); 3];
        axis[0] = p1.sub(p0);
        axis[0].unitize();
        axis[1] = mid.sub(p0);
        let projection = axis[0].dot(axis[1]);
        axis[1] = axis[1].sub(axis[0].scale(projection));
        axis[1].unitize();
        axis[2] = axis[0].cross(axis[1]);
        let mut min_coord = Point3::new(0.0, 0.0, 0.0);
        let mut max_coord = Point3::new(0.0, 0.0, 0.0);
        for point in [p0, p1, mid] {
            let diff = point.sub(center);
            let fx = axis[0].dot(diff);
            let fy = axis[1].dot(diff);
            let fz = axis[2].dot(diff);
            if fx < min_coord.x {
                min_coord.x = fx;
            } else if fx > max_coord.x {
                max_coord.x = fx;
            }
            if fy < min_coord.y {
                min_coord.y = fy;
            } else if fy > max_coord.y {
                max_coord.y = fy;
            }
            if fz < min_coord.z {
                min_coord.z = fz;
            } else if fz > max_coord.z {
                max_coord.z = fz;
            }
        }
        let extent = max_coord.sub(min_coord).scale(0.5);
        leaf.extents = [extent.x, extent.y, extent.z];
        let p2 = max_coord.add(min_coord).scale(0.5);
        center = center
            .add(axis[0].scale(p2.x))
            .add(axis[1].scale(p2.y))
            .add(axis[2].scale(p2.z));
        leaf.center = center;
        leaf.basis = axis;
        leaf.world_stamp = 0;
        leaf
    }
}

/// 三角形に対する点の重心座標を求める。
pub fn compute_barycentric(v0: Point3, v1: Point3, v2: Point3, point: Point3, out: &mut Point3) {
    let p = v0.sub(v2);
    let v = v1.sub(v2);
    let r = point.sub(v2);
    let d11 = p.dot(p);
    let dot01 = p.dot(v);
    let dot11 = v.dot(v);
    let dot02 = p.dot(r);
    let dot12 = v.dot(r);
    let inv_denom = 1.0 / (d11 * dot11 - dot01 * dot01);
    let s = (dot11 * dot02 - dot01 * dot12) * inv_denom;
    out.x = s;
    let t = (d11 * dot12 - dot01 * dot02) * inv_denom;
    out.y = t;
    out.z = 1.0 - s - t;
}

/// 移動する区間と平面の交差区間を求める。交差すれば 1、しなければ 0。
#[allow(clippy::too_many_arguments)]
pub fn intersect_plane(
    duration: f32,
    normal: Point3,
    plane: f32,
    velocity: Point3,
    start: Point3,
    end: Point3,
    time0: &mut f32,
    point0: &mut Point3,
    time1: &mut f32,
    point1: &mut Point3,
) -> i32 {
    let delta = duration - 0.0;
    let d00 = start.add(velocity.scale(0.0)).dot(normal) - plane;
    let d01 = end.add(velocity.scale(0.0)).dot(normal) - plane;
    let d10 = start.add(velocity.scale(duration)).dot(normal) - plane;
    let d11 = end.add(velocity.scale(duration)).dot(normal) - plane;
    let mut found = 0;
    if d00 * d01 <= 0.0 {
        if d00 == 0.0 && d01 == 0.0 {
            *time0 = 0.0;
            *time1 = 0.0;
            *point0 = start.add(velocity.scale(*time0));
            *point1 = end.add(velocity.scale(*time1));
            return 1;
        }
        *time0 = 0.0;
        let fraction = d00 / (d00 - d01);
        *point0 = start
            .scale(1.0 - fraction)
            .add(end.scale(fraction))
            .add(velocity.scale(0.0));
        found = 1;
    }
    if d00 * d10 <= 0.0 {
        if d00 == 0.0 && d10 == 0.0 {
            *time0 = 0.0;
            *time1 = duration;
            *point0 = start.add(velocity.scale(*time0));
            *point1 = start.add(velocity.scale(*time1));
            return 1;
        }
        let time = 0.0 + delta * d00 / (d00 - d10);
        let point = start.add(velocity.scale(time));
        if found != 0 {
            *time1 = time;
            *point1 = point;
            if *time0 > *time1 {
                std::mem::swap(time0, time1);
                std::mem::swap(point0, point1);
            }
            return 1;
        }
        *time0 = time;
        *point0 = point;
        found = 1;
    }
    if d01 * d11 <= 0.0 {
        if d01 == 0.0 && d11 == 0.0 {
            *time0 = 0.0;
            *time1 = duration;
            *point0 = end.add(velocity.scale(*time0));
            *point1 = end.add(velocity.scale(*time1));
            return 1;
        }
        let time = 0.0 + delta * d01 / (d01 - d11);
        let point = end.add(velocity.scale(time));
        if found != 0 {
            *time1 = time;
            *point1 = point;
            if *time0 > *time1 {
                std::mem::swap(time0, time1);
                std::mem::swap(point0, point1);
            }
            return 1;
        }
        *time0 = time;
        *point0 = point;
        found = 1;
    }
    if d10 * d11 <= 0.0 {
        if d10 == 0.0 && d11 == 0.0 {
            *time0 = duration;
            *time1 = duration;
            *point0 = start.add(velocity.scale(*time0));
            *point1 = end.add(velocity.scale(*time1));
            return 1;
        }
        let fraction = d10 / (d10 - d11);
        let point = start
            .scale(1.0 - fraction)
            .add(end.scale(fraction))
            .add(velocity.scale(duration));
        if found != 0 {
            *time1 = duration;
            *point1 = point;
            if *time0 > *time1 {
                std::mem::swap(time0, time1);
                std::mem::swap(point0, point1);
            }
            return 1;
        }
        *time0 = duration;
        *point0 = point;
        found = 1;
    }
    if found != 0 {
        *time1 = *time0;
        *point1 = *point0;
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barycentric_center() {
        let mut out = Point3::default();
        compute_barycentric(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(3.0, 0.0, 0.0),
            Point3::new(0.0, 3.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            &mut out,
        );
        assert!((out.x - 1.0 / 3.0).abs() < 1e-6);
        assert!((out.y - 1.0 / 3.0).abs() < 1e-6);
        assert!((out.z - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn plane_crossing() {
        let (mut t0, mut t1) = (0.0, 0.0);
        let (mut p0, mut p1) = (Point3::default(), Point3::default());
        let hit = intersect_plane(
            1.0,
            Point3::new(1.0, 0.0, 0.0),
            0.0,
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(-1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            &mut t0,
            &mut p0,
            &mut t1,
            &mut p1,
        );
        assert_eq!(hit, 1);
        assert_eq!(p0, Point3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn leaf_extents_flat_triangle() {
        let verts = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(0.0, 2.0, 0.0),
        ];
        let leaf = ObbLeaf::from_triangle(7, &[0, 1, 2], &verts, &verts, 0);
        assert_eq!(leaf.tree_root_id, 7);
        assert!((leaf.extents[2]).abs() < 1e-6);
        assert!(leaf.extents[0] > 0.9 && leaf.extents[0] < 1.5);
    }
}
