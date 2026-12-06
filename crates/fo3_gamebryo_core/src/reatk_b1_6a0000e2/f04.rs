//! 0x006b9320: 浮揚効果の状態機械（状態 0/10/20/30/40/50）。
//! caster が無ければ解除(true)。対象が死にかけなら解除(false) して return。
//! 状態10は時間で補間しながら body を caster 方向へ向けつつ持ち上げる。
//! 状態遷移は「遷移しても同回の現状態ブロックは最後まで実行される」原典の形を保つ。

use crate::reatk_b1_6a0000e2::common::f;

/// 補間係数の seam: 原典ヘルパの意味論（上限で止めるクランプ）は未同定のため
/// named seam とし、モデルは [0, max] へのクランプとする。MAPPING 参照。
pub fn seam_lerp_factor(max: f32, raw: f32) -> f32 {
    if raw > max {
        max
    } else if raw < 0.0 {
        0.0
    } else {
        raw
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LiftInput {
    pub has_target_link: bool,
    pub target: Option<i32>,
    pub has_caster_link: bool,
    pub caster: Option<i32>,
    pub has_body: bool,
    pub target_dying: bool,
    pub state: i32,
    pub state_time: f32,
    pub elapsed: f32,
    /// 対象プロセスの既設定フラグ（真なら設定呼び出しを省く）。
    pub process_flag28: bool,
    /// 経過秒（body 移動の速度逆数に使う）。
    pub seconds: f32,
    pub body_pos: [f32; 3],
    pub caster_pos: [f32; 3],
    /// 持ち上げ基点（自位置）。
    pub anchor_pos: [f32; 3],
    /// caster 側キー値（対象へ書き戻す）。
    pub caster_key: i32,
    pub has_anim: bool,
    pub has_node: bool,
    pub is_npc: bool,
    pub has_facegen: bool,
    /// 大域の奥行き値（回転行列の第3引数、seam）。
    pub global_depth: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct LiftOutcome {
    pub state: i32,
    pub state_time: f32,
}

pub fn lift_update(inp: &LiftInput, mut ev: impl FnMut(String)) -> LiftOutcome {
    let mut out = LiftOutcome { state: inp.state, state_time: inp.state_time };
    let target = if inp.has_target_link { inp.target } else { None };
    let caster = if inp.has_caster_link { inp.caster } else { None };
    if caster.is_none() {
        ev("dispel:true".to_string());
        return out;
    }
    if inp.has_body && target.is_some() {
        if inp.target_dying {
            ev("dispel:false".to_string());
            return out;
        }
        if out.state == 0 {
            out.state_time = 0.0;
            out.state = 10;
        }
        if out.state == 10 {
            if !inp.process_flag28 {
                ev("process:set_flag:true".to_string());
            }
            if inp.elapsed - out.state_time > 5.0 {
                out.state = 20;
            }
            let lerp = seam_lerp_factor(1.0, (inp.elapsed - out.state_time) / 4.0);
            // 向き: caster 方向（z を 0 に潰す）の -atan2(y, x)。
            let dir = [
                inp.caster_pos[0] - inp.body_pos[0],
                inp.caster_pos[1] - inp.body_pos[1],
            ];
            let fx = -(dir[1]).atan2(dir[0]);
            let _ = inp.global_depth;
            let _ = inp.seconds;
            let _ = inp.anchor_pos;
            ev(format!("body:move:lerp={}:fx={}", f(lerp), f(fx)));
            ev(format!("target:set_key:{}", inp.caster_key));
        } else if out.state == 20 {
            if inp.has_node && inp.has_anim {
                out.state = 30;
                ev("target:anim_on".to_string());
                ev("anim:reset:0,0,-1,-1".to_string());
                ev("node:fade:0".to_string());
                if !inp.process_flag28 {
                    ev("process:set_flag:false".to_string());
                }
                ev("extras:clear:0".to_string());
                out.state_time = inp.elapsed;
            }
        } else if out.state == 30 {
            if inp.elapsed - out.state_time > 2.0 {
                out.state_time = inp.elapsed;
                out.state = 40;
                if inp.has_node {
                    ev("node:flags:6,1,0,1".to_string());
                }
                if inp.is_npc {
                    ev("npc:apply_race".to_string());
                }
                if inp.has_facegen {
                    ev("facegen:off".to_string());
                }
            }
        } else if out.state == 40 {
            if inp.elapsed - out.state_time > 1.0 {
                out.state = 50;
                ev("target:posture:4".to_string());
                ev("target:face_off".to_string());
                ev("spell:apply_a".to_string());
            }
        } else if out.state == 50 {
            ev("process:clear_flag".to_string());
            ev("spell:apply_b".to_string());
        }
    }
    out
}
