//! B038 下書き: ライティングエフェクト適用の計算トレース移植。
//!
//! オペコード範囲による色設定経路の選択、種別ごとの定数パケット構築、
//! 一次／二次エントリの変換ループを扱う。色設定・水面ライティング・
//! 行列変換は名前つきシームとして明示する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// エフェクト適用の入出力状態。
#[derive(Clone, Debug, PartialEq)]
pub struct EffectState {
    /// 現在のパケット先頭。
    pub packet_head: Vec4,
    /// スケール対象ベクトル。
    pub scaled: Vec4,
    /// 種別カウンタ等の出力（c70 群）。
    pub out_c70: f32,
    /// 出力 c74。
    pub out_c74: f32,
    /// 出力 c78（詳細値）。
    pub out_c78: f32,
    /// 出力 c7c。
    pub out_c7c: f32,
    /// 大きい種別用の出力 c80。
    pub out_c80: Vec4,
    /// 値 20（種別コード）。
    pub value20: i32,
    /// エントリ群（位置＋不透明度）。
    pub entries: Vec<Vec4>,
}

/// エフェクトシーム群。
pub struct EffectSeams<'a> {
    /// 色設定シーム (index, color_index, amount)。
    pub set_light_color: &'a mut dyn FnMut(u32, u16, f32),
    /// 水面ライティングシーム。
    pub apply_water: &'a mut dyn FnMut(u32, u16, f32),
    /// 行列で点を変換するシーム。
    pub transform_point: &'a mut dyn FnMut([f32; 3]) -> [f32; 3],
    /// 正規化シーム。
    pub normalize: &'a mut dyn FnMut([f32; 3]) -> [f32; 3],
}

/// エフェクト適用本体。
///
/// - 特殊モード 15 では専用データの色をパケットへコピーして即リターン。
/// - オペコードが [0x1c4,0x1cb] の範囲なら全件色設定、それ以外は
///   先頭だけ水面ライティング＋残りを色設定。
/// - 種別で定数群を分岐構築し、一次エントリは否定位置の変換＋正規化、
///   二次エントリは原点加算＋変換＋スケール調整を行う。
#[allow(clippy::too_many_arguments)]
pub fn apply_effect(
    state: &mut EffectState,
    seams: &mut EffectSeams,
    mode: i32,
    special_color: Vec4,
    c3_const: f32,
    intensity: f32,
    opcode: u16,
    indices: &[u16],
    flag_scale: bool,
    source_flag400: bool,
    scale_factor: f32,
    flag_packet: bool,
    default_packet_head: Vec4,
    kind: u32,
    detail_value: f32,
    flag_c7c: bool,
    count_cap: u32,
    source_is_null: bool,
    adjust_scale: i32,
    size_scale: f32,
    origin: [f32; 3],
) {
    if mode == 15 {
        state.packet_head = special_color;
        return;
    }
    let count = indices.len() as u32;
    if (0x1c8..=0x1cb).contains(&opcode) || (0x1c4..=0x1c7).contains(&opcode) {
        (seams.set_light_color)(0, indices[0], intensity);
    } else {
        if count > 0 {
            (seams.apply_water)(0, indices[0], intensity);
        }
        for i in 1..count {
            (seams.set_light_color)(i, indices[i as usize], intensity);
        }
    }
    if flag_scale && source_flag400 {
        for c in state.scaled.iter_mut() {
            *c *= scale_factor;
        }
    }
    if flag_packet {
        state.scaled = default_packet_head;
    }
    if kind < 0x1bd {
        let cnt: u16 = if count > 0 {
            let mut vv = count;
            if count_cap < vv {
                vv = count_cap;
            }
            (vv - 1) as u16
        } else {
            0
        };
        state.out_c70 = 1.0;
        state.out_c74 = cnt as i32 as f32;
        state.out_c78 = detail_value;
        state.out_c7c = if flag_c7c { 0.0 } else { 1.0 };
        state.value20 = cnt as i32 + cnt as i32 + 3;
    } else if kind == 0x1c3 {
        if source_is_null {
            if mode == 10 {
                // 3 成分とも同一の専用定数を入れる。
                state.out_c80 = [c3_const, c3_const, c3_const, 1.0];
            } else {
                state.out_c80 = state.packet_head;
            }
        }
        state.value20 = 2;
    } else {
        state.value20 = 3;
        state.out_c70 = 0.0;
        state.out_c74 = if (0x1c4..=0x1c7).contains(&kind) { 1.0 } else { 0.0 };
    }
    let primary_count = state.out_c70 as i32;
    let secondary_count = state.out_c74 as i32;
    let mut offset = 0i32;
    if !(0x1c4..=0x1c7).contains(&kind) && primary_count > 0 {
        while offset < primary_count {
            let entry = state.entries[offset as usize];
            let neg = [-entry[0], -entry[1], -entry[2]];
            let transformed = (seams.transform_point)(neg);
            let normalized = (seams.normalize)(transformed);
            state.entries[offset as usize] = [normalized[0], normalized[1], normalized[2], entry[3]];
            offset += 1;
        }
    }
    for i in 0..secondary_count {
        let idx = (offset + i) as usize;
        let entry = state.entries[idx];
        let mut v = [entry[0] + origin[0], entry[1] + origin[1], entry[2] + origin[2]];
        v = (seams.transform_point)(v);
        let mut opacity = entry[3];
        if adjust_scale == 0 {
            if kind == 0x1c4 || kind == 0x1c5 {
                v = [v[0] * size_scale, v[1] * size_scale, v[2] * size_scale];
            } else {
                opacity /= size_scale;
            }
        }
        state.entries[idx] = [v[0], v[1], v[2], opacity];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_state() -> EffectState {
        EffectState {
            packet_head: [0.0; 4],
            scaled: [1.0; 4],
            out_c70: 0.0,
            out_c74: 0.0,
            out_c78: 0.0,
            out_c7c: 0.0,
            out_c80: [0.0; 4],
            value20: 0,
            entries: vec![[1.0, 2.0, 3.0, 0.5]],
        }
    }

    #[test]
    fn mode15_copies_and_returns() {
        let mut st = base_state();
        let mut seams = EffectSeams {
            set_light_color: &mut |_, _, _| panic!("must not be called"),
            apply_water: &mut |_, _, _| panic!("must not be called"),
            transform_point: &mut |p| p,
            normalize: &mut |p| p,
        };
        apply_effect(
            &mut st, &mut seams, 15, [9.0, 8.0, 7.0, 6.0], 0.0, 1.0, 0, &[0], false, false, 1.0,
            false, [0.0; 4], 0, 0.0, false, 0, false, 1, 1.0, [0.0; 3],
        );
        assert_eq!(st.packet_head, [9.0, 8.0, 7.0, 6.0]);
    }

    #[test]
    fn small_kind_sets_value20() {
        let mut st = base_state();
        let mut colors = Vec::new();
        let mut seams = EffectSeams {
            set_light_color: &mut |i, c, _| colors.push((i, c)),
            apply_water: &mut |_, _, _| panic!("opcode range must use color path"),
            transform_point: &mut |p| p,
            normalize: &mut |p| p,
        };
        apply_effect(
            &mut st, &mut seams, 0, [0.0; 4], 0.0, 2.0, 0x1c5, &[3], false, false, 1.0, false,
            [0.0; 4], 0x100, 4.5, false, 10, false, 1, 1.0, [0.0; 3],
        );
        assert_eq!(colors, vec![(0, 3)]);
        // count=1 なので cnt=0、value20 = 0+0+3。
        assert_eq!(st.value20, 3);
        assert_eq!(st.out_c78, 4.5);
    }
}
