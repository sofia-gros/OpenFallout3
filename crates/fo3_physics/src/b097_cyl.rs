//! 円柱形状系（支持点、球列、AABB、レイキャスト、メッシュ生成の純粋部）。
use crate::b097_vec4::V4;

/// 円柱の固定シーム定数束（009e5520）。値は原典グローバル由来で特定できないため引数で受ける。
#[derive(Clone, Copy, Debug)]
pub struct CylConsts {
    pub threshold: f32,
    pub factor: f32,
    pub bias: f32,
    pub angle_scale: f32,
    pub half_step: f32,
}

/// VA 009e5520: 支持頂点 ID の符号化と放射方向の再構成。
/// 浮動小数→整数変換はシーム `float_to_int`。
pub fn f009e5520(
    dir: V4,
    verts: [V4; 2],
    perp1: V4,
    perp2: V4,
    radius: f32,
    k: &CylConsts,
    float_to_int: &dyn Fn(f32) -> i32,
) -> (V4, u32) {
    let axis = V4::sub(verts[1], verts[0]);
    let mut u = V4::dot3(dir, perp1);
    let mut v = V4::dot3(dir, perp2);
    let len2 = u * u + v * v;
    if k.threshold <= len2 {
        let inv_len = 1.0 / len2.sqrt();
        v *= inv_len;
        u *= inv_len;
    } else {
        v = 0.0;
        u = 1.0;
    }
    let v_sign = v >= 0.0;
    let u_sign = u >= 0.0;
    let abs_v = v.abs();
    let abs_u = u.abs();
    let (sin_lesser, min_abs) = if abs_v <= abs_u { (1i32, abs_v) } else { (0i32, abs_u) };
    let da = dir.y * axis.y + dir.x * axis.x + dir.z * axis.z;
    let is_base_a = da <= 0.0;
    let angle_index = float_to_int(k.factor * min_abs - k.bias + k.half_step);
    let mut vertex_id = (sin_lesser + 2 * (u_sign as i32 + 2 * (v_sign as i32 + 2 * is_base_a as i32))) << 4;
    vertex_id += angle_index;
    let idx = (vertex_id as u16) & 0x3f;
    let id16 = vertex_id as u16;
    let half = idx as f32 + 0.5;
    let base_bit = (id16 >> 6) & 1;
    let sin_sign = (id16 >> 5) & 1;
    let cos_sign = (id16 >> 4) & 1;
    let s = half * k.angle_scale;
    let c = (1.0 - s * s).sqrt();
    if vertex_id & (1 << 7) != 0 {
        v = s;
        u = c;
    } else {
        u = s;
        v = c;
    }
    if sin_sign == 0 {
        v = -v;
    }
    if cos_sign == 0 {
        u = -u;
    }
    let radial = V4::add(perp2.mul_scalar(v), perp1.mul_scalar(u)).mul_scalar(radius);
    let out = V4::add(verts[(1 - base_bit) as usize], radial);
    (out, vertex_id as u32 | 0x3f00_0000)
}

/// 球レコード（009e5ae0）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SphereRec {
    pub pos_radius: V4,
}

/// VA 009e5ae0: 18 球の配置。高さ条件で heightShift と半径係数を切り替える。
pub fn f009e5ae0(
    vertex_a: V4,
    vertex_b: V4,
    perp1: V4,
    perp2: V4,
    cyl_radius: f32,
    base_factor: f32,
    shape_radius: f32,
    get_vertex: &dyn Fn(usize) -> V4,
) -> [SphereRec; 18] {
    let mut height_shift = 0.0f32;
    let mut r = cyl_radius;
    let axis = V4::sub(vertex_b, vertex_a);
    let height_sqr = axis.len_sq3();
    if height_sqr >= cyl_radius * 4.0 * cyl_radius {
        height_shift = cyl_radius;
        r = cyl_radius * base_factor;
    }
    let d = r * 0.70710678;
    let mut diag1 = V4::add(perp1, perp2).mul_scalar(d);
    let mut diag2 = V4::sub(perp1, perp2).mul_scalar(d);
    let mut p1 = perp1.mul_scalar(r);
    let mut p2 = perp2.mul_scalar(r);
    diag1.w = 0.0;
    diag2.w = 0.0;
    p1.w = 0.0;
    p2.w = 0.0;
    let mut out = [SphereRec::default(); 18];
    for i in 0..2usize {
        let mut center = get_vertex(i);
        center.w = shape_radius;
        let base = i * 8;
        let seq = [
            V4::add(center, p1),
            V4::add(center, diag1),
            V4::add(center, p2),
            V4::sub(center, diag2),
            V4::sub(center, p1),
            V4::sub(center, diag1),
            V4::sub(center, p2),
            V4::add(center, diag2),
        ];
        for (j, s) in seq.iter().enumerate() {
            out[base + j].pos_radius = *s;
        }
    }
    let unit_axis = V4::cross3(perp1, perp2);
    out[16].pos_radius = V4::add(get_vertex(0), unit_axis.mul_scalar(height_shift));
    out[17].pos_radius = V4::add(get_vertex(1), unit_axis.mul_scalar(-height_shift));
    let axis_radius = height_shift + shape_radius;
    out[16].pos_radius.w = axis_radius;
    out[17].pos_radius.w = axis_radius;
    out
}

/// VA 009e5f80: 円柱 AABB。軸成分ごとに sqrt(1.01 - a^2) を取り半径を掛け、許容分を拡縮する。
pub fn f009e5f80(obj: [V4; 2], cyl_radius: f32, radius: f32, tolerance: f32) -> (V4, V4) {
    let mut axis = V4::sub(obj[1], obj[0]).normalize3();
    axis.x = (1.01 - axis.x * axis.x).sqrt();
    axis.y = (1.01 - axis.y * axis.y).sqrt();
    axis.z = (1.01 - axis.z * axis.z).sqrt();
    axis = axis.mul_scalar(cyl_radius);
    let tol = V4::set_all(radius + tolerance);
    let tol4 = V4::add(tol, axis);
    let min = V4::sub(V4::min_comp(obj[0], obj[1]), tol4);
    let max = V4::add(V4::max_comp(obj[0], obj[1]), tol4);
    (min, max)
}

/// VA 009e6e10: 基底クラス引数 9 と 2 ベクトル・半径・2 整数の保持レコード。
#[derive(Clone, Copy, Debug)]
pub struct Rec6e10 {
    pub base_arg: i32,
    pub a: V4,
    pub b: V4,
    pub c: f32,
    pub d: i32,
    pub e: i32,
}

/// VA 009e6e10 本体。
pub fn f009e6e10(a: V4, b: V4, c: f32, d: i32, e: i32) -> Rec6e10 {
    Rec6e10 { base_arg: 9, a, b, c, d, e }
}

/// VA 009e5e90 の後半コピー部: 2 つの float4 を保持フィールドへ写す。
pub fn f009e5e90_copy(a: &[f32; 4], b: &[f32; 4]) -> ([f32; 4], [f32; 4]) {
    (*a, *b)
}
