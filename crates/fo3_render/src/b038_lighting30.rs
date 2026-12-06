//! B038 下書き: ライティング定数パケット群の計算トレース移植。
//!
//! グローバル範囲への vtable 経由適用、パケット適用、変換済み位置・行列・
//! 霧平面の更新、光源の色加算とクランプを扱う。デバイス／vtable 呼出は
//! 名前つきシームとして明示する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];
/// 3 成分ベクトル。
pub type Vec3 = [f32; 3];

/// ライティンググローバル群。
#[derive(Clone, Debug, PartialEq)]
pub struct LightingGlobals {
    /// 現在のパケット（4 成分×4 相当を 4 つの Vec4 で保持）。
    pub packet: [Vec4; 4],
    /// ダーティフラグ。
    pub dirty: bool,
    /// パケット適用済みフラグ（bf4）。
    pub packet_applied: bool,
    /// 補助フラグ（bf5）。
    pub flag_bf5: bool,
    /// 別系統パケット（b70）。
    pub separate_packet: Vec4,
    /// 霧色行列行（4 行）。
    pub fog_rows: [Vec4; 4],
    /// 霧補助値 1。
    pub fog_aux1: Vec4,
    /// 霧補助値 2。
    pub fog_aux2: Vec4,
    /// 位置オフセット。
    pub position_offset: Vec3,
    /// 変換済み位置（w=1）。
    pub transformed_pos: Vec4,
    /// 変換済み位置（w=対象値）。
    pub transformed_pos_w: Vec4,
    /// 霧平面 1。
    pub fog_plane1: Vec4,
    /// 霧平面 2。
    pub fog_plane2: Vec4,
    /// 影用クアッド 0。
    pub shadow_quad0: Vec4,
    /// 影用クアッド 1。
    pub shadow_quad1: Vec4,
    /// 影用スカラー対。
    pub shadow_scalars: [f32; 2],
    /// 影用霧色（色）。
    pub shadow_fog_color: Vec4,
    /// 影用霧色（範囲）。
    pub shadow_fog_range: Vec4,
}

impl Default for LightingGlobals {
    fn default() -> Self {
        LightingGlobals {
            packet: [[0.0; 4]; 4],
            dirty: false,
            packet_applied: false,
            flag_bf5: false,
            separate_packet: [0.0; 4],
            fog_rows: [[0.0; 4]; 4],
            fog_aux1: [0.0; 4],
            fog_aux2: [0.0; 4],
            position_offset: [0.0; 3],
            transformed_pos: [0.0; 4],
            transformed_pos_w: [0.0; 4],
            fog_plane1: [0.0; 4],
            fog_plane2: [0.0; 4],
            shadow_quad0: [0.0; 4],
            shadow_quad1: [0.0; 4],
            shadow_scalars: [0.0; 2],
            shadow_fog_color: [0.0; 4],
            shadow_fog_range: [0.0; 4],
        }
    }
}

/// グローバル範囲適用: 0x470 バイト幅（0x11c 個の i32）の範囲を先頭から辿り、
/// 各値を vtable スロット 0x128 のシームへ渡す。
pub fn apply_to_global_range(range: &[i32], apply: &mut dyn FnMut(i32)) {
    // 範囲はアドレス 0x1200ec0..0x1201080 = 0x1c0/4 = 112 要素ではなく
    // ポインタ走査で (0x1201080-0x1200ec0)/4 = 112 要素。
    let count = range.len().min(112);
    for i in 0..count {
        let v = range[i];
        apply(v);
    }
}

/// パケット適用: パケットをコピーし、状態フラグを
/// (引数 || 旧フラグ) で更新してから、旧フラグへ引数を書く。
pub fn apply_lighting_packet(
    globals: &mut LightingGlobals,
    packet: &[Vec4; 4],
    flag: bool,
    state_flag: &mut bool,
) {
    globals.packet = *packet;
    *state_flag = flag || globals.packet_applied;
    globals.packet_applied = flag;
}

/// 変換済み位置更新: どちらかの有効フラグが立っているときだけ、
/// ワールド位置＋カメラ位置を行列シームで変換し、w=1 と w=対象値の
/// 2 つの結果を書く。
#[allow(clippy::too_many_arguments)]
pub fn update_transformed_position(
    globals: &mut LightingGlobals,
    flag_a: bool,
    flag_b: bool,
    world_position: Vec3,
    camera_position: Vec3,
    transform: &mut dyn FnMut(Vec3) -> Vec3,
    object_w: f32,
) {
    if flag_a || flag_b {
        let mut pos = world_position;
        pos[0] += camera_position[0];
        pos[1] += camera_position[1];
        pos[2] += camera_position[2];
        let out = transform(pos);
        globals.transformed_pos = [out[0], out[1], out[2], 1.0];
        globals.transformed_pos_w = [out[0], out[1], out[2], object_w];
    }
}

/// 行列更新: ダーティでなければ何もしない。恒等指定でなければ
/// 変換から、恒等指定なら既定平行移動から行列シームで組み立て、
/// 4 行と 2 つの補助値を書く。
pub fn update_shader_matrices(
    globals: &mut LightingGlobals,
    matrix_dirty: bool,
    identity: bool,
    build_matrix: &mut dyn FnMut(bool) -> [Vec4; 4],
    aux1: Vec4,
    aux2: Vec4,
) {
    if !matrix_dirty {
        return;
    }
    let m = build_matrix(identity);
    globals.fog_rows = m;
    globals.fog_aux1 = aux1;
    globals.fog_aux2 = aux2;
}

/// 位置オフセット更新: 有効フラグが立つとき、引数位置から既定位置と
/// カメラオフセットを引いた差分を書く。
pub fn update_position_offset(
    globals: &mut LightingGlobals,
    enabled: bool,
    pos: Vec3,
    default_pos: Vec3,
    camera_offset: Vec3,
) {
    if enabled {
        globals.position_offset = [
            pos[0] - default_pos[0] - camera_offset[0],
            pos[1] - default_pos[1] - camera_offset[1],
            pos[2] - default_pos[2] - camera_offset[2],
        ];
    }
}

/// 霧平面更新: 有効なとき、位置＋カメラで平面距離を評価した結果と、
/// 開始／終了値（両方 0 なら固定ベクトル）から第 2 平面を書く。
pub fn update_fog_planes(
    globals: &mut LightingGlobals,
    enabled: bool,
    world_position: Vec3,
    camera_position: Vec3,
    plane_normal: Vec3,
    plane_constant: f32,
    fog_end: f32,
    fog_start: f32,
) {
    if enabled {
        let position = [
            world_position[0] + camera_position[0],
            world_position[1] + camera_position[1],
            world_position[2] + camera_position[2],
        ];
        let distance = plane_normal[0] * position[0]
            + plane_normal[1] * position[1]
            + plane_normal[2] * position[2]
            + plane_constant;
        globals.fog_plane1 = [plane_normal[0], plane_normal[1], plane_normal[2], distance];
        globals.fog_plane2 = if fog_end == 0.0 && fog_start == 0.0 {
            [0.0, 0.0, -1.0, 0.0]
        } else {
            [fog_end, fog_end - fog_start, 1.0, 1.0]
        };
    }
}

/// 影シーンの霧設定: 所有者が無ければ何もしない。データがあれば
/// クアッド群をコピーし、霧色をゼロ初期化する。霧有効で霧データが
/// 取得でき、範囲が非ゼロなら色と範囲を書く。
#[allow(clippy::too_many_arguments)]
pub fn apply_shadow_fog(
    globals: &mut LightingGlobals,
    fog_enabled: bool,
    owner_present: bool,
    owner_data: Option<(Vec4, Vec4, f32, f32, f32)>,
    fog: Option<(f32, f32, f32, Vec3)>,
) {
    if !owner_present {
        return;
    }
    if let Some((q0, q1, f4c, f50, f54)) = owner_data {
        globals.shadow_quad0 = q0;
        globals.shadow_quad1 = q1;
        globals.shadow_scalars = [f4c, f50];
        globals.fog_plane1[0] = f54;
        globals.fog_plane1[1] = 1.0;
    }
    globals.shadow_fog_color = [0.0; 4];
    globals.shadow_fog_range = [0.0; 4];
    if !fog_enabled {
        return;
    }
    let Some((start, end, power, tint)) = fog else {
        return;
    };
    if end != 0.0 || start != 0.0 {
        globals.shadow_fog_range = [end, end - start, power, 0.0];
        globals.shadow_fog_color = [tint[0], tint[1], tint[2], 0.0];
    }
}

/// 光源色の適用: 上書き色があればそれを使い、前回色と異なるか分離
/// モードのときだけ処理する。合算モードでは現在のパケット色へ加算し
/// （条件付きでスケール、条件付きで 1.0 クランプ）、分離モードでは
/// 別パケットへ書く。合算時はダーティと適用フラグを立てる。
#[allow(clippy::too_many_arguments)]
pub fn apply_light_source(
    globals: &mut LightingGlobals,
    light_color: Vec3,
    override_color: Option<Vec3>,
    last_color: Vec3,
    separate: bool,
    scale_enabled: bool,
    scale: f32,
    intensity: f32,
) {
    let mut color = override_color.unwrap_or(light_color);
    if color[0] != last_color[0] || color[1] != last_color[1] || color[2] != last_color[2] || separate
    {
        if scale_enabled {
            let s = scale * intensity;
            color = [color[0] * s, color[1] * s, color[2] * s];
        }
        if !separate {
            let mut result = globals.packet[0];
            result[0] += color[0];
            result[1] += color[1];
            result[2] += color[2];
            if !scale_enabled {
                for c in result.iter_mut().take(3) {
                    if !(*c < 1.0) {
                        *c = 1.0;
                    }
                }
            }
            globals.packet[0] = result;
            globals.dirty = true;
            globals.packet_applied = true;
        } else {
            if !scale_enabled {
                for c in color.iter_mut() {
                    if !(*c < 1.0) {
                        *c = 1.0;
                    }
                }
            }
            globals.separate_packet = [color[0], color[1], color[2], 0.0];
        }
    }
}

/// ライティング設定: スケール解決シームの結果を記録し、既定パケットを
/// コピーし、ダーティと 2 つのフラグを立てる。特定コード
/// （0x1e0/0x1e1）では参照の差し替え、それ以外ではサブオブジェクト
/// 初期化シームを 2 回呼ぶ（差し替え自体はシーム側の責務とし、
/// ここでは分岐の選択だけを返す）。
pub fn set_lighting(
    globals: &mut LightingGlobals,
    code: i32,
    resolved_scale: &mut f32,
    resolve: &mut dyn FnMut(i32) -> f32,
    default_packet: &[Vec4; 4],
) -> bool {
    *resolved_scale = resolve(code);
    globals.packet = *default_packet;
    globals.dirty = true;
    globals.packet_applied = true;
    globals.flag_bf5 = true;
    code == 0x1e0 || code == 0x1e1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_flag_logic() {
        let mut g = LightingGlobals::default();
        g.packet_applied = true;
        let mut state = false;
        apply_lighting_packet(&mut g, &[[1.0; 4]; 4], false, &mut state);
        assert!(state);
        assert!(!g.packet_applied);
    }

    #[test]
    fn light_source_clamps_when_unscaled() {
        let mut g = LightingGlobals::default();
        g.packet[0] = [0.8, 0.2, 0.0, 0.0];
        apply_light_source(
            &mut g,
            [0.5, 0.5, 0.5],
            None,
            [0.0, 0.0, 0.0],
            false,
            false,
            1.0,
            1.0,
        );
        assert_eq!(g.packet[0], [1.0, 0.7, 0.5, 0.0]);
        assert!(g.dirty);
    }

    #[test]
    fn light_source_noop_when_same_color() {
        let mut g = LightingGlobals::default();
        apply_light_source(
            &mut g,
            [0.5, 0.5, 0.5],
            None,
            [0.5, 0.5, 0.5],
            false,
            false,
            1.0,
            1.0,
        );
        assert!(!g.dirty);
    }

    #[test]
    fn fog_plane_zero_range() {
        let mut g = LightingGlobals::default();
        update_fog_planes(&mut g, true, [1.0, 2.0, 3.0], [0.0; 3], [0.0, 0.0, 1.0], 0.0, 0.0, 0.0);
        assert_eq!(g.fog_plane2, [0.0, 0.0, -1.0, 0.0]);
        assert_eq!(g.fog_plane1, [0.0, 0.0, 1.0, 3.0]);
    }

    #[test]
    fn global_range_count() {
        let range = [7i32; 200];
        let mut seen = Vec::new();
        apply_to_global_range(&range, &mut |v| seen.push(v));
        assert_eq!(seen.len(), 112);
    }
}
