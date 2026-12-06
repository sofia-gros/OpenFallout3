//! 0x006a3250: 物理接触イベントのリスナ。collidable A から projectile を引き、
//! 無ければ保持中の projectile を使う。不活性なら即 return。
//! phantom entry がある場合は、相手が actor でない／状態0／プロセス状態が
//! 0 でも 6 でもない／生死状態 4・9 のいずれかで return。
//! player 本人ヒットと状態アクティブも return。デバッグ大域が有効なら
//! 線とマーカーを描き、最後に命中処理を呼ぶ。

use crate::reatk_b1_6a0000e2::common::v3;

#[derive(Clone, Copy, Debug)]
pub struct ListenerHit {
    pub is_actor: bool,
    /// 状態0 判定。
    pub in_state0: bool,
    /// プロセス状態（プロセス／状態オブジェクトが無ければ None = 0 扱いで通過）。
    pub process_state: Option<i32>,
    pub life_state: i32,
    /// player の参照と同一か。
    pub is_player_ref: bool,
    pub state_active: bool,
    /// phantom entry の有無（ガード群の発動条件）。
    pub has_phantom_entry: bool,
    /// 剛体 user data（命中処理の第2引数）。
    pub user_data: Option<i32>,
}

#[derive(Clone, Copy, Debug)]
pub struct ListenerInput {
    /// collidable A から解決した projectile（無ければ None）。
    pub proj_from_a: Option<i32>,
    /// 保持中の projectile（フォールバック）。
    pub stored_proj: Option<i32>,
    pub proj_active: bool,
    /// collidable B から解決した被弾参照（無ければ None）。
    pub hit: Option<ListenerHit>,
    /// デバッグ描画大域（seam）。
    pub debug_enabled: bool,
    pub debug_node_a: bool,
    pub debug_node_b: bool,
    /// 接触点（変換済み）。
    pub pos: [f32; 3],
    /// caster の効果（caster が居れば取得する）。
    pub caster_effect: Option<i32>,
}

pub fn on_contact(inp: &ListenerInput, mut ev: impl FnMut(String)) {
    let _projectile = inp.proj_from_a.or(inp.stored_proj);
    if !inp.proj_active {
        return;
    }
    if let Some(h) = &inp.hit {
        if h.has_phantom_entry {
            if !h.is_actor {
                return;
            }
            if h.in_state0 {
                return;
            }
            if let Some(state) = h.process_state {
                if state != 0 && state != 6 {
                    return;
                }
            }
            if h.life_state == 4 || h.life_state == 9 {
                return;
            }
        }
        if h.is_player_ref {
            return;
        }
        if h.is_actor && h.state_active {
            return;
        }
    }
    if inp.debug_enabled {
        if inp.debug_node_a {
            ev("debug:line_a".to_string());
        }
        if inp.debug_node_b {
            ev("debug:line_b".to_string());
        }
    }
    if inp.debug_enabled {
        ev(format!("debug:marker:{}", v3(inp.pos)));
    }
    if inp.caster_effect.is_some() {
        ev("caster:effect".to_string());
    }
    let user = inp
        .hit
        .and_then(|h| h.user_data)
        .map(|u| u.to_string())
        .unwrap_or_else(|| "null".to_string());
    ev(format!("projectile:hit:{}:{}", v3(inp.pos), user));
}
