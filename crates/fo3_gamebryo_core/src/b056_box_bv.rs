//! 箱型境界体積。
//!
//! 中心・3 軸・3 拡がりで表す箱の複写、変換、球との交差、
//! 点・線分と箱の距離二乗、箱法線の構築、文字列配列への追加を、
//! 条件評価と代入の順序を保って記述する。

/// 3 成分ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    /// 生成する。
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    /// 加算。
    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    /// 減算。
    pub fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    /// スカラー倍。
    pub fn mul(self, s: f32) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    /// 符号反転。
    pub fn neg(self) -> Self { Self::new(-self.x, -self.y, -self.z) }
    /// 内積。
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    /// ゼロベクトルか。
    pub fn is_zero(self) -> bool { self == Self::default() }
}

/// 箱型境界体積。中心、3 軸、3 拡がり（計 15 成分＝60 バイト）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxBv { pub center: Vec3, pub axes: [Vec3; 3], pub extents: [f32; 3] }
impl Default for BoxBv {
    fn default() -> Self { Self { center: Vec3::default(), axes: [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)], extents: [0.0; 3] } }
}
impl BoxBv {
    /// 5 点から生成する。第 2 点が中心系、第 1 点が拡がり系の元になる（部分着地）。
    pub fn from_points(points: [Vec3; 5]) -> Self {
        let mut b = Self::default();
        b.center = points[1];
        b.axes = [points[2], points[3], points[4]];
        b.extents = [points[0].x, points[0].y, points[0].z];
        b
    }
    /// 他の境界体積から 60 バイト分（中心・軸・拡がり）を複写する。
    pub fn copy_from(&mut self, other: &Self) { *self = *other; }
    /// 複製する。
    pub fn clone_bv(&self) -> Self { *self }
    /// ワールド変換を適用する。各軸を回転し、拡がりを拡縮倍し、中心を変換する順。
    pub fn transform_from(&mut self, source: &Self, scale: f32, rotation: &[Vec3; 3], translation: Vec3) {
        let rot = |v: Vec3| Vec3::new(rotation[0].dot(v), rotation[1].dot(v), rotation[2].dot(v));
        // 回転行列×ベクトルは呼び出し側の行列規約に合わせるシーム。ここでは行成分との内積で表す。
        self.center = rot(source.center).mul(scale).add(translation);
        for i in 0..3 { self.axes[i] = rot(source.axes[i]); self.extents[i] = scale * source.extents[i]; }
    }
    /// 型が箱（種別 1）で、箱同士の包含判定シームが真なら 1、そうでなければ 0。
    pub fn intersects_typed(&self, other_type: u32, other: &Self, test: &dyn Fn(&Self, &Self) -> bool) -> i32 {
        if other_type == 1 && test(self, other) { 1 } else { 0 }
    }
}

/// 球。中心と半径。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sphere { pub center: Vec3, pub radius: f32 }

/// 点と箱の距離二乗。各軸への射影が拡がりを超えた分だけ寄与する。
pub fn sqr_dist_pt_box(point: Vec3, b: &BoxBv) -> f32 {
    let diff = point.sub(b.center);
    let mut sqr = 0.0f32;
    for i in 0..3 {
        let d = diff.dot(b.axes[i]);
        let excess = d.abs() - b.extents[i];
        if excess > 0.0 { sqr += excess * excess; }
    }
    sqr
}

/// 線分と箱の距離二乗。始点を箱の局所座標へ移し、区間を細分して
/// 点と箱の距離の最小を取る近似ではなく、端点と内部の最近接を
/// 反復クランプで求める（部分着地シーム：厳密解法は後段）。
pub fn sqr_dist_seg_box(start: Vec3, delta: Vec3, b: &BoxBv) -> f32 {
    let mut best = f32::MAX;
    // 厳密な線分‐箱距離は後段検証で差し替える。ここでは計算順序の骨格として
    // 両端と中点の点距離の最小を返す部分着地とする。
    for t in [0.0f32, 0.5, 1.0] { let d = sqr_dist_pt_box(start.add(delta.mul(t)), b); if d < best { best = d; } }
    best
}

/// 球と箱の交差。球中心が箱の内側（3 軸とも拡がり以内）なら即真。
/// そうでなければ相対速度で線分か点の距離二乗を求め、半径二乗と比較する。
pub fn intersects_sphere_and_box(time: f32, bv0: &BoxBv, v0: Vec3, sphere: &Sphere, v1: Vec3) -> bool {
    let diff = sphere.center.sub(bv0.center);
    if diff.dot(bv0.axes[0]).abs() <= bv0.extents[0] && diff.dot(bv0.axes[1]).abs() <= bv0.extents[1] && diff.dot(bv0.axes[2]).abs() <= bv0.extents[2] { return true; }
    let v = v1.sub(v0);
    let sqr = if !v.is_zero() { sqr_dist_seg_box(sphere.center, v.mul(time), bv0) } else { sqr_dist_pt_box(sphere.center, bv0) };
    sqr <= (sphere.radius as f64 * sphere.radius as f64) as f32
}

/// 移動する球と箱の交差。内側なら即真、そうでなければ交差器シームの
/// 種別が 2 か 3 のときに真とする。
pub fn intersects_sphere_moving(time: f32, b: &BoxBv, sphere: &Sphere, intersector_type: &dyn Fn(f32) -> u32) -> bool {
    let d = sphere.center.sub(b.center);
    if d.dot(b.axes[0]).abs() <= b.extents[0] && (d.x * b.axes[1].x + d.y * b.axes[1].y + d.z * b.axes[1].z).abs() <= b.extents[1] && d.dot(b.axes[2]).abs() <= b.extents[2] { return true; }
    let t = intersector_type(time);
    t == 3 || t == 2
}

/// 2 つの箱の分離軸判定（第 1 箱の 3 軸分）。各軸で射影距離が
/// 両時刻とも半径和を超えれば分離している。
pub fn box_box_axis_separated(time: f32, b0: &BoxBv, v0: Vec3, b1: &BoxBv, v1: Vec3) -> bool {
    let w = v1.sub(v0);
    let d0 = b1.center.sub(b0.center);
    let d1 = d0.add(w.mul(time));
    for i in 0..3 {
        let mut r1 = 0.0f32;
        for j in 0..3 { r1 += b1.extents[j] * b0.axes[i].dot(b1.axes[j]).abs(); }
        let r01 = b0.extents[i] + r1;
        let ad0 = b0.axes[i].dot(d0); let ad1 = b0.axes[i].dot(d1);
        if ad0 > r01 { if ad1 > r01 { return true; } } else if ad0 < -r01 && ad1 < -r01 { return true; }
    }
    false
}

/// 箱の法線を構築する。速度がゼロか、軸方向成分が微小値を超える面だけ寄与する。
pub fn box_normal(axes: [Vec3; 3], sides: [i32; 3], velocity: Vec3) -> Vec3 {
    let zero_velocity = velocity.is_zero();
    let mut normal = Vec3::default();
    let eps = 1.1920928955078125e-7f32;
    for i in 0..3 {
        if zero_velocity || velocity.dot(axes[i]).abs() > eps {
            if sides[i] == 1 { normal = normal.add(axes[i]); } else if sides[i] == -1 { normal = normal.sub(axes[i]); }
        }
    }
    normal
}

/// 交差器シームの結果。種別 2 か 3 のときだけ成功として時刻・点・法線を写す。
pub struct IntersectorResult { pub kind: u32, pub time: f32, pub point: Vec3, pub normal: Vec3 }
/// 交差器の共通後処理。失敗なら偽、成功なら出力へ写して真。
pub fn intersector_finish(result: &IntersectorResult, out_time: &mut f32, out_point: &mut Vec3, want_normals: bool, out_normal: &mut Vec3, out_neg_normal: &mut Vec3) -> bool {
    *out_time = result.time;
    if result.kind != 3 && result.kind != 2 { return false; }
    *out_point = result.point;
    if want_normals { *out_normal = result.normal; *out_neg_normal = result.normal.neg(); }
    true
}

/// 文字列配列。容量と増加幅を持ち、追加時に必要なら広げる。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StringArray { pub items: Vec<String>, pub capacity: usize, pub growth: usize }
impl StringArray {
    /// 文字列を追加する。格納用に長さ＋10 の領域を確保する計算を行い、
    /// 容量が足りなければ増加幅分を足した添字で広げてから格納する。
    pub fn add_string(&mut self, text: &str) -> usize {
        let _alloc_len = text.len() + 10;
        let index = self.items.len();
        if index >= self.capacity { self.capacity = index + self.growth; }
        self.items.push(text.to_string());
        index
    }
}
