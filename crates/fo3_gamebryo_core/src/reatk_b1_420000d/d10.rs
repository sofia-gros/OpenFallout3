//! d10: セルへの参照装着の下書き。
//! 根拠: 原典本体 0x004348e0 の計算トレース。

/// 参照モデル。
pub struct RefAttach {
    pub id: u32,
    /// 基底フォーム種別。
    pub base_ty: u8,
    /// 基底フラグ (+0x48) のビット 30。
    pub base_bit30: bool,
    /// 参照フラグ。
    pub flags: u32,
    /// 読み込み済み判定の結果。
    pub is_loaded: bool,
    /// 移動判定の結果。
    pub is_moving: bool,
    /// バイト (+0x0b)。
    pub byte_b: u8,
    /// 3D 保持判定の結果。
    pub has_3d: bool,
    /// 照会 (2) の結果。
    pub query2: bool,
    /// 仮想スロット 0x100 の結果。
    pub v100: bool,
    /// スケール引きの結果。
    pub scale: f32,
    /// フィールド (+0x0c)。
    pub field0c: u32,
}

/// 対象オブジェクトモデル。
#[derive(Clone, Copy)]
pub struct ObjInfo {
    pub node: Option<u32>,
}

/// 木情報モデル。
pub struct TreeInfo {
    pub lo: f32,
    pub hi: f32,
    pub scale: f64,
}

/// セルモデル。
pub struct CellAttach {
    /// 状態 (+0x26)。
    pub state: u8,
    /// カウンタ (+0xaa)。
    pub count: u32,
}

/// 0x004348e0 のシーム。
pub struct AttachSeams {
    /// 仮想スロット 0x224 の結果。
    pub v224: Box<dyn FnMut(u32) -> bool>,
    /// 仮想スロット 0x220 の結果。
    pub v220: Box<dyn FnMut(u32) -> bool>,
    /// ノード代替取得シーム。
    pub node_fallback: Box<dyn FnMut(u32) -> u32>,
    /// ノード所有者引きシーム。
    pub node_owner: Box<dyn FnMut(u32) -> Option<u32>>,
    /// 木キャストシーム。
    pub tree_cast: Box<dyn FnMut(u32) -> Option<TreeInfo>>,
    /// 大域関数の有無。
    pub global_fn_present: bool,
    /// プレイヤー参照かどうか。
    pub is_player: bool,
}

/// 0x004348e0: 参照をセルへ装着する。
#[allow(clippy::too_many_arguments)]
pub fn attach_ref_to_cell(
    events: &mut Vec<String>,
    seams: &mut AttachSeams,
    refr: Option<&RefAttach>,
    cell: &mut CellAttach,
    obj: Option<ObjInfo>,
    skip: bool,
    settings_bit1: bool,
) {
    let refr = match refr {
        Some(r) => r,
        None => return,
    };
    if (seams.v224)(refr.id) {
        events.push("v308".to_string());
        return;
    }
    if (seams.v220)(refr.id) {
        events.push("v304".to_string());
        return;
    }
    events.push("clear_ref".to_string());
    let ty = refr.base_ty;
    if (refr.flags >> 5) & 1 != 0 {
        return;
    }
    if (refr.flags >> 11) & 1 != 0 {
        return;
    }
    if !skip {
        events.push("prepare_ref".to_string());
    }
    let node: u32 = match obj {
        Some(o) => match o.node {
            Some(n) => {
                if !refr.is_loaded {
                    events.push(format!("attach_node:{n}"));
                }
                n
            }
            None => (seams.node_fallback)(refr.id),
        },
        None => (seams.node_fallback)(refr.id),
    };
    if obj.is_some() {
        events.push("obj_done".to_string());
    }
    if node != 0 {
        if ty == 0x2c || ty == 0x2d {
            if let Some(_owner) = (seams.node_owner)(node) {
                events.push(format!("owner_attach:{node}"));
            }
        } else {
            events.push("cell_node".to_string());
            events.push(format!("scene_add:{node}"));
            if refr.v100 {
                events.push(format!("scene_add2:{node}"));
            }
            if refr.is_moving {
                cell.count += 1;
            }
            if !(ty == 0x23 && refr.base_bit30) {
                events.push("cell_attach".to_string());
                events.push("ref_ready".to_string());
            }
            if refr.byte_b & 1 != 0 && refr.has_3d {
                events.push(format!("effect_a:{node}"));
            } else if refr.query2 && (cell.state == 6 || cell.state == 5) {
                events.push(format!("effect_b:{node}"));
            }
            if refr.v100 {
                events.push("ref_post".to_string());
            }
            if ty == 0x1e {
                events.push("base_activate".to_string());
            } else {
                events.push(format!("scene_place:{node}"));
            }
        }
    }
    events.push("ref_done".to_string());
    if !settings_bit1 {
        events.push("anim_a".to_string());
        events.push("anim_b:4096".to_string());
    }
    if ty == 0x25 {
        if let Some(tree) = (seams.tree_cast)(refr.id) {
            if seams.global_fn_present && tree.lo > 200.0 && tree.hi > 200.0 {
                let size = (refr.scale as f64 * tree.scale) as u32;
                events.push(format!("cell_height:{size}"));
            }
        }
    }
    if refr.v100 {
        events.push("ref_final".to_string());
        if !seams.is_player {
            events.push(format!("sound:{}:{}", refr.is_loaded, refr.field0c));
        }
    }
}

#[cfg(test)]
#[path = "d10_tests.rs"]
mod tests;
