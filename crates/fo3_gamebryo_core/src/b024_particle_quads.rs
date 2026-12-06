//! # コンソールレンダラの四角形展開（角度つき／なし）
//!
//! 中心点列から画面向き四角形の頂点列を生成する中核計算。
//! 法線は右方向と上方向の外積、色は各成分を 255 倍して整数化し
//! ARGB に詰める。分岐構造（角度の有無 × 色の有無）は原典通り。

/// 3 成分ベクトル。
pub type Vec3f = [f32; 3];

fn add(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: Vec3f, s: f32) -> Vec3f {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn cross(a: Vec3f, b: Vec3f) -> Vec3f {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// 浮動小数を整数へ変換する（切り捨て）。
fn float_to_int(value: f32) -> i32 {
    value as i32
}

/// RGBA 色を ARGB の 32 ビット値へ詰める。
fn pack_color(color: [f32; 4]) -> u32 {
    let a = float_to_int(color[3] * 255.0) as u32;
    let r = float_to_int(color[0] * 255.0) as u32;
    let g = float_to_int(color[1] * 255.0) as u32;
    let b = float_to_int(color[2] * 255.0) as u32;
    (a << 24) | (r << 16) | (g << 8) | b
}

/// 展開された頂点 1 個。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadVertex {
    /// 位置。
    pub pos: Vec3f,
    /// 詰めた色。
    pub color: u32,
    /// 法線。
    pub normal: Vec3f,
    /// テクスチャ座標 u。
    pub u: f32,
    /// テクスチャ座標 v。
    pub v: f32,
}

fn vertex(pos: Vec3f, color: u32, normal: Vec3f, u: f32, v: f32) -> QuadVertex {
    QuadVertex {
        pos,
        color,
        normal,
        u,
        v,
    }
}

/// 四角形 4 頂点を標準順（-A, -B, +A, +B／UV は (0,1),(1,1),(1,0),(0,0)）で追加する。
fn push_quad(out: &mut Vec<QuadVertex>, center: Vec3f, a: Vec3f, b: Vec3f, color: u32, normal: Vec3f) {
    out.push(vertex(sub(center, a), color, normal, 0.0, 1.0));
    out.push(vertex(sub(center, b), color, normal, 1.0, 1.0));
    out.push(vertex(add(center, a), color, normal, 1.0, 0.0));
    out.push(vertex(add(center, b), color, normal, 0.0, 0.0));
}

/// 中心点列から四角形頂点列を生成する。
///
/// - `angles` がある場合: 角度ごとに sin/cos を求め、
///   A = (sin + cos) * scale な右＋上合成、B = (cos - sin) * scale な合成を使う。
/// - `angles` がない場合: 合成は (上 + 右) * scale と (上 - 右) * scale。
/// - `colors` がない場合の色は 0xFFFFFFFF 固定。
/// - scale は幅 × 高さ。法線は右 × 上の外積で全頂点共通。
#[allow(clippy::too_many_arguments)]
pub fn build_particle_quads(
    right: Vec3f,
    up: Vec3f,
    centers: &[Vec3f],
    colors: Option<&[[f32; 4]]>,
    widths: &[f32],
    heights: &[f32],
    angles: Option<&[f32]>,
    count: usize,
) -> Vec<QuadVertex> {
    let normal = cross(right, up);
    let mut out = Vec::with_capacity(count * 4);
    match angles {
        Some(angles) => {
            for i in 0..count {
                let color = match colors {
                    Some(colors) => pack_color(colors[i]),
                    None => 0xFFFF_FFFF,
                };
                let f_scale = widths[i] * heights[i];
                let (sin, cos) = angles[i].sin_cos();
                let f_a = (sin + cos) * f_scale;
                let f_b = (cos - sin) * f_scale;
                let a = add(scale(right, f_a), scale(up, f_b));
                let b = add(scale(right, -f_b), scale(up, f_a));
                push_quad(&mut out, centers[i], a, b, color, normal);
            }
        }
        None => {
            let diff = sub(up, right);
            let sum = add(up, right);
            for i in 0..count {
                let color = match colors {
                    Some(colors) => pack_color(colors[i]),
                    None => 0xFFFF_FFFF,
                };
                let f_scale = widths[i] * heights[i];
                let a = scale(sum, f_scale);
                let b = scale(diff, f_scale);
                push_quad(&mut out, centers[i], a, b, color, normal);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_angle_no_color_uses_white_and_sum_diff() {
        let verts = build_particle_quads(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            &[[10.0, 20.0, 30.0]],
            None,
            &[2.0],
            &[3.0],
            None,
            1,
        );
        assert_eq!(verts.len(), 4);
        // scale = 6、A = (上+右)*6 = (6,6,0)、B = (上-右)*6 = (-6,6,0)
        assert_eq!(verts[0].pos, [4.0, 14.0, 30.0]);
        assert_eq!(verts[1].pos, [16.0, 14.0, 30.0]);
        assert_eq!(verts[2].pos, [16.0, 26.0, 30.0]);
        assert_eq!(verts[3].pos, [4.0, 26.0, 30.0]);
        assert_eq!(verts[0].color, 0xFFFF_FFFF);
        assert_eq!(verts[0].normal, [0.0, 0.0, 1.0]);
        assert_eq!((verts[0].u, verts[0].v), (0.0, 1.0));
        assert_eq!((verts[2].u, verts[2].v), (1.0, 0.0));
    }

    #[test]
    fn angle_zero_with_color() {
        let verts = build_particle_quads(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.0, 0.0]],
            Some(&[[1.0, 0.5, 0.0, 1.0]]),
            &[1.0],
            &[1.0],
            Some(&[0.0]),
            1,
        );
        // sin=0, cos=1: A = 右*1 + 上*1、B = 右*(-1) + 上*1
        assert_eq!(verts[0].pos, [-1.0, -1.0, 0.0]);
        assert_eq!(verts[1].pos, [1.0, -1.0, 0.0]);
        assert_eq!(verts[2].pos, [1.0, 1.0, 0.0]);
        assert_eq!(verts[3].pos, [-1.0, 1.0, 0.0]);
        // a=255, r=255, g=127（0.5*255=127.5 を切り捨て）, b=0
        assert_eq!(verts[0].color, 0xFFFF_7F00);
    }

    #[test]
    fn pack_color_truncates() {
        assert_eq!(pack_color([0.0, 0.0, 0.0, 0.0]), 0);
        assert_eq!(pack_color([1.0, 1.0, 1.0, 1.0]), 0xFFFF_FFFF);
    }
}
