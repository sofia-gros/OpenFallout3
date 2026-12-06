//! 0x006b2f80: 対象ノードの表示位置決め。

/// 子階層をたどるための要約（GetAsNode の結果と子リスト先頭）。
#[derive(Clone, Debug, PartialEq)]
pub struct Descend {
    pub is_node: bool,
    pub child_count: usize,
    pub first_child: Option<Box<Descend>>,
    pub matches_global: bool,
}

/// ノードの要約。
#[derive(Clone, Debug, PartialEq)]
pub struct NodeView {
    pub world_translate: [f32; 3],
    pub rotate: [f32; 9],
    pub bound_center: Option<[f32; 3]>,
    pub descend: Option<Descend>,
}

/// 所有者の状態（プレイヤー参照時に取り込むフラグ）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AimState {
    pub flag29: u8,
}

/// 0x006b2f80: プレイヤー参照なら専用フラグを取り込んで子0番ノード、
/// そうでなければ参照のノードを取得し、先に確定処理を呼ぶ。
/// ノードがあれば位置を決める: 条件成立時は子階層3段目が大域位置と一致しない限り
/// ワールド位置を 64 下げ、種別 0x1c ではバウンド中心（z はノードの z）、
/// それ以外はワールド位置。対象があれば位置と回転を書き込む。
#[allow(clippy::too_many_arguments)]
pub fn aim_update(
    state: &mut AimState,
    is_player_ref: bool,
    player_flag5a8: u8,
    player_node: Option<NodeView>,
    ref_node: Option<NodeView>,
    slot100: bool,
    slot22c: bool,
    slot230: bool,
    base_form_type: Option<u8>,
    default_bound_center: [f32; 3],
    has_target: bool,
    mut ev: impl FnMut(String),
) -> Option<([f32; 3], [f32; 9])> {
    let node = if is_player_ref {
        state.flag29 = player_flag5a8;
        player_node
    } else {
        ref_node
    };
    ev("settle".to_string());
    let node = node?;
    let mut pos;
    if (slot100 && slot22c) || slot230 {
        let mut lower = true;
        if let Some(first) = &node.descend {
            if first.is_node && first.child_count > 0 {
                if let Some(child) = &first.first_child {
                    if child.is_node && child.child_count > 0 {
                        if let Some(grand) = &child.first_child {
                            if grand.is_node && grand.matches_global {
                                lower = false;
                            }
                        }
                    }
                }
            }
        }
        pos = node.world_translate;
        if lower {
            pos[2] -= 64.0;
        }
    } else if base_form_type == Some(0x1c) {
        let center = node.bound_center.unwrap_or(default_bound_center);
        pos = center;
        pos[2] = node.world_translate[2];
    } else {
        pos = node.world_translate;
    }
    if has_target {
        Some((pos, node.rotate))
    } else {
        None
    }
}
