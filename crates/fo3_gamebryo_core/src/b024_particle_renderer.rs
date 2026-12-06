//! # パーティクルレンダラの四角形展開（サブテクスチャつき）
//!
//! 基準軸 U・V から法線（U × V）を求め、粒子ごとに四角形頂点を生成する。
//! 回転角の有無と色の有無で分岐し、各頂点へサブテクスチャ番号を
//! 浮動小数として載せる点がコンソール側の展開と異なる。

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

/// 浮動小数を整数へ変換する（切り捨て）。
fn float_to_int(value: f32) -> i32 {
    value as i32
}

/// RGBA 色を ARGB の 32 ビット値へ詰める（8 ビットずつ逐次シフトする原典形式）。
fn pack_color(color: [f32; 4]) -> u32 {
    let mut packed = float_to_int(color[3] * 255.0) as u32;
    packed = (packed << 8) | float_to_int(color[0] * 255.0) as u32;
    packed = (packed << 8) | float_to_int(color[1] * 255.0) as u32;
    packed = (packed << 8) | float_to_int(color[2] * 255.0) as u32;
    packed
}

/// 展開された頂点 1 個（サブテクスチャ番号つき）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleVertex {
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
    /// サブテクスチャ番号（浮動小数表現）。
    pub sub_texture: f32,
}

fn push_quad(
    out: &mut Vec<ParticleVertex>,
    center: Vec3f,
    a: Vec3f,
    b: Vec3f,
    color: u32,
    normal: Vec3f,
    sub_texture: f32,
) {
    let mut push = |pos: Vec3f, u: f32, v: f32| {
        out.push(ParticleVertex {
            pos,
            color,
            normal,
            u,
            v,
            sub_texture,
        });
    };
    push(sub(center, a), 0.0, 1.0);
    push(sub(center, b), 1.0, 1.0);
    push(add(center, a), 1.0, 0.0);
    push(add(center, b), 0.0, 0.0);
}

/// 粒子列から四角形頂点列を生成する。
///
/// 法線は成分ごとに U × V を計算する。半径はサイズ × スケール。
/// 回転角がある場合: A = (cos + sin) * 半径 な U 成分と (cos - sin) * 半径 な
/// V 成分の合成、B = 符号を替えた合成。回転角がない場合:
/// A = 半径 * (V + U)、B = 半径 * (V - U)。色がない場合は 0xFFFFFFFF。
#[allow(clippy::too_many_arguments)]
pub fn build_renderer_particle_quads(
    axis_u: Vec3f,
    axis_v: Vec3f,
    positions: &[Vec3f],
    colors: Option<&[[f32; 4]]>,
    sizes: &[f32],
    scales: &[f32],
    rot_angles: Option<&[f32]>,
    sub_textures: &[u8],
    count: usize,
) -> Vec<ParticleVertex> {
    let normal = [
        axis_v[2] * axis_u[1] - axis_v[1] * axis_u[2],
        axis_u[2] * axis_v[0] - axis_u[0] * axis_v[2],
        axis_v[1] * axis_u[0] - axis_v[0] * axis_u[1],
    ];
    let mut out = Vec::with_capacity(count * 4);
    for i in 0..count {
        let color = match colors {
            Some(colors) => pack_color(colors[i]),
            None => 0xFFFF_FFFF,
        };
        let radius = sizes[i] * scales[i];
        let (a, b) = match rot_angles {
            Some(angles) => {
                let (s, c) = angles[i].sin_cos();
                let cos_plus = (c + s) * radius;
                let cos_minus = (c - s) * radius;
                (
                    add(scale(axis_u, cos_plus), scale(axis_v, cos_minus)),
                    add(scale(axis_u, -cos_minus), scale(axis_v, cos_plus)),
                )
            }
            None => {
                let v_minus_u = sub(axis_v, axis_u);
                let v_plus_u = add(axis_v, axis_u);
                (scale(v_plus_u, radius), scale(v_minus_u, radius))
            }
        };
        push_quad(
            &mut out,
            positions[i],
            a,
            b,
            color,
            normal,
            sub_textures[i] as f32,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_rotation_no_color() {
        let verts = build_renderer_particle_quads(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            &[[5.0, 5.0, 5.0]],
            None,
            &[2.0],
            &[0.5],
            None,
            &[7],
            1,
        );
        assert_eq!(verts.len(), 4);
        // 半径 = 1、A = (1,1,0)、B = (-1,1,0)、法線 = (0,0,1)
        assert_eq!(verts[0].pos, [4.0, 4.0, 5.0]);
        assert_eq!(verts[1].pos, [6.0, 4.0, 5.0]);
        assert_eq!(verts[2].pos, [6.0, 6.0, 5.0]);
        assert_eq!(verts[3].pos, [4.0, 6.0, 5.0]);
        assert_eq!(verts[0].normal, [0.0, 0.0, 1.0]);
        assert_eq!(verts[0].color, 0xFFFF_FFFF);
        assert_eq!(verts[0].sub_texture, 7.0);
    }

    #[test]
    fn rotation_zero_angle_with_color() {
        let verts = build_renderer_particle_quads(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            &[[0.0, 0.0, 0.0]],
            Some(&[[0.0, 0.0, 1.0, 1.0]]),
            &[3.0],
            &[1.0],
            Some(&[0.0]),
            &[0],
            1,
        );
        // sin=0, cos=1: A = 3U + 3V、B = -3U + 3V
        assert_eq!(verts[0].pos, [-3.0, -3.0, 0.0]);
        assert_eq!(verts[1].pos, [3.0, -3.0, 0.0]);
        assert_eq!(verts[2].pos, [3.0, 3.0, 0.0]);
        assert_eq!(verts[3].pos, [-3.0, 3.0, 0.0]);
        assert_eq!(verts[0].color, 0xFF00_00FF);
    }
}
