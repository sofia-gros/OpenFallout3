//! 矩形・箱クリップとフラスタム構築、OBB 頂点生成と内包判定の下書き。

/// 3 次元点。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Point3 {
    /// x。
    pub x: f32, /// y。
    pub y: f32, /// z。
    pub z: f32,
}
impl Point3 {
    /// 成分から作る。
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    /// 和。
    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    /// 差。
    pub fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    /// スカラー倍。
    pub fn scale(self, s: f32) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    /// 内積。
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
}

/// 平面。分類は符号付き距離の符号で行う: 2 は外側を表す约定として
/// classify が距離 > 0 のとき 2 を返す形に統一する。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Plane {
    /// 法線。
    pub normal: Point3,
    /// 定数項。
    pub constant: f32,
}
impl Plane {
    /// 3 点から平面を作る（法線は (b-a)×(c-a)）。
    pub fn from_points(a: Point3, b: Point3, c: Point3) -> Self {
        let u = b.sub(a);
        let v = c.sub(a);
        let normal = Point3::new(
            u.y * v.z - u.z * v.y,
            u.z * v.x - u.x * v.z,
            u.x * v.y - u.y * v.x,
        );
        Self { normal, constant: -normal.dot(a) }
    }
    /// 点までの符号付き距離。
    pub fn distance(&self, p: Point3) -> f32 { self.normal.dot(p) + self.constant }
    /// 点の分類: 距離が正なら 2、それ以外は 1 を返す。
    pub fn classify(&self, p: Point3) -> i32 { if self.distance(p) > 0.0 { 2 } else { 1 } }
    /// 点がどちら側か: 分類 2 の反対を 1 側として扱うための補助。
    pub fn which_side(&self, p: Point3) -> i32 { self.classify(p) }
}

/// クリップ体積: 6 平面と有効マスク。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ClipVolume {
    /// 平面列。
    pub planes: [Plane; 6],
    /// 有効平面マスク。
    pub mask: u32,
}

/// 四隅を持つ矩形クリップ対象。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RectShape {
    /// 四隅。
    pub corners: [Point3; 4],
    /// 辺フラグ 0。
    pub edge0: bool, /// 辺フラグ 1。
    pub edge1: bool, /// 辺フラグ 2。
    pub edge2: bool, /// 辺フラグ 3。
    pub edge3: bool,
    /// 中心。
    pub center: Point3,
    /// 回転行列の行列（行 0/1 を使う）。
    pub rotation_rows: [Point3; 3],
    /// 半幅。
    pub half_width: f32,
    /// 半高。
    pub half_height: f32,
}

fn corner_masks(shape: &RectShape, volume: &ClipVolume) -> ([u32; 4], bool) {
    let mut masks = [0u32; 4];
    let mut any_outside_plane = false;
    for plane_index in 0..6 {
        if volume.mask & (1 << plane_index) != 0 {
            let mut outside = true;
            for vertex in 0..4 {
                if volume.planes[plane_index].classify(shape.corners[vertex]) != 2 {
                    outside = false;
                } else {
                    masks[vertex] |= 1 << plane_index;
                }
            }
            if outside { any_outside_plane = true; }
        }
    }
    (masks, any_outside_plane)
}

/// 矩形の詳細テストが必要か（G032:385）。全面が一平面の外側なら不要 (0)。
pub fn rect_clip_needs_test(shape: &RectShape, volume: &ClipVolume) -> u8 {
    let (_masks, any_outside) = corner_masks(shape, volume);
    if any_outside { 0 } else { 1 }
}

/// 矩形の四隅全てが体積内か（G032:386）。一つでも外側 (分類 2) があれば false。
pub fn rect_clip_all_inside(shape: &RectShape, volume: &ClipVolume) -> bool {
    for i in 0..6 {
        if volume.mask & (1 << i) != 0 {
            for corner in &shape.corners {
                if volume.planes[i].classify(*corner) == 2 { return false; }
            }
        }
    }
    true
}

/// 線分と平面・体積の交差シーム（G032:389 の呼び出し単位）。
pub trait SegmentHit {
    /// 線分 a-b が平面と交差し体積内に入るか。
    fn segment_hits(&mut self, a: Point3, b: Point3, plane: &Plane, volume: &ClipVolume) -> bool;
}

/// 矩形クリップの詳細判定（G032:391）。
/// 全面外側なら false。辺共有の組み合わせごとに不足する辺の交差を探し、
/// 必要なら対角線と中心テストを行う。
pub fn rect_clip_test<S: SegmentHit>(
    shape: &RectShape,
    volume: &ClipVolume,
    test_center: bool,
    point: Point3,
    seam: &mut S,
) -> bool {
    let (masks, any_outside) = corner_masks(shape, volume);
    if any_outside { return false; }
    let edge0 = masks[0] & masks[1] != 0;
    let edge1 = masks[3] & masks[2] != 0;
    let edge2 = masks[0] & masks[3] != 0;
    let edge3 = masks[2] & masks[1] != 0;
    let mut needs_test = false;
    if edge0 && edge1 && edge2 && edge3 {
        needs_test = true;
    } else if !edge0 && edge1 && edge2 && edge3 {
        let mut hit = false;
        for p in 2..6 { if seam.segment_hits(shape.corners[0], shape.corners[1], &volume.planes[p], volume) { hit = true; break; } }
        if !hit { needs_test = true; }
    } else if edge0 && !edge1 && edge2 && edge3 {
        let mut hit = false;
        for p in 2..6 { if seam.segment_hits(shape.corners[3], shape.corners[2], &volume.planes[p], volume) { hit = true; break; } }
        if !hit { needs_test = true; }
    } else if edge0 && edge1 && !edge2 && edge3 {
        let mut hit = false;
        for p in 2..6 { if seam.segment_hits(shape.corners[0], shape.corners[3], &volume.planes[p], volume) { hit = true; break; } }
        if !hit { needs_test = true; }
    } else if edge0 && edge1 && edge2 && !edge3 {
        let mut hit = false;
        for p in 2..6 { if seam.segment_hits(shape.corners[2], shape.corners[1], &volume.planes[p], volume) { hit = true; break; } }
        if !hit { needs_test = true; }
    }
    if needs_test {
        for p in 2..6 {
            if seam.segment_hits(shape.corners[0], shape.corners[2], &volume.planes[p], volume)
                || seam.segment_hits(shape.corners[1], shape.corners[3], &volume.planes[p], volume) {
                return true;
            }
        }
        if test_center {
            let delta = point.sub(shape.center);
            let width = delta.dot(shape.rotation_rows[0]).abs();
            let height = delta.dot(shape.rotation_rows[1]).abs();
            if width <= shape.half_width && height <= shape.half_height { return true; }
        }
        return false;
    }
    true
}

/// フラスタム: 6 平面と有効マスク。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Frustum {
    /// 平面列。
    pub planes: [Plane; 6],
    /// 有効平面マスク。
    pub active_planes: u32,
}

/// 点を頂点とするフラスタムを構築する（G032:384 の中核）。
/// キャッシュが有効で点が同じなら保存済みを返す。
pub fn build_point_frustum(
    shape: &RectShape,
    point: Point3,
    cached: Option<(Point3, Frustum)>,
    dirty: bool,
) -> Frustum {
    if !dirty {
        if let Some((cached_pos, cached_frustum)) = cached {
            if cached_pos.x == point.x && cached_pos.y == point.y && cached_pos.z == point.z {
                return cached_frustum;
            }
        }
    }
    let c = &shape.corners;
    let mut frustum = Frustum { planes: [Plane::default(); 6], active_planes: 0x3f };
    let plane = Plane::from_points(c[0], c[1], c[2]);
    if plane.which_side(point) != 1 {
        frustum.planes[0] = Plane::from_points(c[0], c[1], c[2]);
        frustum.active_planes &= !2;
        frustum.planes[2] = Plane::from_points(c[0], c[1], point);
        frustum.planes[3] = Plane::from_points(c[2], c[3], point);
        frustum.planes[4] = Plane::from_points(c[3], c[0], point);
        frustum.planes[5] = Plane::from_points(c[1], c[2], point);
    } else {
        frustum.planes[0] = Plane::from_points(c[1], c[0], c[2]);
        frustum.active_planes &= !2;
        frustum.planes[2] = Plane::from_points(c[1], c[0], point);
        frustum.planes[3] = Plane::from_points(c[3], c[2], point);
        frustum.planes[4] = Plane::from_points(c[0], c[3], point);
        frustum.planes[5] = Plane::from_points(c[2], c[1], point);
    }
    if shape.edge0 { frustum.active_planes &= !4; }
    if shape.edge1 { frustum.active_planes &= !8; }
    if shape.edge2 { frustum.active_planes &= !0x10; }
    if shape.edge3 { frustum.active_planes &= !0x20; }
    frustum
}

/// 点が矩形の正面側にあるか（G032:388）。無効フラグが立っていれば常に true。
pub fn rect_point_front(shape: &RectShape, point: Point3, disabled: bool) -> bool {
    if disabled { return true; }
    let plane = Plane::from_points(shape.corners[0], shape.corners[1], shape.corners[2]);
    plane.classify(point) != 2
}

/// 球入力。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SphereInput {
    /// 中心。
    pub center: Point3,
    /// 半径。
    pub radius: f32,
}

/// 箱入力。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BoxInput {
    /// 中心。
    pub center: Point3,
    /// 回転の逆行列を表す行列（行優先 9 成分）。
    pub inverse_rotation: [f32; 9],
    /// 半幅。
    pub half_width: f32,
    /// 半奥行。
    pub half_depth: f32,
}

fn apply_matrix(m: &[f32; 9], p: Point3) -> Point3 {
    Point3::new(
        m[0] * p.x + m[1] * p.y + m[2] * p.z,
        m[3] * p.x + m[4] * p.y + m[5] * p.z,
        m[6] * p.x + m[7] * p.y + m[8] * p.z,
    )
}

/// 箱と球の重なり（G032:387）。
/// 球中心を箱の局所座標へ移し絶対値を取り、半径を差し引いた下限で早期判定し、
/// 最後に丸み補正した半幅・半奥行と比較する。補正関数は abs(y)/radius への
/// 関数適用シームとして受ける。
pub fn box_overlaps_sphere(box_input: &BoxInput, sphere: &SphereInput, correction: &dyn Fn(f32) -> f32) -> bool {
    let mut local = apply_matrix(&box_input.inverse_rotation, sphere.center.sub(box_input.center));
    local = Point3::new(local.x.abs(), local.y.abs(), local.z.abs());
    let radius = sphere.radius;
    let bound = Point3::new(local.x - radius, local.y - radius, local.z - radius);
    if !(bound.x <= box_input.half_width) || !(bound.z <= box_input.half_depth) || !(bound.y <= 0.0) {
        return false;
    }
    let half_a = radius * correction(bound.y.abs() / radius);
    local.x - half_a <= box_input.half_width && local.y - half_a <= box_input.half_depth
}

/// 有向箱: 中心、基底 3 本、半辺長。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Obb {
    /// 中心。
    pub center: Point3,
    /// 基底列（列 0/1/2）。
    pub basis: [Point3; 3],
    /// 半辺長。
    pub extents: [f32; 3],
}

/// 有向箱の 8 頂点を出す（G032:407）。符号の順序は原典の列挙どおり。
pub fn obb_corners(obb: &Obb) -> [Point3; 8] {
    let kx = obb.basis[0].scale(obb.extents[0]);
    let ky = obb.basis[1].scale(obb.extents[1]);
    let kz = obb.basis[2].scale(obb.extents[2]);
    let c = obb.center;
    [
        c.add(kx).add(ky).add(kz),
        c.add(kx).add(ky).sub(kz),
        c.add(kx).sub(ky).add(kz),
        c.add(kx).sub(ky).sub(kz),
        c.sub(kx).add(ky).add(kz),
        c.sub(kx).add(ky).sub(kz),
        c.sub(kx).sub(ky).add(kz),
        c.sub(kx).sub(ky).sub(kz),
    ]
}

/// 球状境界。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SphereBound {
    /// 中心。
    pub center: Point3,
    /// 半径。
    pub radius: f32,
}

/// 有向箱と球状境界の関係を分類する（G032:409）。戻り値 2=内包、1=接触、0=分離。
pub fn obb_classify_sphere(obb: &Obb, bound: &SphereBound) -> i32 {
    let mut inside = true;
    let mut touch = true;
    for axis in 0..3 {
        let dist = (bound.center.dot(obb.basis[axis]) - obb.center.dot(obb.basis[axis])).abs();
        if inside { inside &= dist - (obb.extents[axis] - bound.radius) <= 0.0; }
        touch &= dist - (obb.extents[axis] + bound.radius) <= 0.0;
        if !(inside || touch) { break; }
    }
    if inside { 2 } else if touch { 1 } else { 0 }
}

/// 遮蔽形状とフラスタムの重なり（G032:410）。
/// 平らな形状では奇数添字の頂点だけを見る。
pub fn occ_shape_overlaps_frustum(obb: &Obb, frustum: &Frustum, glyph_width: f32) -> bool {
    let flat = glyph_width == 0.0;
    let verts = obb_corners(obb);
    for i in 0..6 {
        if frustum.active_planes & (1 << i) != 0 {
            let plane = Plane { normal: frustum.planes[i].normal, constant: frustum.planes[i].constant };
            let mut all_out = true;
            for (j, vert) in verts.iter().enumerate() {
                if !flat || j % 2 != 0 {
                    if plane.classify(*vert) != 2 { all_out = false; }
                }
            }
            if all_out { return false; }
        }
    }
    true
}

/// 箱の 8 頂点全てが体積内か（G032:411）。
pub fn box_clip_all_inside(obb: &Obb, volume: &ClipVolume) -> bool {
    let corners = obb_corners(obb);
    for i in 0..6 {
        if volume.mask & (1 << i) != 0 {
            for corner in &corners {
                if volume.planes[i].classify(*corner) == 2 { return false; }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn unit_plane() -> Plane { Plane { normal: Point3::new(0.0, 0.0, 1.0), constant: 0.0 } }
    #[test]
    fn rect_all_inside_detects_outside() {
        let shape = RectShape { corners: [Point3::new(0.0, 0.0, -1.0); 4], ..Default::default() };
        let volume = ClipVolume { planes: [unit_plane(); 6], mask: 1 };
        assert!(rect_clip_all_inside(&shape, &volume));
        let shape2 = RectShape { corners: [Point3::new(0.0, 0.0, 1.0); 4], ..Default::default() };
        assert!(!rect_clip_all_inside(&shape2, &volume));
        assert_eq!(rect_clip_needs_test(&shape2, &volume), 0);
    }
    #[test]
    fn obb_corners_sign_order() {
        let obb = Obb {
            center: Point3::default(),
            basis: [Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0), Point3::new(0.0, 0.0, 1.0)],
            extents: [1.0, 2.0, 3.0],
        };
        let corners = obb_corners(&obb);
        assert_eq!(corners[0], Point3::new(1.0, 2.0, 3.0));
        assert_eq!(corners[7], Point3::new(-1.0, -2.0, -3.0));
        assert_eq!(obb_classify_sphere(&obb, &SphereBound { center: Point3::default(), radius: 0.5 }), 2);
        assert_eq!(obb_classify_sphere(&obb, &SphereBound { center: Point3::new(10.0, 0.0, 0.0), radius: 0.5 }), 0);
    }
    #[test]
    fn box_sphere_early_out() {
        let b = BoxInput { half_width: 1.0, half_depth: 1.0, inverse_rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], ..Default::default() };
        let s = SphereInput { center: Point3::new(0.0, 5.0, 0.0), radius: 1.0 };
        assert!(!box_overlaps_sphere(&b, &s, &|v| v));
    }
}
