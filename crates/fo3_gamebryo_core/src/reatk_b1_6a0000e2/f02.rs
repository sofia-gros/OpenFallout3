//! 0x006b4390: shooter の actor が player 以外、または効果が無ければ即 return。
//! player 位置（目線高さ加算）から自位置へレイを飛ばし、全ヒットを順に走査して
//! 「player でも自分でもなく、死んでおらず、form を持つ」最初の actor に命中処理。

use crate::reatk_b1_6a0000e2::common::v3;

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    /// ヒット root から object が引けたか。
    pub has_object: bool,
    /// owner 経由の form（無ければ None）。
    pub form: Option<i32>,
    /// object から解決した actor（未解決は None; 原典では null 解参照になり得る。MAPPING 参照）。
    pub actor: Option<i32>,
    pub actor_dead: bool,
    /// レイ上の割合。
    pub fraction: f32,
}

#[derive(Clone, Debug)]
pub struct RayInput {
    /// shooter の actor（shooter 自体が無ければ None）。
    pub shooter_actor: Option<i32>,
    pub has_effect: bool,
    pub my_pos: [f32; 3],
    pub player_pos: [f32; 3],
    /// player の目線高さ（生値）と目線スケール。
    pub player_eye_height: f32,
    pub player_eye_scale: f32,
    /// owner の有無（filter の出所が変わる）。
    pub has_owner: bool,
    /// player の cell に world がありレイが飛ばせるか。
    pub cell_has_world: bool,
    pub hits: Vec<RayHit>,
    pub player_id: i32,
    pub self_id: i32,
}

pub fn raycast_on_hit(inp: &RayInput, mut ev: impl FnMut(String)) {
    if let Some(shooter_actor) = inp.shooter_actor {
        if shooter_actor != inp.player_id {
            return;
        }
    }
    if !inp.has_effect {
        return;
    }
    let mut player_pos = inp.player_pos;
    player_pos[2] += inp.player_eye_height * inp.player_eye_scale;
    let dir = [
        inp.my_pos[0] - player_pos[0],
        inp.my_pos[1] - player_pos[1],
        inp.my_pos[2] - player_pos[2],
    ];
    ev(if inp.has_owner { "filter:owner".to_string() } else { "filter:player".to_string() });
    ev(format!("pick:from:{}", v3(player_pos)));
    let to = [
        player_pos[0] + dir[0],
        player_pos[1] + dir[1],
        player_pos[2] + dir[2],
    ];
    ev(format!("pick:to:{}", v3(to)));
    if inp.cell_has_world {
        ev("cast".to_string());
        for hit in &inp.hits {
            if !hit.has_object {
                continue;
            }
            let actor = match hit.actor {
                Some(a) => a,
                None => continue,
            };
            if actor != inp.player_id && actor != inp.self_id && !hit.actor_dead {
                if let Some(form) = hit.form {
                    let pos = [
                        player_pos[0] + dir[0] * hit.fraction,
                        player_pos[1] + dir[1] * hit.fraction,
                        player_pos[2] + dir[2] * hit.fraction,
                    ];
                    ev(format!("hit:{}:{}:{}", v3(pos), form, actor));
                    break;
                }
            }
        }
    }
}
