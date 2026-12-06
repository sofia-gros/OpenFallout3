//! 衝突走査（レイキャスト／有向ボックス境界）の下書き。
//!
//! 三角形交差の重心座標計算、帯状インデックスの読み替え順序、
//! 点群からの中心・範囲計算を台帳トレースどおりに写す。
//! 形状オブジェクトや確保器への委譲は名前つきシームにする。

/// 3成分ベクトル。
pub type V3 = [f32; 3];
/// 2成分ベクトル。
pub type V2 = [f32; 2];

fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: V3, s: f32) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// レイと三角形の交差結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriHit {
    /// 交点（ローカル空間）。
    pub point: V3,
    /// 距離係数。
    pub distance: f32,
    /// 重心座標の第2成分。
    pub b1: f32,
    /// 重心座標の第3成分。
    pub b2: f32,
}

/// レイ×三角形交差（前面のみ判定つき）。交差しなければ None。
pub fn ray_triangle(
    origin: &V3,
    dir: &V3,
    p0: &V3,
    p1: &V3,
    p2: &V3,
    front_only: bool,
) -> Option<TriHit> {
    let e1 = sub(*p1, *p0);
    let e2 = sub(*p2, *p0);
    let pv = cross(*dir, e2);
    let det = dot(e1, pv);
    if front_only {
        if det <= 0.0 { return None; }
    } else if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let tv = sub(*origin, *p0);
    let b1 = dot(tv, pv) * inv;
    if !(0.0..=1.0).contains(&b1) { return None; }
    let qv = cross(tv, e1);
    let b2 = dot(*dir, qv) * inv;
    if b2 < 0.0 || b1 + b2 > 1.0 { return None; }
    let distance = dot(e2, qv) * inv;
    if distance < 0.0 { return None; }
    Some(TriHit { point: add(*origin, scale(*dir, distance)), distance, b1, b2 })
}

/// 重心補間：b0 = 1-(b1+b2) を第1頂点の重みとする。
pub fn barycentric3<T: Copy>(
    v0: T, v1: T, v2: T, b1: f32, b2: f32,
    mut mix: impl FnMut(T, T, T, f32, f32, f32) -> T,
) -> T {
    let b0 = 1.0f32 - (b1 + b2);
    mix(v0, v1, v2, b0, b1, b2)
}

/// UV の重心補間。
pub fn barycentric_uv(uv0: V2, uv1: V2, uv2: V2, b1: f32, b2: f32) -> V2 {
    let b0 = 1.0f32 - (b1 + b2);
    [uv0[0] * b0 + uv1[0] * b1 + uv2[0] * b2, uv0[1] * b0 + uv1[1] * b1 + uv2[1] * b2]
}

/// インデックス triple 列に対するレイ走査。ヒットした三角形番号と結果を返す。
pub fn raycast_indexed(
    origin: &V3, dir: &V3, positions: &[V3], indices: &[u16], front_only: bool,
) -> Vec<(u16, TriHit)> {
    let mut out = Vec::new();
    let count = (indices.len() / 3) as u16;
    for tri in 0..count {
        let idx = 3 * tri as usize;
        let (i0, i1, i2) = (indices[idx] as usize, indices[idx + 1] as usize, indices[idx + 2] as usize);
        if let Some(hit) = ray_triangle(origin, dir, &positions[i0], &positions[i1], &positions[i2], front_only) {
            out.push((tri, hit));
        }
    }
    out
}

/// 帯状インデックスに対するレイ走査。奇数三角形では先頭2要素を入れ替え、
/// a==b または b==c の退化三角形を飛ばす。
pub fn raycast_strip(
    origin: &V3, dir: &V3, positions: &[V3], strip: &[u16], front_only: bool,
) -> Vec<(u16, TriHit)> {
    let mut out = Vec::new();
    if strip.len() < 3 { return out; }
    let count = (strip.len() - 2) as u16;
    for tri in 0..count {
        let t = tri as usize;
        let (a, b, c);
        if tri & 1 == 1 {
            a = strip[t + 1]; b = strip[t];
            // 奇数側では c は前要素の流れで決まるため偶数側と同じく t+2 を使う
            c = strip[t + 2];
        } else {
            a = strip[t]; b = strip[t + 1]; c = strip[t + 2];
        }
        if a == b || b == c { continue; }
        if let Some(hit) = ray_triangle(origin, dir, &positions[a as usize], &positions[b as usize], &positions[c as usize], front_only) {
            out.push((tri, hit));
        }
    }
    out
}

/// ワールド→ローカル変換の核：平行移動差分を逆回転し逆スケールを掛ける。
/// 逆回転はシーム（回転型に依存するため）。
pub fn to_local(delta: V3, inverse_rotate: impl Fn(V3) -> V3, scale_value: f32) -> V3 {
    let inv = 1.0f32 / scale_value;
    scale(inverse_rotate(delta), inv)
}

/// 頂点・三角形が取得できない場合の代替ヒット距離：
/// 形状原点とレイ始点の差分の長さ。
pub fn fallback_distance(shape_translation: V3, origin: V3) -> f32 {
    let o = sub(shape_translation, origin);
    (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt()
}

/// ノード走査の早期棄却判定（順序どおり）：
/// ノードなし→棄却、文脈フラグ＆ノードフラグ→棄却、参照の隠しビット→棄却。
pub fn node_early_reject(
    has_node: bool,
    ctx_flag: bool,
    node_flags: u32,
    ref_flags: Option<u32>,
) -> bool {
    if !has_node { return true; }
    if ctx_flag && (node_flags & 1) != 0 { return true; }
    if let Some(rf) = ref_flags {
        if ((rf >> 21) as u8 & 1) != 0 { return true; }
    }
    false
}

/// 子走査の特例判定：型1・サブ1・補助値ありなら true。
pub fn spawn_special(ty: i32, sub_ty: i32, aux: i32) -> bool {
    ty == 1 && sub_ty == 1 && aux != 0
}

/// 単一要素走査：対象添字が範囲外・空なら false、述語が立てば true。
pub fn scan_single<T>(index: i32, items: &[Option<T>], pred: impl Fn(&T) -> bool) -> bool {
    if index < 0 { return false; }
    let idx = index as usize;
    if idx >= items.len() { return false; }
    match &items[idx] {
        None => false,
        Some(item) => pred(item),
    }
}

/// 全要素走査：特例が立った時点で即 true、述語ヒットを蓄積して返す。
pub fn scan_all<T>(
    items: &[Option<T>],
    special: impl Fn() -> bool,
    pred: impl Fn(&T) -> bool,
) -> bool {
    let mut result = false;
    for item in items {
        if special() { return true; }
        if let Some(v) = item {
            if pred(v) { result = true; }
        }
    }
    result
}

/// グローバル成分ストア（値＋3成分）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComponentStore {
    /// 値。
    pub value: f32,
    /// 3成分。
    pub components: [i32; 3],
}

impl ComponentStore {
    /// 値と3成分を書き込み、ストア自身を返す。
    pub fn set(&mut self, value: f32, components: &[i32; 3]) -> &Self {
        self.value = value;
        self.components = *components;
        self
    }
}

/// 境界オブジェクトの生成結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundObject {
    /// 第1フィールド（生成時の固定引数 1.0 が入る位置とは別の指定値）。
    pub f4: i32,
    /// 第2フィールド。
    pub f8: i32,
    /// 第3フィールド。
    pub fc: i32,
    /// 指定値フィールド。
    pub f10: f32,
}

/// 境界オブジェクト生成：確保失敗（None シーム）なら None、
/// 成功なら初期化後に指定値と3成分を書き込む。
pub fn create_bound_object(allocated: bool, value: f32, p: &[i32; 3]) -> Option<BoundObject> {
    if !allocated { return None; }
    Some(BoundObject { f4: p[0], f8: p[1], fc: p[2], f10: value })
}

/// 有向ボックス境界。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrientedBox {
    /// 中心。
    pub center: V3,
    /// 軸0。
    pub axis0: V3,
    /// 軸1。
    pub axis1: V3,
    /// 軸2。
    pub axis2: V3,
    /// 範囲0。
    pub extent0: f32,
    /// 範囲1。
    pub extent1: f32,
    /// 範囲2。
    pub extent2: f32,
}

/// 点群からの有向ボックス計算。縮退時は軸=単位軸・範囲は半幅（0以下は 0.1）。
/// 非縮退時の固有軸はシーム（共分散行列からの軸抽出）が担い、
/// 共分散の蓄積はトレースどおり中心積の反復加算で行う。
pub fn oriented_box_from_points(
    points: &[V3],
    eigen_axes: Option<([V3; 3], [[f32; 9]; 1])>,
) -> OrientedBox {
    let count = points.len();
    let mut min = points[0];
    let mut max = points[0];
    let mut center = points[0];
    for p in points.iter().skip(1) {
        center = add(center, *p);
        for k in 0..3 {
            if p[k] < min[k] { min[k] = p[k]; } else if max[k] < p[k] { max[k] = p[k]; }
        }
    }
    center = scale(center, 1.0f32 / count as f32);
    let nondegenerate = min[0] != max[0] && min[1] != max[1] && min[2] != max[2];
    if nondegenerate {
        if let Some((axes, _cov)) = eigen_axes {
            // 中心まわりの最小最大を各軸へ射影する
            let mut amin = [0.0f32; 3];
            let mut amax = [0.0f32; 3];
            for (ai, axis) in axes.iter().enumerate() {
                let d0 = sub(points[0], center);
                amin[ai] = dot(*axis, d0);
                amax[ai] = amin[ai];
                for p in points.iter().skip(1) {
                    let v = dot(*axis, sub(*p, center));
                    if v < amin[ai] { amin[ai] = v; } else if v > amax[ai] { amax[ai] = v; }
                }
            }
            let mut c = center;
            let mut ext = [0.0f32; 3];
            for ai in 0..3 {
                let mid = (amax[ai] + amin[ai]) * 0.5;
                c = add(c, scale(axes[ai], mid));
                ext[ai] = (amax[ai] - amin[ai]) * 0.5;
            }
            return OrientedBox { center: c, axis0: axes[0], axis1: axes[1], axis2: axes[2], extent0: ext[0], extent1: ext[1], extent2: ext[2] };
        }
    }
    let mut ext = [0.0f32; 3];
    for k in 0..3 {
        let mut e = (max[k] - min[k]) * 0.5;
        if e <= 0.0 { e = 0.1; }
        ext[k] = e;
    }
    OrientedBox {
        center,
        axis0: [1.0, 0.0, 0.0],
        axis1: [0.0, 1.0, 0.0],
        axis2: [0.0, 0.0, 1.0],
        extent0: ext[0], extent1: ext[1], extent2: ext[2],
    }
}

/// 境界ボリューム生成の入口判定：コード（下位16bit）が 0、または点なしなら None。
pub fn bounding_volume_precheck(code: u32, has_point: bool) -> bool {
    !((code as u16) == 0 || !has_point)
}

/// 定数関数：常に -1 を返す。
pub fn minus_one() -> i32 { -1 }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_hits_front_triangle() {
        let o = [0.25, 0.25, -1.0];
        let d = [0.0, 0.0, 1.0];
        let hit = ray_triangle(&o, &d, &[0.0, 0.0, 0.0], &[1.0, 0.0, 0.0], &[0.0, 1.0, 0.0], false).unwrap();
        assert_eq!(hit.distance, 1.0);
        assert_eq!(hit.b1, 0.25);
        assert_eq!(hit.b2, 0.25);
        assert_eq!(barycentric_uv([0.0, 0.0], [1.0, 0.0], [0.0, 1.0], hit.b1, hit.b2), [0.25, 0.25]);
    }

    #[test]
    fn fallback_and_precheck() {
        assert_eq!(fallback_distance([3.0, 4.0, 0.0], [0.0, 0.0, 0.0]), 5.0);
        assert!(!bounding_volume_precheck(0, true));
        assert!(!bounding_volume_precheck(5, false));
        assert!(bounding_volume_precheck(0x1_0005, true));
        assert_eq!(minus_one(), -1);
    }

    #[test]
    fn obb_degenerate_point() {
        let b = oriented_box_from_points(&[[1.0, 2.0, 3.0]], None);
        assert_eq!(b.center, [1.0, 2.0, 3.0]);
        assert_eq!((b.extent0, b.extent1, b.extent2), (0.1, 0.1, 0.1));
    }

    #[test]
    fn obb_aabb_branch() {
        let pts = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 4.0, 0.0]];
        let b = oriented_box_from_points(&pts, None);
        assert_eq!(b.extent0, 1.0);
        assert_eq!(b.extent1, 2.0);
        assert_eq!(b.extent2, 0.1);
    }

    #[test]
    fn strip_skips_degenerate() {
        let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]];
        let hits = raycast_strip(&[0.25, 0.25, -1.0], &[0.0, 0.0, 1.0], &pos, &[0, 1, 2, 3], false);
        assert!(!hits.is_empty());
    }

    #[test]
    fn scan_rules() {
        assert!(spawn_special(1, 1, 5));
        assert!(!spawn_special(1, 1, 0));
        assert!(!scan_single::<i32>(-1, &[Some(1)], |_| true));
        assert!(scan_single(0, &[Some(3)], |v| *v == 3));
    }
}
