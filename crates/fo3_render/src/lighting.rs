//! # Gamebryo 2.6 セル環境光・点光源ライティングモジュール
//!
//! 参照元:
//! - `references/openmw/components/esm4/loadcell.hpp:L87` (`Lighting`)
//! - `references/openmw/components/esm4/loadligh.hpp:L58` (`Light::Data`)
//! - `references/openmw/files/shaders/lib/light/util.glsl:L45-97` (`calcPointLighting`)
//! - Gamebryo 2.6 `NiPointLight`, `NiAmbientLight`, `NiDirectionalLight`

use bytemuck::{Pod, Zeroable};
use fo3_esm::CellLighting;
use glam::Vec3;

/// シェーダーに渡す単一点光源データ (32 バイト)。
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct GpuPointLight {
    /// XYZ: ワールド座標, W: 最大到達半径 (radius)
    pub pos_radius: [f32; 4],
    /// RGB: 光源色 (0.0..1.0), W: 減衰指数 (falloff)
    pub color_falloff: [f32; 4],
}

impl Default for GpuPointLight {
    fn default() -> Self {
        Self {
            pos_radius: [0.0; 4],
            color_falloff: [0.0; 4],
        }
    }
}

/// シェーダーに渡すセル全体のライティング Uniform 構造体 (1104 バイト)。
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct LightingUniform {
    /// アンビエント環境光色 (RGB, W=1.0)
    pub ambient_color: [f32; 4],
    /// 指向性平行光源色 (RGB, W=0.0)
    pub dir_light_color: [f32; 4],
    /// 指向性平行光の照射方向 (正規化 XYZ, W=0.0)
    pub dir_light_dir: [f32; 4],
    /// RGB: フォグ色, W: フォグ開始距離 (near)
    pub fog_color_near: [f32; 4],
    /// X: フォグ最大距離 (far), Y: フォグ濃度指数 (power), Z: 有効点光源数, W: 未使用
    pub fog_far_power: [f32; 4],
    /// 最大 32 個の配置点光源配列
    pub point_lights: [GpuPointLight; 32],
}

impl Default for LightingUniform {
    fn default() -> Self {
        Self {
            ambient_color: [0.35, 0.35, 0.35, 1.0],
            dir_light_color: [0.65, 0.65, 0.65, 0.0],
            dir_light_dir: [0.5, 0.5, 0.8, 0.0],
            fog_color_near: [0.0, 0.0, 0.0, 0.0],
            fog_far_power: [0.0, 1.0, 0.0, 0.0],
            point_lights: [GpuPointLight::default(); 32],
        }
    }
}

/// 配置された点光源情報。
#[derive(Clone, Copy, Debug)]
pub struct PlacedPointLight {
    pub position: Vec3,
    pub radius: f32,
    pub color: [f32; 3],
    pub falloff: f32,
    /// この光源が所属するセルの FormID (Worldstreaming 用)。
    /// セルアンロード時に光源も一緒に除去するために使う。
    pub cell_id: Option<u32>,
    /// ESM `LIGH` フラグ (0x08=Flicker, 0x40=FlickerSlow, 0x80=Pulse, 0x100=PulseSlow; 07節 B1)
    pub flags: i32,
}

impl LightingUniform {
    /// セル環境光 (XCLL) および配置点光源群から LightingUniform を構築する。
    ///
    /// カメラ位置単体ではなく、カメラ注視点（focus_pos / アクター位置）の双方からの距離を考慮して
    /// 室内サルーン等の局所点光源（電球照明）が確実に 16 灯の Uniform バッファに入るよう選定する。
    /// 参照元: Gamebryo 2.6 `NiPointLight`, `references/openmw/files/shaders/lib/light/util.glsl:L45-97`
    pub fn from_cell_lighting_with_focus(
        cell_lighting: Option<&CellLighting>,
        lights: &[PlacedPointLight],
        camera_pos: Vec3,
        focus_pos: Option<Vec3>,
    ) -> Self {
        Self::from_cell_lighting_with_time(cell_lighting, lights, camera_pos, focus_pos, 0.0)
    }

    /// 経過時刻 `time_sec` を用いて LIGH のフリッカー/パルス変調を適用する (07節 B1 是正)。
    pub fn from_cell_lighting_with_time(
        cell_lighting: Option<&CellLighting>,
        lights: &[PlacedPointLight],
        camera_pos: Vec3,
        focus_pos: Option<Vec3>,
        time_sec: f32,
    ) -> Self {
        let mut uniform = Self::default();

        if let Some(lgt) = cell_lighting {
            // RGBA 各要素を 0..255 から 0.0..1.0 に正規化
            uniform.ambient_color = [
                lgt.ambient[0] as f32 / 255.0,
                lgt.ambient[1] as f32 / 255.0,
                lgt.ambient[2] as f32 / 255.0,
                1.0,
            ];

            let dir_r = lgt.directional[0] as f32 / 255.0;
            let dir_g = lgt.directional[1] as f32 / 255.0;
            let dir_b = lgt.directional[2] as f32 / 255.0;
            uniform.dir_light_color = [dir_r, dir_g, dir_b, 0.0];

            // 指向性光の角度計算 (Gamebryo 回転)
            let rot_xy = (lgt.rotation_xy as f32).to_radians();
            let rot_z = (lgt.rotation_z as f32).to_radians();
            let dir_x = rot_z.cos() * rot_xy.cos();
            let dir_y = rot_z.cos() * rot_xy.sin();
            let dir_z = rot_z.sin();
            let dir = Vec3::new(dir_x, dir_y, dir_z).normalize_or_zero();
            uniform.dir_light_dir = [dir.x, dir.y, dir.z, 0.0];

            uniform.fog_color_near = [
                lgt.fog_color[0] as f32 / 255.0,
                lgt.fog_color[1] as f32 / 255.0,
                lgt.fog_color[2] as f32 / 255.0,
                lgt.fog_near,
            ];

            uniform.fog_far_power = [
                lgt.fog_far,
                if lgt.fog_power > 0.01 {
                    lgt.fog_power
                } else {
                    1.0
                },
                0.0,
                0.0,
            ];
        }

        // カメラおよび注視点（被写体）に近い順に最大 16 個の点光源を選択
        // 注視点 (focus_pos) がある場合は注視点への近さを優先し、手前だけでなく被写体周辺の電球を確実に拾う
        let mut sorted_lights: Vec<&PlacedPointLight> = lights.iter().collect();
        sorted_lights.sort_by(|a, b| {
            let score_a = if let Some(focus) = focus_pos {
                a.position.distance_squared(focus) * 0.7
                    + a.position.distance_squared(camera_pos) * 0.3
            } else {
                a.position.distance_squared(camera_pos)
            };
            let score_b = if let Some(focus) = focus_pos {
                b.position.distance_squared(focus) * 0.7
                    + b.position.distance_squared(camera_pos) * 0.3
            } else {
                b.position.distance_squared(camera_pos)
            };
            score_a
                .partial_cmp(&score_b)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let num_lights = sorted_lights.len().min(32);
        for (i, light) in sorted_lights.iter().take(num_lights).enumerate() {
            let phase = (light.position.x * 0.013 + light.position.y * 0.017 + light.position.z * 0.011).rem_euclid(std::f32::consts::TAU);
            let intensity = if (light.flags & 0x08) != 0 {
                // Flicker
                0.78 + 0.22 * (time_sec * 17.3 + phase).sin().abs()
            } else if (light.flags & 0x40) != 0 {
                // FlickerSlow
                0.82 + 0.18 * (time_sec * 6.7 + phase).sin().abs()
            } else if (light.flags & 0x80) != 0 {
                // Pulse
                0.65 + 0.35 * (0.5 + 0.5 * (time_sec * 4.5 + phase).sin())
            } else if (light.flags & 0x100) != 0 {
                // PulseSlow
                0.65 + 0.35 * (0.5 + 0.5 * (time_sec * 1.8 + phase).sin())
            } else {
                1.0
            };
            let is_spot = (light.flags & 0x0200) != 0;
            let encoded_falloff = if is_spot {
                -light.falloff.abs().max(0.5)
            } else {
                light.falloff.abs()
            };
            uniform.point_lights[i] = GpuPointLight {
                pos_radius: [
                    light.position.x,
                    light.position.y,
                    light.position.z,
                    light.radius,
                ],
                color_falloff: [
                    light.color[0] * intensity,
                    light.color[1] * intensity,
                    light.color[2] * intensity,
                    encoded_falloff,
                ],
            };
        }
        uniform.fog_far_power[2] = num_lights as f32;

        uniform
    }

    /// カメラ位置基準で点光源を選択する従来のファクトリ関数（後方互換用）。
    pub fn from_cell_lighting(
        cell_lighting: Option<&CellLighting>,
        lights: &[PlacedPointLight],
        camera_pos: Vec3,
    ) -> Self {
        Self::from_cell_lighting_with_focus(cell_lighting, lights, camera_pos, None)
    }
}
