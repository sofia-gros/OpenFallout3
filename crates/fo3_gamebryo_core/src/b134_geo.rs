//! B134 バンドル（原典ブロック 00aa0000 台）の境界判定まわりの下書き。
//! 計算トレース（条件評価順序・反復順序・代入順序・定数）を原典に一致させる。
//! 同定できない全域定数・呼び先は名前付きシーム（引数）として分離してある。

/// 3 成分の点・ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3 {
    pub fn sub(self, o: Point3) -> Point3 {
        Point3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
}

/// 平面（法線成分＋符号付き距離の定数項）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Plane {
    pub nx: f32,
    pub ny: f32,
    pub nz: f32,
    pub d: f32,
}

impl Plane {
    /// 点までの符号付き距離。
    pub fn distance(&self, p: Point3) -> f32 {
        self.nx * p.x + self.ny * p.y + self.nz * p.z - self.d
    }
}

/// 球バウンド（中心＋半径）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Bound {
    pub center: Point3,
    pub radius: f32,
}

/// 00aa0010: 3 平面で作る箱への点包含。平面取得はシーム。
pub fn point_in_plane_box(
    planes: &[Plane; 3],
    extent: Point3,
    p: Point3,
) -> bool {
    if planes[0].distance(p).abs() - extent.x > 0.01 {
        return false;
    }
    if planes[1].distance(p).abs() - extent.y > 0.01 {
        return false;
    }
    if planes[2].distance(p).abs() - extent.z > 0.01 {
        return false;
    }
    true
}

/// 中心と 3 軸ベクトルで表す角箱。
#[derive(Clone, Copy, Debug, Default)]
pub struct CornerBox {
    pub center: Point3,
    pub ex: Point3,
    pub ey: Point3,
    pub ez: Point3,
}

impl CornerBox {
    /// 00aa0c60: 8 角を原典の符号順序で生成する。軸スケール 3 個は全域定数シーム。
    pub fn corners(&self, sx: f32, sy: f32, sz: f32) -> [Point3; 8] {
        let a = Point3 { x: sx * self.ex.x, y: sx * self.ex.y, z: sx * self.ex.z };
        let b = Point3 { x: sy * self.ey.x, y: sy * self.ey.y, z: sy * self.ey.z };
        let c = Point3 { x: sz * self.ez.x, y: sz * self.ez.y, z: sz * self.ez.z };
        let ctr = self.center;
        let mk = |sa: f32, sb: f32, sc: f32| Point3 {
            x: ctr.x + sa * a.x + sb * b.x + sc * c.x,
            y: ctr.y + sa * a.y + sb * b.y + sc * c.y,
            z: ctr.z + sa * a.z + sb * b.z + sc * c.z,
        };
        [
            mk(1.0, 1.0, 1.0),
            mk(1.0, 1.0, -1.0),
            mk(1.0, -1.0, 1.0),
            mk(1.0, -1.0, -1.0),
            mk(-1.0, 1.0, 1.0),
            mk(-1.0, 1.0, -1.0),
            mk(-1.0, -1.0, 1.0),
            mk(-1.0, -1.0, -1.0),
        ]
    }
}

/// 中心＋半 extent の箱に対する球テスト。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereBox {
    pub center: Point3,
    pub extents: Point3,
}

impl SphereBox {
    /// 00aa10c0: 2=内包, 1=境界接触, 0=分離。軸ごとの短絡評価順序を保持する。
    pub fn test(&self, bound: &Bound) -> i32 {
        let p = bound.center;
        let cf = bound.radius;
        let mut s = true;
        let mut eb = true;
        let c = p.x - self.center.x;
        let f = c.abs();
        s &= f - (self.extents.x - cf) <= 0.0;
        eb &= f - (self.extents.x + cf) <= 0.0;
        if s || eb {
            let e = p.y - self.center.y;
            let q = e.abs();
            if s {
                s &= q - (self.extents.y - cf) <= 0.0;
            }
            eb &= q - (self.extents.y + cf) <= 0.0;
            if s || eb {
                let j = p.z - self.center.z;
                let b = j.abs();
                if s {
                    s &= b - (self.extents.z - cf) <= 0.0;
                }
                eb &= b - (self.extents.z + cf) <= 0.0;
            }
        }
        if s {
            2
        } else if eb {
            1
        } else {
            0
        }
    }
}

/// 中心＋extent の点包含。
#[derive(Clone, Copy, Debug, Default)]
pub struct CenteredBounds {
    pub center: Point3,
    pub extent: Point3,
}

impl CenteredBounds {
    /// 00aa14b0: x/y は `!(|d| - e > 0.01)`、z は `|d| - e <= 0.01` の原典形を保持。
    pub fn contains(&self, pt: Point3) -> bool {
        let d = pt.sub(self.center);
        !(d.x.abs() - self.extent.x > 0.01)
            && !(d.y.abs() - self.extent.y > 0.01)
            && (d.z.abs() - self.extent.z <= 0.01)
    }
}

/// 00aa1450: 原点 3 成分と x/y/z から求めた半径を 4 成分へ詰める。
pub fn pack_origin_radius(origin: Point3, v: Point3, out: &mut [f32; 4]) {
    let squared = v.x * v.x + v.y * v.y + v.z * v.z;
    let length = (squared as f64).sqrt() as f32;
    // 原典は volatile 経由で length を読み直す。値そのものは length と同一。
    let radius = length;
    out[0] = origin.x;
    out[1] = origin.y;
    out[2] = origin.z;
    out[3] = radius;
}

/// 6 平面までの平面集合と有効マスク。
#[derive(Clone, Copy, Debug)]
pub struct PlaneSet {
    pub planes: [Plane; 6],
    pub mask: u32,
}

impl Default for PlaneSet {
    fn default() -> Self {
        PlaneSet { planes: [Plane::default(); 6], mask: 0 }
    }
}

/// 00aa13c0: 角箱の全角が有効平面の内側（距離 >= 0）にあるか。
pub fn box_inside_frustum(corners: &[Point3; 8], planes: &PlaneSet) -> bool {
    let flags = planes.mask;
    for i in 0..6 {
        if flags & (1 << i) != 0 {
            let plane = planes.planes[i];
            for corner in corners.iter() {
                let store = corner.x * plane.nx + corner.y * plane.ny + corner.z * plane.nz - plane.d;
                let dv = store;
                if dv < 0.0 {
                    return false;
                }
            }
        }
    }
    true
}

/// 00aa1250 の WhichSide 戻り値（2 = 負側＝外）。
pub fn occ_shape_inside_frustum(
    corners: &[Point3; 8],
    planes: &PlaneSet,
    flat: bool,
    which_side: &dyn Fn(&Plane, Point3) -> i32,
) -> bool {
    for i in 0..6 {
        if planes.mask & (1 << i) != 0 {
            let mut all_out = true;
            for j in 0..8 {
                if !flat || (j % 2) != 0 {
                    if which_side(&planes.planes[i], corners[j]) != 2 {
                        all_out = false;
                    }
                }
            }
            if all_out {
                return false;
            }
        }
    }
    true
}

/// 球形状。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereShape {
    pub center: Point3,
    pub radius: f32,
}

impl SphereShape {
    /// 00aad780: 2=内包, 1=重なり, 0=分離。
    pub fn classify(&self, other: &SphereShape) -> i32 {
        let delta = self.center.sub(other.center);
        let sum = delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
        let d = sum.sqrt();
        if d - (self.radius - other.radius) <= 0.0 {
            return 2;
        }
        if d - (other.radius + self.radius) <= 0.0 {
            return 1;
        }
        0
    }

    /// 00aad840: 有効平面すべてについて中心距離が -半径より大きいこと。
    pub fn inside_frustum(&self, planes: &PlaneSet) -> bool {
        for i in 0..6 {
            if planes.mask & (1 << i) != 0 {
                let dist = planes.planes[i].distance(self.center);
                if dist <= -self.radius {
                    return false;
                }
            }
        }
        true
    }

    /// 00aad8f0: 原典の条件は `t <= -r || !(t >= r)` で false（t >= r のときだけ通過）。
    pub fn test_plane_set(&self, ps: &PlaneSet) -> bool {
        let mut i = 0;
        loop {
            if ps.mask & (1 << i) != 0 {
                let p = ps.planes[i as usize];
                let mut t = (p.ny * self.center.y + p.nx * self.center.x) + p.nz * self.center.z;
                t -= p.d;
                if t <= -self.radius || !(t >= self.radius) {
                    return false;
                }
            }
            i += 1;
            if i >= 6 {
                break;
            }
        }
        true
    }

    /// 00aad9a0: 中心と半径（取得子経由）を出力球へ写す。
    pub fn copy_out(&self, out: &mut SphereShape) {
        let r = self.radius;
        out.center = self.center;
        out.radius = r;
    }

    /// 00aad9d0: 中心間距離が半径未満なら true。距離計算はシーム側の Point3 演算で一致。
    pub fn contains_point(&self, pt: Point3) -> bool {
        pt.sub(self.center).length() < self.radius
    }
}

/// 00ab1020: 最も小さい絶対値成分の軸に対応する基底ベクトル（全域基底 3 本はシーム）
/// を受け取り、直交ベクトル生成シームへ渡す。
pub fn perp_basis_pick(v: Point3, basis_x: Point3, basis_y: Point3, basis_z: Point3) -> Point3 {
    if v.x.abs() < v.y.abs() {
        if v.z.abs() < v.x.abs() {
            basis_z
        } else {
            basis_x
        }
    } else if v.z.abs() < v.y.abs() {
        basis_z
    } else {
        basis_y
    }
}

/// 00aa1680 のモード 1 判定に使うプリミティブ情報。
#[derive(Clone, Copy, Debug, Default)]
pub struct PrimInfo {
    pub center: Point3,
    pub radii: Point3,
}

/// 00aa1680 モード 1: 相手中心との成分差＋相手半径－自半径が全成分 <= 0 なら 2、どれか > 0 なら 0。
pub fn prim_mode1_test(me: &PrimInfo, other: &PrimInfo) -> i32 {
    let diff = me.center.sub(other.center);
    let res_x = diff.x.abs() + other.radii.x - me.radii.x;
    let res_y = diff.y.abs() + other.radii.y - me.radii.y;
    let res_z = diff.z.abs() + other.radii.z - me.radii.z;
    if res_x > 0.0 || res_y > 0.0 || res_z > 0.0 {
        return 0;
    }
    2
}

/// 00aadb90 / 00aa01c0 共通部: 8 角すべてが球内（距離二乗 <= 半径二乗）なら 2、途中で外れたら 0。
pub fn corners_within_sphere(center: Point3, radius: f32, corners: &[Point3; 8]) -> i32 {
    let radius_squared = radius * radius;
    for corner in corners.iter() {
        let diff = center.sub(*corner);
        let distance_squared = diff.length_squared();
        if distance_squared > radius_squared {
            return 0;
        }
    }
    2
}

/// 00aa01c0 の OBB 側: 平面 3 本と半 extent で 8 角を検査し、外れたら 0、全て内側なら 2。
pub fn obb_corners_vs_planes(corners: &[Point3; 8], planes: &[Plane; 3], half_extents: Point3) -> i32 {
    let q0 = planes[0];
    for corner in corners.iter() {
        if (q0.distance(*corner)).abs() - half_extents.x > 0.0 {
            return 0;
        }
        if (planes[1].distance(*corner)).abs() - half_extents.y > 0.0 {
            return 0;
        }
        if (planes[2].distance(*corner)).abs() - half_extents.z > 0.0 {
            return 0;
        }
    }
    2
}
