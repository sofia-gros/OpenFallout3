//! 006c2180: per-frame radio conversation/sound tick for one radio state.
use crate::Rec;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Default)]
pub struct Sound { pub present: bool, pub duration: i32 }
#[derive(Clone, Copy)]
pub struct RefInfo {
    pub world: Option<u32>, pub cell: u32, pub pos: V3,
    pub is_actor_ref: bool, pub base_cmp: u32, pub is_npc: bool,
}
#[derive(Clone)]
pub struct Item { pub active: bool, pub snd4: Sound, pub snd10: Sound, pub ref_: Option<RefInfo>, pub b1d: bool, pub node_flag: bool }
#[derive(Clone, Copy, Default)]
pub struct ActorInfo {
    pub has_inner: bool, pub has_fa0: bool, pub endable: bool,
    pub name: Option<&'static str>, pub name2: Option<&'static str>,
    pub sound_file: Option<&'static str>, pub base_id: u32, pub base_dead: bool,
}
pub struct Radio {
    pub disabled: bool, pub global_bits: u32, pub is_current: bool, pub global_off: bool,
    pub duration: i32, pub start: u32, pub conv_actor: Option<ActorInfo>, pub conv_present: bool,
    pub flag1: bool, pub flag20: bool, pub flag80: bool, pub list_flag: bool,
    pub items: Vec<Item>, pub current_global_flag8: bool, pub global_snd_b0: Option<i32>,
    pub signal_target: u8,
}
pub trait Seam2180 {
    fn now(&mut self, rec: &mut Rec) -> u32;
    fn light_pos(&mut self, rec: &mut Rec) -> V3;
    fn conv_sound_duration(&mut self, rec: &mut Rec) -> u32;
    fn get_signal(&mut self, rec: &mut Rec) -> u8;
    fn clamp_fn(&mut self, rec: &mut Rec, x: f64, y: f32) -> f32;
    fn player_world(&mut self, rec: &mut Rec) -> Option<u32>;
    fn player_cell(&mut self, rec: &mut Rec) -> (u32, bool);
    fn global_bound_field(&mut self, rec: &mut Rec) -> Option<f32>;
    fn npc_setting(&mut self, rec: &mut Rec) -> f32;
    fn range_settings(&mut self, rec: &mut Rec) -> (f32, f32);
    fn conv_end_check(&mut self, rec: &mut Rec) -> bool;
}

fn stop_reset(rec: &mut Rec, who: &str, i: usize) {
    rec.push(format!("{}_stop({})", who, i));
    rec.push(format!("{}_reset({})", who, i));
}

#[allow(clippy::too_many_arguments)]
fn segment_a<S: Seam2180>(s: &mut S, rec: &mut Rec, radio: &mut Radio, extras: u8) {
    // actor-end segment shared by the expiry branch and the flag20 restart branch
    if let Some(a) = radio.conv_actor {
        if a.base_id != 0 && !a.base_dead { rec.push("actor_end_base".into()); }
    }
    rec.push("conv_actor_end".into());
    let now = s.now(rec);
    radio.start = now + 50;
    radio.duration = 0;
    if radio.list_flag && !radio.is_current { rec.push("set_flag100(1)".into()); }
    for i in 0..radio.items.len() {
        if radio.items[i].node_flag { break; }
        stop_reset(rec, "snd4", i);
    }
    if radio.is_current {
        stop_reset(rec, "global_snd_b0", 0);
        if extras == 1 {
            rec.push("radio_beb00".into());
            rec.push("radio_becf0(9,0,0)".into());
            rec.push("global_current=0".into());
        }
    }
}

// 0x006c2180
pub fn radio_tick<S: Seam2180>(s: &mut S, rec: &mut Rec, radio: &mut Radio) {
    let mut a_state = false;
    let disabled = radio.disabled;
    let tag = radio.global_bits & 1 != 0;
    let val = (radio.global_bits >> 1) & 1 != 0;
    let is_current = radio.is_current;
    let light = s.light_pos(rec);
    rec.push("lock".into());
    if radio.global_off { return; } // canon returns WITHOUT unlocking here
    if !is_current && radio.items.is_empty() {
        rec.push("unlock".into());
        return;
    }
    if disabled || tag || val {
        for i in 0..radio.items.len() {
            if !radio.items[i].snd4.present { continue; }
            if disabled {
                stop_reset(rec, "snd4", i);
                stop_reset(rec, "snd10", i);
            } else if tag {
                rec.push(format!("snd4_pause({})", i));
                rec.push(format!("snd10_pause({})", i));
            } else if val && radio.items[i].active {
                rec.push(format!("snd4_zero({})", i));
                rec.push(format!("snd10_zero({})", i));
            }
        }
        if is_current {
            if disabled { rec.push("stop_all(0)".into()); }
            if radio.current_global_flag8 {
                if tag { rec.push("global_snd_pause".into()); rec.push("radio_be8e0".into()); }
                else if val { rec.push("global_snd_zero".into()); rec.push("radio_be910".into()); }
            } else if tag {
                rec.push("global_snd_pause".into());
                rec.push("global_snd2_pause".into());
            } else if val {
                rec.push("global_snd_zero".into());
                rec.push("global_snd2_zero".into());
            }
        }
        rec.push("unlock".into());
        return;
    }
    if radio.duration <= 0 && is_current {
        if let Some(d) = radio.global_snd_b0 {
            radio.duration = d;
        } else if radio.conv_actor.map(|a| a.has_inner).unwrap_or(false) {
            let d = s.conv_sound_duration(rec);
            if d != 0 { radio.duration = d as i32; }
        }
    }
    let now = s.now(rec);
    if radio.start > now + 100 { radio.start = now; }
    if radio.duration > 0 && (radio.start as i64 + radio.duration as i64) < now as i64 {
        if radio.conv_present && radio.conv_actor.is_some() {
            if radio.conv_actor.map(|a| a.endable).unwrap_or(false) {
                segment_a(s, rec, radio, 1);
            } else {
                rec.push("conv_delete".into());
                radio.conv_present = false;
                radio.conv_actor = None;
                radio.start = 0;
                radio.duration = 0;
                if radio.flag80 { rec.push("set_flag80(0)".into()); radio.flag80 = false; }
                for i in 0..radio.items.len() {
                    if radio.items[i].node_flag { break; }
                    stop_reset(rec, "snd4", i);
                }
                if is_current {
                    stop_reset(rec, "global_snd_b0", 0);
                    rec.push("radio_beb00".into());
                    rec.push("radio_becf0(9,0,0)".into());
                    rec.push("global_current=0".into());
                }
            }
        }
        if !radio.conv_present || radio.conv_actor.is_none() {
            if radio.flag20 {
                rec.push("set_flag10(1)".into());
                rec.push("conv_restart".into());
                rec.push("conv_attach".into());
                radio.conv_present = true;
                if radio.conv_actor.is_some() {
                    segment_a(s, rec, radio, 2);
                }
            } else {
                rec.push("set_flag10(0)".into());
            }
        }
    }
    if radio.conv_present {
        if let Some(a) = radio.conv_actor {
            if !a.has_inner && !a.has_fa0 {
                let now2 = s.now(rec);
                radio.start = now2 + 50;
                radio.duration = 1;
            }
        }
    }
    rec.push(format!("set_signal({})", radio.signal_target));
    let signal = s.get_signal(rec);
    let found = signal < 100;
    let p_world = s.player_world(rec);
    let (p_cell, p_cell_interior) = s.player_cell(rec);
    for i in 0..radio.items.len() {
        if !radio.items[i].active { continue; }
        if radio.duration <= 0 && radio.items[i].snd4.present && radio.items[i].snd4.duration != 0 {
            radio.duration = radio.items[i].snd4.duration;
        }
        let pos = match radio.items[i].ref_ {
            Some(r) => r.pos,
            None => { radio.items[i].active = false; continue; }
        };
        let r = radio.items[i].ref_.unwrap();
        if (p_world.is_some() && p_world != r.world) || (p_cell_interior && r.cell != p_cell) {
            rec.push(format!("snd4_volume({},0)", i));
            radio.items[i].active = false;
        }
        if radio.items[i].snd4.present {
            rec.push(format!("snd4_set_pos({},{},{},{})", i, pos.x, pos.y, pos.z));
        }
        let b_static = radio.items[i].snd10.present;
        if found && !b_static {
            stop_reset(rec, "snd10", i);
            rec.push(format!("snd10_create_static({})", i));
            radio.items[i].snd10.present = true;
            rec.push(format!("snd10_assume({})", i));
            rec.push(format!("snd10_set_pos({},{},{},{})", i, pos.x, pos.y, pos.z));
            let v = s.clamp_fn(rec, (100 - signal) as f64 / 100.0, 0.75);
            rec.push(format!("snd10_volume({},{})", i, v));
            rec.push(format!("snd10_play({})", i));
        } else if found {
            let v = s.clamp_fn(rec, (100 - signal) as f64 / 100.0, 0.75);
            rec.push(format!("snd10_volume({},{})", i, v));
            rec.push(format!("snd10_set_pos({},{},{},{})", i, pos.x, pos.y, pos.z));
        } else if b_static {
            stop_reset(rec, "snd10", i);
            radio.items[i].snd10.present = false;
        }
        let actor = radio.conv_actor;
        if let Some(a) = actor {
            if !radio.items[i].snd4.present && radio.flag1 && radio.items[i].active && radio.items[i].ref_.is_some() {
                if a.has_inner {
                    let enabled = a.sound_file.is_some();
                    let same = a.name.map(|n| n.len() > 1).unwrap_or(false) && a.name2.is_some();
                    let buf: String;
                    if enabled {
                        let f = a.sound_file.unwrap();
                        if !f.contains("_mono.") {
                            match f.find('.') {
                                Some(d) => { buf = format!("{}_mono.{}", &f[..d], &f[d + 1..]); }
                                None => { buf = f.to_string(); } // canon: null dot deref (UB); modelled unrenamed
                            }
                        } else { buf = f.to_string(); }
                        rec.push("set_flag8(1)".into());
                    } else if same {
                        buf = a.name2.unwrap().to_string();
                        rec.push("set_flag8(0)".into());
                    } else {
                        radio.duration = 1;
                        rec.push("set_flag8(0)".into());
                        continue;
                    }
                    let mut bound: f64 = 3000.0;
                    let mut b_same = false;
                    let mut b_npc = false;
                    if r.is_actor_ref {
                        if a.base_id != 0 && r.base_cmp == a.base_id { b_same = true; }
                        b_npc = r.is_npc;
                    }
                    if let Some(f45) = s.global_bound_field(rec) {
                        if !b_npc { bound = f45 as f64 * 110.0; }
                    }
                    if b_npc { bound = s.npc_setting(rec) as f64 * 1.100000023841858; }
                    let d = V3 { x: light.x - pos.x, y: light.y - pos.y, z: light.z - pos.z };
                    let dist = ((d.x * d.x + d.y * d.y + d.z * d.z) as f64).sqrt();
                    if dist > bound { continue; }
                    if r.is_actor_ref && b_same {
                        rec.push(format!("play_on_ref({},buf={})", i, buf));
                    } else if b_npc {
                        rec.push(format!("snd4_create_npc({},buf={},flags=0x400102)", i, buf));
                        let (r1, r2) = s.range_settings(rec);
                        rec.push(format!("snd4_range({},{},{})", i, r1, r2));
                    } else {
                        rec.push(format!("snd4_create({},buf={},flags=0x400102)", i, buf));
                    }
                    if !(r.is_actor_ref && b_same) {
                        rec.push(format!("snd4_callback({})", i));
                        rec.push(format!("snd4_start_time({},{})", i, radio.start));
                        rec.push(format!("snd4_set_pos({},{},{},{})", i, pos.x, pos.y, pos.z));
                        rec.push(format!("snd4_volume({},{})", i, signal as f32 / 100.0));
                        rec.push(format!("snd4_play({})", i));
                    }
                    radio.items[i].snd4.present = true;
                    if is_current && !radio.items[i].b1d && !a_state {
                        a_state = true;
                        rec.push("radio_on(1)".into());
                    }
                    if radio.items[i].b1d { radio.items[i].b1d = false; }
                } else if !a.has_fa0 && !s.conv_end_check(rec) {
                    let now3 = s.now(rec);
                    radio.start = now3 + 50;
                    radio.duration = 1;
                }
            }
        }
    }
    if is_current && !a_state { rec.push("radio_on(0)".into()); }
    rec.push("unlock".into());
}
