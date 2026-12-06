//! 0x006a95d0: 投射物の発射処理。busy なら即 return。scale は
//! 「素値 × 大域係数」を大域上限／下限でクランプして保持する。
//! node へ発射し、skip でなければ位置保存・名前付き node のスケール設定・
//! 追跡発火・サウンドを行う。actor 段は skip で丸ごと落ちる。
//! 制御シーケンス段は skip に影響されない。

use crate::reatk_b1_6a0000e2::common::{f, v3};

#[derive(Clone, Copy, Debug)]
pub struct LaunchInput {
    pub busy: bool,
    /// スケール素値と大域係数・上限・下限（いずれも seam）。
    pub base_value: f32,
    pub factor: f32,
    pub cap: f32,
    pub floor: f32,
    pub pos: [f32; 3],
    pub arg: i32,
    pub has_node: bool,
    /// node の方向ベクトル（発射方向の素）。
    pub node_dir: [f32; 3],
    /// 方向への大域倍率（seam）。
    pub dir_factor: f32,
    pub skip: bool,
    pub named_node: bool,
    pub timer_ready: bool,
    pub actor_present: bool,
    /// actor の filter 生値（0x8000 判定と 0x4000 合成の出所）。
    pub actor_flags: u32,
    pub holder_present: bool,
    pub holder_info: bool,
    pub v3c: i32,
    pub v90: i32,
    pub self_pos: [f32; 3],
    pub ctrl_present: bool,
    pub ctrl_kind_match: bool,
    pub seq_present: bool,
    pub side_node: bool,
    /// シーケンスのスケール引数（seam 変換の結果値）。
    pub seq_scale: f32,
    pub sound_present: bool,
    pub sound_id: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LaunchOutcome {
    pub scale: f32,
    pub state_a4: i32,
}

pub fn launch(inp: &LaunchInput, mut ev: impl FnMut(String)) -> LaunchOutcome {
    let mut out = LaunchOutcome::default();
    if inp.busy {
        return out;
    }
    let mut scale = inp.base_value * inp.factor;
    if scale > inp.cap {
        scale = inp.cap;
    } else if scale < inp.floor {
        scale = inp.floor;
    }
    out.scale = scale;
    ev("adjust_pos".to_string());
    if inp.has_node {
        let dir = [
            inp.node_dir[0] * inp.dir_factor,
            inp.node_dir[1] * inp.dir_factor,
            inp.node_dir[2] * inp.dir_factor,
        ];
        ev(format!("launch:{}:{}:{}", v3(inp.pos), v3(dir), inp.arg));
        if !inp.skip {
            ev("node:store_pos".to_string());
            if inp.named_node {
                ev(format!("named:set_scale:{}", f(scale.abs())));
            }
        }
    }
    if inp.timer_ready {
        ev("timer:reset".to_string());
    }
    if inp.actor_present && !inp.skip {
        if inp.actor_flags & 0x8000 != 0 {
            ev("self:flag310".to_string());
        }
        let flags = inp.actor_flags | 0x4000;
        if inp.holder_present {
            if inp.holder_info {
                ev(format!("info:set_flags:{flags}"));
            }
            ev("holder:notify".to_string());
        }
    }
    out.state_a4 = 2;
    if !inp.skip {
        ev(format!("track:fire:{},{}:{}", inp.v90, inp.v3c, v3(inp.self_pos)));
    }
    if inp.has_node && inp.ctrl_present && inp.ctrl_kind_match && inp.seq_present {
        ev("ctrl:reset_time:0".to_string());
        ev("seq:start:0,0,1,0,0,0".to_string());
        ev("ctrl:flag8".to_string());
        ev("seq:set_time:min".to_string());
        if inp.side_node {
            ev(format!("side:update:0,{}", f(inp.seq_scale)));
        }
    }
    if inp.sound_present && !inp.skip {
        ev(format!("sound:play:{}:258:{}", inp.sound_id, v3(inp.self_pos)));
        ev("sound:finish:0".to_string());
    }
    out
}
