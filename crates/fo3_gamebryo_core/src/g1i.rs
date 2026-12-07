//! g1i: 00555db0 (equip all), 0054bfa0 (animation event dispatch).
use crate::common::*;

#[derive(Default, Clone)]
pub struct EquipItem {
    pub can_equip: bool,
    pub extra: bool,
    pub biped_covers2: bool,
    pub res_covers: bool,
}

#[derive(Default)]
pub struct EquipIn {
    pub a4: bool,
    pub a6: bool,
    /// Prior allowed state returned by the AllowChanges(false) seam when
    /// a6 == false (canon: the actual prior TLS allowed state); the closing
    /// AllowChanges call restores exactly this value.
    pub prior_allowed: bool,
    pub is_actor: bool,
    pub process: bool,
    pub items: Vec<Option<EquipItem>>,
    pub has_health: bool,
    pub weapon: Option<EquipItem>,
    pub weapon_is_current: bool,
}

pub fn equip_all(inp: &EquipIn) -> Trace {
    let mut t = Vec::new();
    let mut saved_old = true;
    if !inp.a6 {
        ev(&mut t, "allow:off".into());
        saved_old = inp.prior_allowed; // seam returns the actual prior state
    }
    if inp.is_actor {
        ev(&mut t, "actor:reset".into());
    }
    ev(&mut t, "inventory:prime".into());
    if inp.process {
        ev(&mut t, "process:clear-current".into());
    }
    let mut res_slot2 = false;
    for i in 0..20usize {
        let item = inp.items.get(i).and_then(|x| x.as_ref());
        if let Some(item) = item {
            let mut val = true;
            if !(res_slot2 && item.res_covers) && !item.can_equip {
                if i == 2 {
                    res_slot2 = true;
                    ev(&mut t, "res:set".into());
                } else if item.biped_covers2 {
                    val = false;
                }
                if val {
                    ev(&mut t, format!("equip:{}", i));
                }
            }
            ev(&mut t, format!("delete-item:{}", i));
        }
    }
    if inp.a4 && !inp.has_health {
        if let Some(w) = &inp.weapon {
            if !w.can_equip {
                ev(&mut t, "equip:weapon".into());
                if !w.extra {
                    ev(&mut t, "delete-item:weapon".into());
                }
            } else if inp.process && !inp.weapon_is_current {
                ev(&mut t, "process:set-armour".into());
            }
        }
    }
    if !inp.a6 {
        ev(&mut t, format!("allow:restore:{}", saved_old));
    }
    if inp.process {
        ev(&mut t, "process:refresh".into());
    }
    t
}

// ---------------- 0054bfa0 ----------------

#[derive(Clone)]
pub struct SoundIn {
    pub flags: u32,
    pub extra: u32,
    pub positional: bool,
}

#[derive(Clone)]
pub struct AnimEvent {
    pub time: f32,
    pub sound: Option<SoundIn>,
    pub type_: u32,
    pub param: f32,
    pub text_value: f32,
    pub resolved: Option<bool>,
    pub data_sound: bool,
}

#[derive(Default)]
pub struct AnimEvIn {
    pub start: f32,
    pub end: f32,
    pub events: Vec<AnimEvent>,
    pub actor_is_player: bool,
    pub player_blocked: bool,
    pub actor_is_actor: bool,
    pub actor_has_event_sound: bool,
    pub table_count: usize,
    pub global_volume: f32,
}

pub fn anim_events(inp: &AnimEvIn) -> Trace {
    let mut t = Vec::new();
    let wrap = inp.end < inp.start;
    for e in &inp.events {
        let time = e.time;
        let in_window = (wrap && (inp.start < time || inp.end >= time))
            || (inp.start < time && inp.end >= time);
        if !in_window {
            continue;
        }
        if let Some(s) = &e.sound {
            let looping = (s.flags >> 6) & 1 == 1;
            if s.extra != 0 || s.positional {
                let player_flag = if inp.actor_is_player && !inp.player_blocked {
                    0x40000
                } else {
                    0
                };
                let flags = (if inp.actor_is_player { 0x200000 } else { 0 })
                    | (if looping { 1 } else { 2 })
                    | player_flag
                    | s.extra
                    | 0x40000100;
                ev(&mut t, format!("play:{}", flags));
                ev(&mut t, format!("vol:{}", e.type_ as f32 / 255.0));
                ev(&mut t, format!("param:{}", e.param));
                ev(&mut t, format!("flag:{}", s.extra != 0));
            }
            continue;
        }
        match e.type_ {
            13 => ev(&mut t, "player:hit".into()),
            12 => {
                let value = if inp.table_count > 0 { e.text_value } else { 1.0 };
                ev(&mut t, format!("rumble:{}", value));
            }
            0..=3 => ev(&mut t, format!("fx:{}", e.type_)),
            4..=6 => {
                if inp.actor_is_actor && inp.actor_has_event_sound {
                    if let Some(positional) = e.resolved {
                        if positional {
                            let flags = (if inp.actor_is_player { 0x200000 } else { 0 }) | 0x40000102;
                            ev(&mut t, format!("play-resolved:{}", flags));
                            ev(&mut t, format!("vol:{}", inp.global_volume));
                        }
                    }
                }
            }
            9 | 10 => ev(&mut t, format!("fx:{}", e.type_)),
            16 => {
                if inp.actor_is_actor && e.data_sound {
                    let flags = (if inp.actor_is_player { 0x200000 } else { 0 }) | 0x40000102;
                    ev(&mut t, format!("play-attached:{}", flags));
                }
            }
            11 => {
                if inp.table_count > 0 && e.text_value > 0.0 {
                    ev(&mut t, format!("shockwave:{}", e.text_value));
                }
            }
            _ => {}
        }
    }
    t
}
