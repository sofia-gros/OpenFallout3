//! 0x006b99a0: メイン効果の適用。制御対象が無ければ解除(1)。
//! 対象 actor が居て検査を通れば、姿勢・顔・制御値の設定、移動量の適用、
//! フラグオブジェクト生成（0x1b バイト、ビット 0x1006、値 0x19）を行い、
//! 最後に所持 node から記録を取り出して自フィールドへ保持する。
//! actor が無い／検査不合格なら解除(0)。

use crate::reatk_b1_6a0000e2::common::f;

#[derive(Clone, Copy, Debug)]
pub struct ApplyActor {
    /// 対象検査（原典の仮想呼び出し結果）。
    pub checks_pass: bool,
    pub has_f8: bool,
    /// サブオブジェクトの状態値（0 のときだけ有効化する）。
    pub sub_flag: i32,
    pub node_present: bool,
    /// 名前検索で所持物が見つかったか。
    pub held_found: bool,
    /// 所持物から記録が引けたか。
    pub record_present: bool,
    /// 移動量計算の2値（差は f64 で計算して f32 化する）。
    pub vf00: f32,
    pub vf0c: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ApplyInput {
    pub has_ctrl: bool,
    pub actor: Option<ApplyActor>,
    /// 制御対象の値（actor へ書き戻す）。
    pub ctrl_value: i32,
}

pub fn apply_effect(inp: &ApplyInput, mut ev: impl FnMut(String)) {
    if !inp.has_ctrl {
        ev("dispel:1".to_string());
        return;
    }
    let a = match &inp.actor {
        Some(a) if a.checks_pass => a,
        _ => {
            ev("dispel:0".to_string());
            return;
        }
    };
    ev("actor:clear_d4:0".to_string());
    ev("actor:posture:4".to_string());
    if a.has_f8 {
        ev("actor:clear428:0".to_string());
    }
    if a.sub_flag == 0 {
        ev("sub:enable:1".to_string());
    }
    ev("actor:face:1".to_string());
    ev(format!("actor:set_ctrl:{}", inp.ctrl_value));
    if a.node_present {
        ev("node:adjust".to_string());
    }
    ev("actor:activate".to_string());
    ev("sub:disable:0".to_string());
    ev("actor:reset_fe:0".to_string());
    let delta = ((a.vf00 as f64) - (a.vf0c as f64)) as f32;
    ev(format!("actor:move:16:{}:0", f(delta)));
    if a.node_present {
        ev("actor:posture_reset".to_string());
        ev("actor:attach_node".to_string());
    }
    ev("flag:create:27".to_string());
    ev("flag:init:27".to_string());
    ev("flag:set_bits:0x1006".to_string());
    ev("flag:set_18:25".to_string());
    ev("actor:add_flag".to_string());
    if a.node_present {
        ev("held:update:1,1,0,1".to_string());
        if a.held_found {
            ev("held:lookup_name".to_string());
            if a.record_present {
                ev("rec:assign".to_string());
                ev("rec:set_dc:6".to_string());
                ev("rec:read_pos".to_string());
                ev("rec:read_rot".to_string());
            }
        }
    }
}
