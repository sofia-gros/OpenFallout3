//! 所有・再表示系の下書き群 (続き)。
use super::Log;

pub struct ActorIn {
    pub base_id: u32,
    pub form_type: u8,
    pub in_faction: bool,
}

pub struct Own {
    pub owner: Option<u32>,
    pub actor: Option<ActorIn>,
    /// owner が種別 8 のときの flag9。それ以外は None。
    pub owner_type8_flag9: Option<bool>,
    pub global_value: Option<f32>,
    pub use_faction: bool,
}

/// 0x004f3990: 所有判定。所有者がなければ true。
/// 所有者と行為者があり base が所有者と違えば、派閥経由か大域値で決まる。
pub fn is_owned(o: &Own) -> bool {
    let mut result = false;
    if let Some(owner) = o.owner {
        if let Some(actor) = &o.actor {
            if owner != actor.base_id {
                let faction_flag9 = o.owner_type8_flag9;
                let mut use_faction = o.use_faction;
                if let Some(f9) = faction_flag9 {
                    if f9 {
                        use_faction = true;
                    }
                }
                if faction_flag9.is_none() || !use_faction {
                    // 原典ではこの分岐は result を false のままにする
                    // (大域が無いか値 0 のとき明示的に false、それ以外でも代入なし)。
                    let _ = o.global_value;
                } else if (42..=43).contains(&actor.form_type) && actor.in_faction {
                    result = true;
                }
            } else {
                result = true;
            }
        }
    } else {
        result = true;
    }
    result
}

pub struct R41 {
    pub global_present: bool,
    pub tls1: bool,
    pub tls2: bool,
    pub tls3: bool,
    pub x: i32,
    pub has3d: bool,
    pub extra_present: bool,
}

/// 0x004f41c0: 再表示シーケンス。TLS ビットは読むたびに seam 値を使う。
pub fn refresh_ref(r: R41, log: &mut Log) {
    if !r.global_present || !r.tls1 {
        log.push("pre_call");
    }
    log.push("refresh_call");
    let e = r.has3d && r.extra_present;
    if e {
        log.push("get_extra");
        log.push("remove_extra0");
    }
    log.push("mode_call");
    if r.tls2 {
        log.push("extra_modeb90");
    } else {
        log.push("extra_mode250");
    }
    if e {
        log.push("readd_extra");
    }
    if r.x != 0 {
        log.push("apply_x");
    }
    if !r.tls3 {
        log.push("set3d");
    }
    if e {
        log.push("remove_extra1");
    }
}
