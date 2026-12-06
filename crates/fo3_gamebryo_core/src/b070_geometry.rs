//! B070 下書き: 解析幾何 (光線と境界球、点と線分/三角形の距離、変換の等値)。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。領域分類木のように
//! トレースが要約されている部分は中核計算を着地し、残部を名前つき
//! シームとして明示する。検証は後段フェーズ。

/// 3成分ベクトル。
pub type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len_sq(a: V3) -> f32 {
    dot(a, a)
}

// ---------------------------------------------------------------------------
// G352:237 / 238 スカラー削除デストラクタ (2形式)
// ---------------------------------------------------------------------------

/// 破棄処理を行い、フラグの最下位ビットが立っていれば解放も行う。
///
/// 破棄・解放はシームとして受け取る。戻り値は解放したかどうか。
pub fn scalar_deleting_destructor(
    flag: u8,
    destroy: &dyn Fn(),
    deallocate: &dyn Fn(),
) -> bool {
    destroy();
    if flag & 1 != 0 {
        deallocate();
        return true;
    }
    false
}

// ---------------------------------------------------------------------------
// G352:241 / 462 光線と境界球の交差判定
// ---------------------------------------------------------------------------

/// 境界球 (中心と半径)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SphereBound {
    /// 中心。
    pub center: V3,
    /// 半径。
    pub radius: f32,
}

/// 光線 (始点・方向) が境界球と交わるか。
///
/// 境界が無い場合は既定境界 (引数で受ける) を使う。始点が球内なら真、
/// 方向への射影が正なら偽、最後に射影の二乗と距離の比較で決める。
pub fn ray_intersects_bound(
    bound: Option<SphereBound>,
    default_bound: SphereBound,
    origin: V3,
    direction: V3,
) -> bool {
    let bound = bound.unwrap_or(default_bound);
    let delta = sub(origin, bound.center);
    let delta_squared = len_sq(delta);
    let distance = delta_squared - bound.radius * bound.radius;
    if distance <= 0.0 {
        return true;
    }
    let projection = dot(direction, delta);
    if projection >= 0.0 {
        return false;
    }
    let direction_squared =
        direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2];
    projection * projection >= distance * direction_squared
}

// ---------------------------------------------------------------------------
// G352:242 変換の等値比較
// ---------------------------------------------------------------------------

/// 平行移動・回転 (3x3)・スケールを持つ変換。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformParts {
    /// 平行移動。
    pub translate: V3,
    /// 回転の行列成分 [行][列]。
    pub rotate: [[f32; 3]; 3],
    /// スケール。
    pub scale: V3,
}

/// 変換同士が完全に等しいか。平行移動→各行 (回転3成分とスケール) の順に比べる。
pub fn transform_equals(a: &TransformParts, b: &TransformParts) -> bool {
    if a.translate != b.translate {
        return false;
    }
    for i in 0..3 {
        let row_a = a.rotate[i];
        let row_b = b.rotate[i];
        if row_a[0] != row_b[0] || row_a[1] != row_b[1] || row_a[2] != row_b[2] || a.scale[i] != b.scale[i] {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// G352:257 / 243 6値の等値比較と、それを使うオブジェクト等値
// ---------------------------------------------------------------------------

/// 6つの浮動小数が全て等しいか (1件でも違えば偽)。
pub fn six_floats_equal(a: &[f32; 6], b: &[f32; 6]) -> bool {
    for i in 0..6 {
        if a[i] != b[i] {
            return false;
        }
    }
    true
}

/// 6値と追加の1値を持つオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SixFloatObject {
    /// 6値。
    pub values: [f32; 6],
    /// 追加の値。
    pub f: f32,
}

/// 6値が等しく、かつ追加値も等しければ 1、そうでなければ 0 を返す。
pub fn six_float_object_equals(a: &SixFloatObject, b: &SixFloatObject) -> i32 {
    if six_floats_equal(&a.values, &b.values) && a.f == b.f {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// G352:246 / 463 点と線分の二乗距離
// ---------------------------------------------------------------------------

/// 線分 (始点と方向ベクトル。パラメータは 0..1)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Segment3 {
    /// 始点。
    pub origin: V3,
    /// 方向 (終点までの差分)。
    pub direction: V3,
}

/// 点と線分の二乗距離を返し、最近点パラメータを t_out へ書く。
pub fn distance_squared_point_segment(point: V3, segment: &Segment3, t_out: &mut f32) -> f32 {
    let mut diff = sub(point, segment.origin);
    *t_out = dot(segment.direction, diff);
    if *t_out <= 0.0 {
        *t_out = 0.0;
    } else {
        let a00 = len_sq(segment.direction);
        if *t_out >= a00 {
            *t_out = 1.0;
            diff = sub(diff, segment.direction);
        } else {
            *t_out /= a00;
            diff = sub(diff, scale(segment.direction, *t_out));
        }
    }
    len_sq(diff)
}

// ---------------------------------------------------------------------------
// G352:258 点と三角形の二乗距離 (中核計算)
// ---------------------------------------------------------------------------

/// 三角形の点集合 (始点と2つの辺ベクトル)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrianglePointSet {
    /// 始点。
    pub start: V3,
    /// 辺1。
    pub edge1: V3,
    /// 辺2。
    pub edge2: V3,
}

/// 点と三角形の二乗距離。重心座標パラメータを s_out / t_out へ書く。
///
/// 係数行列と内積、行列式までは着地する。行列式が小さい場合は退化として
/// シームへ委ねる。内部領域 (s,t が範囲内) の解は閉形式で返す。
/// 境界領域の分類木はシームとして受け取る (部分着地)。
pub fn distance_squared_point_triangle(
    point: V3,
    tri: &TrianglePointSet,
    s_out: &mut f32,
    t_out: &mut f32,
    region_seam: &dyn Fn(V3, &TrianglePointSet, &mut f32, &mut f32) -> f32,
) -> f32 {
    let diff = sub(tri.start, point);
    let a00 = dot(tri.edge1, tri.edge1);
    let a01 = dot(tri.edge1, tri.edge2);
    let a11 = dot(tri.edge2, tri.edge2);
    let b0 = dot(tri.edge1, diff);
    let b1 = dot(tri.edge2, diff);
    let c = dot(diff, diff);
    let mut det = (a00 * a11 - a01 * a01).abs();
    det = det.abs();
    if det >= 1e-5 {
        let s = a01 * b1 - a11 * b0;
        let t = a01 * b0 - a00 * b1;
        if s >= 0.0 && t >= 0.0 && s + t <= det {
            // 内部領域: 正規化して二次形式で評価する。
            let inv = 1.0 / det;
            let sn = s * inv;
            let tn = t * inv;
            *s_out = sn;
            *t_out = tn;
            let d = sn * (a00 * sn + a01 * tn + 2.0 * b0)
                + tn * (a01 * sn + a11 * tn + 2.0 * b1)
                + c;
            return d.abs();
        }
        *s_out = s;
        *t_out = t;
    }
    region_seam(point, tri, s_out, t_out)
}

// ---------------------------------------------------------------------------
// G352:247 / 248 線分と三角形の二乗距離 (中核計算)
// ---------------------------------------------------------------------------

/// 線分と三角形の二乗距離。パラメータ r (線分), s, t (三角形) を書く。
///
/// 法線としきい値による平行判定、余因子による連立解までは着地する。
/// 領域分類木と退化時はシームへ委ねる (部分着地)。
#[allow(clippy::too_many_arguments)]
pub fn distance_squared_segment_triangle(
    seg: &Segment3,
    tri: &TrianglePointSet,
    r_out: &mut f32,
    s_out: &mut f32,
    t_out: &mut f32,
    region_seam: &dyn Fn(&Segment3, &TrianglePointSet, &mut f32, &mut f32, &mut f32) -> f32,
) -> f32 {
    let normal = cross(tri.edge1, tri.edge2);
    let normal_len = len_sq(normal).sqrt();
    let dir_len = len_sq(seg.direction).sqrt();
    let threshold = dir_len * normal_len * 1e-5;
    if dot(normal, seg.direction).abs() > threshold {
        let diff = sub(tri.start, seg.origin);
        let a00 = dot(seg.direction, seg.direction);
        let a01 = -dot(seg.direction, tri.edge1);
        let a02 = -dot(seg.direction, tri.edge2);
        let a11 = dot(tri.edge1, tri.edge1);
        let a12 = dot(tri.edge1, tri.edge2);
        let a22 = dot(tri.edge2, tri.edge2);
        let b0 = -dot(diff, seg.direction);
        let b1 = dot(diff, tri.edge1);
        let b2 = dot(diff, tri.edge2);
        let cof00 = a11 * a22 - a12 * a12;
        let cof01 = a02 * a12 - a01 * a22;
        let cof02 = a01 * a12 - a02 * a11;
        let det = a00 * cof00 + a01 * cof01 + a02 * cof02;
        if det.abs() >= 1e-5 {
            let inv = 1.0 / det;
            // 余因子による解 (符号は -B 側に掛かる)。
            let cof11 = a00 * a22 - a02 * a02;
            let cof12 = a02 * a01 - a00 * a12;
            let cof22 = a00 * a11 - a01 * a01;
            *r_out = -(cof00 * b0 + cof01 * b1 + cof02 * b2) * inv;
            *s_out = -(cof01 * b0 + cof11 * b1 + cof12 * b2) * inv;
            *t_out = -(cof02 * b0 + cof12 * b1 + cof22 * b2) * inv;
            if *r_out >= 0.0 && *r_out <= 1.0 && *s_out >= 0.0 && *t_out >= 0.0 && *s_out + *t_out <= 1.0 {
                let p_seg = add(seg.origin, scale(seg.direction, *r_out));
                let p_tri = add(
                    tri.start,
                    add(scale(tri.edge1, *s_out), scale(tri.edge2, *t_out)),
                );
                return len_sq(sub(p_seg, p_tri));
            }
        }
    }
    region_seam(seg, tri, r_out, s_out, t_out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_bound_inside_is_true() {
        let b = SphereBound {
            center: [0.0; 3],
            radius: 2.0,
        };
        assert!(ray_intersects_bound(Some(b), b, [0.5, 0.0, 0.0], [1.0, 0.0, 0.0]));
    }

    #[test]
    fn ray_bound_pointing_away_is_false() {
        let b = SphereBound {
            center: [0.0; 3],
            radius: 1.0,
        };
        // 始点 (5,0,0) から +x 方向は球へ向かわない。
        assert!(!ray_intersects_bound(Some(b), b, [5.0, 0.0, 0.0], [1.0, 0.0, 0.0]));
        // -x 方向は正面衝突する。
        assert!(ray_intersects_bound(Some(b), b, [5.0, 0.0, 0.0], [-1.0, 0.0, 0.0]));
    }

    #[test]
    fn segment_distance_clamps() {
        let seg = Segment3 {
            origin: [0.0; 3],
            direction: [2.0, 0.0, 0.0],
        };
        let mut t = 0.0;
        // 線分中点の真上: t=0.5, 距離二乗=9。
        assert_eq!(distance_squared_point_segment([1.0, 3.0, 0.0], &seg, &mut t), 9.0);
        assert_eq!(t, 0.5);
        // 始点より手前: t=0。
        assert_eq!(distance_squared_point_segment([-1.0, 0.0, 0.0], &seg, &mut t), 1.0);
        assert_eq!(t, 0.0);
    }

    #[test]
    fn transform_equals_detects_scale_diff() {
        let a = TransformParts {
            translate: [1.0; 3],
            rotate: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale: [1.0; 3],
        };
        let mut b = a;
        assert!(transform_equals(&a, &b));
        b.scale[2] = 2.0;
        assert!(!transform_equals(&a, &b));
    }

    #[test]
    fn point_triangle_interior() {
        // 三角形の重心の真上 (高さ2) → 二乗距離 4、s=t=1/3。
        let tri = TrianglePointSet {
            start: [0.0; 3],
            edge1: [3.0, 0.0, 0.0],
            edge2: [0.0, 3.0, 0.0],
        };
        let seam = |_p: V3, _t: &TrianglePointSet, _s: &mut f32, _u: &mut f32| -1.0f32;
        let (mut s, mut t) = (0.0, 0.0);
        let d = distance_squared_point_triangle([1.0, 1.0, 2.0], &tri, &mut s, &mut t, &seam);
        assert!((d - 4.0).abs() < 1e-5);
        assert!((s - 1.0 / 3.0).abs() < 1e-6);
        assert!((t - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn segment_triangle_perpendicular_hit() {
        // 線分が三角形の重心を貫く: 距離 0。
        let tri = TrianglePointSet {
            start: [0.0; 3],
            edge1: [3.0, 0.0, 0.0],
            edge2: [0.0, 3.0, 0.0],
        };
        let seg = Segment3 {
            origin: [1.0, 1.0, -1.0],
            direction: [0.0, 0.0, 2.0],
        };
        let seam = |_a: &Segment3, _b: &TrianglePointSet, _r: &mut f32, _s: &mut f32, _t: &mut f32| -1.0f32;
        let (mut r, mut s, mut t) = (0.0, 0.0, 0.0);
        let d = distance_squared_segment_triangle(&seg, &tri, &mut r, &mut s, &mut t, &seam);
        assert!(d.abs() < 1e-5, "d={d}");
        assert!((r - 0.5).abs() < 1e-5);
    }
}
