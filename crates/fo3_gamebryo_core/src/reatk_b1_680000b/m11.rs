//! m11: 身体部位の非表示化と描画制御。
use crate::reatk_b1_680000b::Log;

/// 子要素の種別（0069f160）。
pub enum ChildB {
    /// 通常子: フラグ bit0 を落とす。
    Plain,
    /// 特殊子: 内部形状のうちマテリアル有りのものへ 15×4 回の材質呼び出し。
    Special(Vec<bool>),
}

/// 0x0069f160 の入力。
#[derive(Default)]
pub struct HideIn {
    pub available: bool,
    pub mode: u32,
    pub body_present: bool,
    pub nodes: [bool; 12],
    pub children: Vec<ChildB>,
    pub parts: Vec<bool>,
}

/// 0x0069f160 の結果。
pub struct HideOut {
    pub named_clears: usize,
    pub child_clears: usize,
    pub material_calls: usize,
    pub part_clears: usize,
}

/// 0x0069f160: 利用不可かモード 14/15 なら何もしない。12の名前付きノードと
/// 通常子のフラグを落とし、特殊子は材質呼び出しを行い、モード0では部位一覧を処理する。
pub fn hide_body_parts_69f160(inp: &HideIn, _log: &mut Log) -> HideOut {
    let mut out = HideOut { named_clears: 0, child_clears: 0, material_calls: 0, part_clears: 0 };
    if !inp.available || inp.mode == 14 || inp.mode == 15 {
        return out;
    }
    if inp.body_present {
        for n in inp.nodes.iter() {
            if *n {
                out.named_clears += 1;
            }
        }
    }
    for child in inp.children.iter() {
        match child {
            ChildB::Plain => out.child_clears += 1,
            ChildB::Special(geoms) => {
                for g in geoms.iter() {
                    if *g {
                        out.material_calls += 15 * 4;
                    }
                }
            }
        }
    }
    if inp.mode == 0 {
        for p in inp.parts.iter() {
            if *p {
                out.part_clears += 1;
            }
        }
    }
    out
}

/// 0x0069fb30 の入力。
#[derive(Default)]
pub struct RenderCtlIn {
    pub actor_present: bool,
    pub byte129: bool,
    pub unk2b4: bool,
    pub arg1: bool,
    pub arg2: i32,
    pub mode: u32,
    pub available: bool,
    pub owner_present: bool,
    pub node_present: bool,
    pub node_culled: bool,
    pub part_for_mode: bool,
    pub selected_parts: Vec<bool>,
}

/// 0x0069fb30: 描画制御。前後で条件を満たせば非表示化／再表示を呼び、
/// モードと arg2 の組み合わせでノード描画と部位描画を行う。
pub fn render_control_69fb30(inp: &RenderCtlIn, log: &mut Log) {
    if !inp.actor_present {
        return;
    }
    let gate = ((inp.byte129 && !inp.unk2b4) || inp.arg1) && inp.arg2 != 1;
    if gate {
        log.push("call_69ecb0");
    }
    log.push("accum_set");
    log.push("accum_unk90_1");
    if inp.mode == 14 || inp.arg2 == 1 {
        if inp.available && (!inp.unk2b4 || inp.arg1) && inp.node_present && inp.owner_present {
            log.push("render_node");
        }
    }
    if inp.mode != 14 || inp.arg2 == 1 {
        let mut visible = false;
        if inp.node_present {
            visible = !inp.node_culled;
            log.push("cull_node");
        }
        log.push("render_object");
        if inp.available {
            if inp.part_for_mode {
                log.push("render_part");
            }
            for p in inp.selected_parts.iter() {
                if *p {
                    log.push("render_selected");
                }
            }
        }
        if inp.node_present && visible {
            log.push("restore_node");
        }
    }
    log.push("aef470");
    log.push("sp_clear");
    log.push("accum_unk90_0");
    if gate {
        log.push("call_69f160");
    }
}
