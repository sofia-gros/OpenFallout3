//! 照明プロパティの描画パスリスト構築・保存・アルファ適用の下書き。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 描画パスリストの 1 エントリ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassEntry {
    /// シェーダ番号。
    pub shader: u16,
    /// パスモード（初期 0、後段で決まる）。
    pub mode: u32,
}

/// 照明プロパティのモデル（パスリスト構築に必要な部分）。
#[derive(Debug, Clone)]
pub struct LightingProperty {
    /// フラグ配列（添字 0, 1 を使用）。
    pub flags: [u32; 2],
    /// シェーダ種別。
    pub shader_type: i32,
    /// バリアント値。
    pub variant: i32,
    /// テクスチャが設定されているか。
    pub has_texture: bool,
    /// 前回構築時の状態（キャッシュ判定用）。
    pub last_state: i32,
    /// 現在の不透明度（アルファ適用で更新される）。
    pub alpha_value: f32,
    /// 構築済みパスリスト。
    pub pass_list: Vec<PassEntry>,
}

/// ジオメトリ側の読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct GeometryView {
    /// アルファプロパティ値（無い場合は None）。
    pub alpha_property: Option<f32>,
    /// ジオメトリ状態フラグ（bit0 がアルファブレンド）。
    pub state_flags: u32,
    /// スキン用 RTTI と一致するか。
    pub is_skin: bool,
    /// 特殊ジオメトリか。
    pub special_geometry: bool,
    /// スキンモード（0 より大でスキンあり）。
    pub skin_mode: i32,
}

/// 描画パスリスト構築の結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildPassOutcome {
    /// 種別 7 のため構築せず終了。
    Rejected,
    /// 前回と同じ状態のため既存リストを再利用。
    Cached,
    /// 新規に構築した。
    Built,
}

/// 描画パスリストを構築する中核計算。
///
/// 手順は原典どおり: 状態 = (種別 << 8) | 状態引数。種別 7 は即終了。
/// プロパティがある場合は不透明度（アルファ値 × フェード、無ければ
/// フェードそのもの）をアルファ適用シームへ渡す。前回状態と一致
/// すれば既存リストを返す。一致しなければリセットシームを呼び、
/// リストを空にしてシェーダ番号を決定木で選び、1 件追加してから
/// パスモードを優先順位どおりに決め、状態を記録する。
#[allow(clippy::too_many_arguments)]
pub fn build_render_pass_list<SetAlpha, Reset, GetFlag>(
    property: &mut LightingProperty,
    geometry: Option<&GeometryView>,
    state: i32,
    kind: i32,
    renderer_mode: i32,
    fade_alpha: f32,
    mut set_alpha: SetAlpha,
    mut reset: Reset,
    get_flag: GetFlag,
) -> BuildPassOutcome
where
    SetAlpha: FnMut(f32),
    Reset: FnMut(),
    GetFlag: Fn(u32) -> bool,
{
    let full_state = (kind << 8) | state;
    if kind == 7 {
        return BuildPassOutcome::Rejected;
    }
    // プロパティはジオメトリに付随するものとして常に存在する前提。
    let alpha = match geometry.and_then(|g| g.alpha_property) {
        Some(a) => a * fade_alpha,
        None => fade_alpha,
    };
    set_alpha(alpha);
    property.alpha_value = alpha;
    if property.last_state == full_state {
        return BuildPassOutcome::Cached;
    }
    reset();
    property.pass_list.clear();
    let is_skin = geometry.map(|g| g.is_skin).unwrap_or(false);
    let special_geometry = geometry.map(|g| g.special_geometry).unwrap_or(false);
    let skin_mode = geometry.map(|g| g.skin_mode).unwrap_or(0);
    let mut special = false;
    let shader: u32 = if is_skin {
        if skin_mode > 0 {
            87
        } else {
            86
        }
    } else if special_geometry {
        if skin_mode > 0 {
            if get_flag(51) {
                85
            } else {
                83
            }
        } else if get_flag(51) {
            84
        } else {
            82
        }
    } else {
        let flag = (property.flags[1] & 0x20) > 0;
        if (property.flags[0] & 0x40) > 0 {
            special = true;
            if property.has_texture {
                if !get_flag(3) && !flag {
                    if get_flag(1) {
                        78
                    } else {
                        74
                    }
                } else if get_flag(1) {
                    80
                } else {
                    76
                }
            } else if flag {
                if get_flag(1) {
                    79
                } else {
                    75
                }
            } else if get_flag(1) {
                81
            } else {
                77
            }
        } else if property.has_texture {
            if !get_flag(3) && !flag {
                if get_flag(1) {
                    70
                } else {
                    66
                }
            } else if get_flag(1) {
                72
            } else {
                68
            }
        } else if flag {
            if get_flag(1) {
                71
            } else {
                67
            }
        } else if get_flag(1) {
            73
        } else {
            69
        }
    };
    property.pass_list.push(PassEntry {
        shader: shader as u16,
        mode: 0,
    });
    let alpha_blend = geometry.map(|g| (g.state_flags & 1) != 0).unwrap_or(false);
    let mode: u32 = if !alpha_blend
        && (renderer_mode == 2 || (property.flags[1] & 4) > 0 || get_flag(33))
    {
        10
    } else if (property.flags[0] & 0x0400_0000) > 0 {
        4
    } else if (property.flags[0] & 0x0800_0000) > 0 {
        5
    } else if property.shader_type == 16 && property.variant == 8 {
        3
    } else if property.alpha_value < 1.0 || alpha_blend || special_geometry || special {
        1
    } else {
        0
    };
    if let Some(entry) = property.pass_list.last_mut() {
        entry.mode = mode;
    }
    property.last_state = full_state;
    BuildPassOutcome::Built
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_list_shader_tree_and_cache() {
        let mut prop = LightingProperty {
            flags: [0, 0],
            shader_type: 0,
            variant: 0,
            has_texture: true,
            last_state: -1,
            alpha_value: 1.0,
            pass_list: Vec::new(),
        };
        let geom = GeometryView {
            alpha_property: None,
            state_flags: 0,
            is_skin: false,
            special_geometry: false,
            skin_mode: 0,
        };
        let out = build_render_pass_list(
            &mut prop,
            Some(&geom),
            3,
            2,
            0,
            1.0,
            |_| {},
            || {},
            |_| false,
        );
        assert_eq!(out, BuildPassOutcome::Built);
        // テクスチャあり・フラグなし・GetFlag(1)=false → 66。
        assert_eq!(prop.pass_list[0].shader, 66);
        assert_eq!(prop.last_state, (2 << 8) | 3);
        // 同じ状態ならキャッシュ。
        let out2 = build_render_pass_list(
            &mut prop,
            Some(&geom),
            3,
            2,
            0,
            1.0,
            |_| {},
            || {},
            |_| false,
        );
        assert_eq!(out2, BuildPassOutcome::Cached);
        // 種別 7 は即終了。
        let out3 = build_render_pass_list(
            &mut prop,
            Some(&geom),
            0,
            7,
            0,
            1.0,
            |_| {},
            || {},
            |_| false,
        );
        assert_eq!(out3, BuildPassOutcome::Rejected);
    }

    #[test]
    fn pass_list_mode_priority() {
        let mut prop = LightingProperty {
            flags: [0x0400_0000, 0],
            shader_type: 0,
            variant: 0,
            has_texture: false,
            last_state: -1,
            alpha_value: 1.0,
            pass_list: Vec::new(),
        };
        let geom = GeometryView {
            alpha_property: Some(1.0),
            state_flags: 1, // アルファブレンドあり
            is_skin: false,
            special_geometry: false,
            skin_mode: 0,
        };
        build_render_pass_list(
            &mut prop,
            Some(&geom),
            0,
            1,
            2,
            1.0,
            |_| {},
            || {},
            |_| false,
        );
        // アルファブレンドありでは mode 10 にならず、フラグで 4。
        assert_eq!(prop.pass_list[0].mode, 4);
    }
}
