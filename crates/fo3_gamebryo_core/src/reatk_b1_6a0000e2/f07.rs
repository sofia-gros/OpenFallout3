//! 0x006ab0c0: 投射物の着弾。対象が actor でブロック状態なら即 return。
//! プロセスのハンドルへ 0x4000 を立て、状態を 1 にし、node 方向へ発射処理、
//! 対象を発生源として記録（player かつ聞き取り不可なら記録しない）、
//! 制御へ距離を渡し、silent でなければ追跡発火とサウンドを行う。
//! 範囲値があれば範囲効果を生成する（silent でも行う）。

use crate::reatk_b1_6a0000e2::common::{f, v3};

#[derive(Clone, Copy, Debug)]
pub struct ImpactTarget {
    pub is_actor: bool,
    /// actor のブロック判定（原典の仮想呼び出し結果）。
    pub actor_blocks: bool,
    pub is_player: bool,
    /// player の聞き取り判定。
    pub player_can_hear: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct ImpactInput {
    pub target: Option<ImpactTarget>,
    pub process_present: bool,
    /// プロセスの filter 生値（0x4000 合成の出所）。
    pub process_flags: u32,
    pub process_flag8000: bool,
    pub node_present: bool,
    /// node の world 回転 × 大域上向きベクトルの結果（seam）。
    pub node_dir: [f32; 3],
    /// node の world 位置（距離計算用）。
    pub node_translate: [f32; 3],
    /// 対象 node があり背骨 node が見つかったか。
    pub target_node: bool,
    pub silent: bool,
    pub cell_id: i32,
    pub track_a: i32,
    pub self_pos: [f32; 3],
    /// 範囲種別値（0 でなければ範囲効果を生成）。
    pub area_value: i32,
    pub clip_present: bool,
    pub clip_path: i32,
}

pub fn impact(inp: &ImpactInput, pos: [f32; 3], index: i32, mut ev: impl FnMut(String)) {
    if let Some(t) = &inp.target {
        if t.is_actor && t.actor_blocks {
            return;
        }
    }
    ev("store_cc".to_string());
    if inp.process_present {
        if inp.process_flag8000 {
            ev("self:v196".to_string());
        }
        ev(format!("process:set_handle:{}", inp.process_flags | 0x4000));
    }
    ev("state:1".to_string());
    if inp.node_present {
        ev(format!("launch:{}:{}:{}", v3(pos), v3(inp.node_dir), index));
    }
    if let Some(t) = &inp.target {
        if !t.is_player || t.player_can_hear {
            ev("source:set".to_string());
            if inp.target_node {
                ev("spine:attach".to_string());
            }
        }
    }
    if inp.node_present {
        let d = [
            inp.node_translate[0] - pos[0],
            inp.node_translate[1] - pos[1],
            inp.node_translate[2] - pos[2],
        ];
        let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        ev(format!("ctrl:range:0.01:{}", f(dist)));
    }
    if !inp.silent {
        ev(format!("track:fire:{},{}:{}", inp.track_a, inp.cell_id, v3(inp.self_pos)));
    }
    ev("source:clear".to_string());
    if inp.area_value != 0 {
        ev(format!("area:spawn:{}", inp.area_value));
        ev("area:name".to_string());
    }
    if inp.clip_present && !inp.silent {
        ev(format!("sound:play:{}:258:{}", inp.clip_path, v3(inp.self_pos)));
        ev("sound:finish:0".to_string());
    }
}
