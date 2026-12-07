//! Second half of the 0x00bd4200 dispatcher: the shared play
//! sequence, the fade types 9/10/11/12, and all remaining types
//! (6, 7, 8, 13, 14, 16, 20, 24-36, 40-62, 65, plus no-op types).

use crate::reatk_b1_bc0000::common::Vec3;
use crate::reatk_b1_bc0000::msg_dispatch::*;

pub fn play_sequence(m: &mut Manager, id: u32, conditional_resume: bool) {
    let flags = m.get_ref(id).unwrap().flags;
    if !m.get_ref(id).unwrap().in_range {
        let idx = m.idx_of(id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        set10000(s, &mut m.log, true);
    }
    if flags & m.flags170 != 0 && flags & 0x800 == 0 {
        let idx = m.idx_of(id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        set_atten1c(s, &mut m.log, 10000);
    }
    if m.focus && flags & 0x24 == 0 && flags & 0x100800 == 0 {
        let v = (m.setting_atten as f64 * 100.0) as u16;
        let idx = m.idx_of(id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        set_atten20(s, &mut m.log, v);
    }
    if flags & 0x40 != 0 {
        let (freq, pct) = {
            let s = m.get_ref(id).unwrap();
            (s.freq, s.random_percent)
        };
        let variation = (pct as f64 / 100.0) as f32;
        m.log.push(format!("random_range:0,{}", (2.0 * variation as f64) as f32));
        m.log.push(format!("v64:{id}:{}", freq + (m.random_value - variation)));
    }
    let s0 = m.get_ref(id).unwrap();
    if s0.flags0c & 1 != 0 || flags & 0x1000 != 0 {
        let a = m.alternate;
        m.log.push(format!("apply_alternate:{id}:{a}"));
    }
    {
        let idx = m.idx_of(id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        refresh_volume(s, &mut m.log);
    }
    if conditional_resume {
        if !m.get_ref(id).unwrap().v0c_result {
            m.log.push(format!("v30:{id}:false"));
        }
    } else {
        m.log.push(format!("v30:{id}:false"));
    }
    let (paused, special) = {
        let s = m.get_ref(id).unwrap();
        (s.paused_check, s.special)
    };
    if paused && flags & 0x40_0000 == 0 && flags & 0x2000 == 0 && flags & 0x1000 == 0 {
        m.log.push(format!("v34:{id}"));
    } else if paused && flags & 0x40_0000 != 0 {
        let idx = m.idx_of(id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        set_flag_apply(s, &mut m.log, true);
    } else if paused && !special && (flags & 0x2000 != 0 || flags & 0x1000 != 0) {
        m.log.push(format!("v38:{id}"));
        let idx = m.idx_of(id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        set10(s, &mut m.log, true);
    }
    {
        let idx = m.idx_of(id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        set2000(s, &mut m.log, true);
    }
    m.register(id);
}

pub fn fade_dispatch(m: &mut Manager, msg: &Message) {
    let fade_out = msg.ty == 9;
    if m.get_ref(msg.id).is_none() {
        return;
    }
    let now = m.now;
    if m.ready(msg.id) {
        let mut msg2 = *msg;
        if msg2.arg1 == 0 {
            msg2.arg1 = now as i32;
            msg2.arg2 = msg2.arg2.wrapping_add(now);
        }
        let start = msg2.arg1 as u32;
        let end = msg2.arg2;
        if now >= end {
            let idx = m.idx_of(msg.id).unwrap();
            let s = m.store[idx].as_mut().unwrap();
            set_atten1c(s, &mut m.log, if fade_out { 10000 } else { 0 });
            set200(s, &mut m.log, false);
            if fade_out {
                let followup = msg2.pos.x as u32;
                if followup > 0 {
                    m.repost(followup, msg.id, 0, 0, None, Vec3::default());
                }
            }
        } else {
            let idx = m.idx_of(msg.id).unwrap();
            let s = m.store[idx].as_mut().unwrap();
            set200(s, &mut m.log, true);
            let ratio = (end.wrapping_sub(now) as f32) / (end.wrapping_sub(start) as f32);
            if fade_out {
                set_fade1c(s, &mut m.log, 1.0 - ratio as f64);
                let (a1, a2, pos) = (msg2.arg1, msg2.arg2, msg2.pos);
                m.repost(9, msg.id, a1, a2, None, pos);
            } else {
                set_fade1c(s, &mut m.log, ratio as f64);
                let (a1, a2) = (msg2.arg1, msg2.arg2);
                m.repost(11, msg.id, a1, a2, None, Vec3::default());
            }
        }
        let idx = m.idx_of(msg.id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        refresh_volume(s, &mut m.log);
        m.register(msg.id);
    } else if fade_out {
        if now >= msg.arg2 {
            let idx = m.idx_of(msg.id).unwrap();
            let s = m.store[idx].as_mut().unwrap();
            set_atten1c(s, &mut m.log, 10000);
            set200(s, &mut m.log, false);
            let followup = msg.pos.x as u32;
            if followup > 0 {
                m.repost(followup, msg.id, 0, 0, None, Vec3::default());
            }
        } else {
            let (a1, a2, pos) = (msg.arg1, msg.arg2, msg.pos);
            m.repost(9, msg.id, a1, a2, None, pos);
        }
    } else if now >= msg.arg2 {
        let idx = m.idx_of(msg.id).unwrap();
        let s = m.store[idx].as_mut().unwrap();
        set_atten1c(s, &mut m.log, 0);
        set200(s, &mut m.log, false);
        let (a1, a2) = (msg.arg1, msg.arg2);
        m.repost(8, msg.id, a1, a2, None, Vec3::default());
    } else {
        let (a1, a2) = (msg.arg1, msg.arg2);
        m.repost(11, msg.id, a1, a2, None, Vec3::default());
    }
}

/// Types 10 and 12 (focus attenuation fades).
fn focus_fade(m: &mut Manager, msg: &Message) {
    let fade_out = msg.ty == 10;
    if m.get_ref(msg.id).is_none() {
        return;
    }
    let now = m.now;
    if m.ready(msg.id) {
        let attenuation = (msg.pos.x * 100.0) as u32;
        let start = msg.arg1 as u32;
        let end = msg.arg2;
        if now >= end {
            let idx = m.idx_of(msg.id).unwrap();
            let s = m.store[idx].as_mut().unwrap();
            if fade_out {
                set_atten20(s, &mut m.log, attenuation as u16);
            } else {
                set_atten20(s, &mut m.log, 0);
            }
        } else {
            let ratio = (end.wrapping_sub(now) as f32) / (end.wrapping_sub(start) as f32);
            let idx = m.idx_of(msg.id).unwrap();
            let s = m.store[idx].as_mut().unwrap();
            if fade_out {
                set_fade20(s, &mut m.log, (1.0 - ratio as f64) * attenuation as f32 as f64);
            } else {
                set_fade20(s, &mut m.log, ratio as f64 * attenuation as f32 as f64);
            }
            let (a1, a2, pos) = (msg.arg1, msg.arg2, msg.pos);
            m.repost(msg.ty, msg.id, a1, a2, None, pos);
        }
        if fade_out {
            let idx = m.idx_of(msg.id).unwrap();
            let s = m.store[idx].as_mut().unwrap();
            refresh_volume(s, &mut m.log);
        }
        m.register(msg.id);
    } else if !m.get_ref(msg.id).unwrap().stopped10() {
        let (a1, a2, pos) = (msg.arg1, msg.arg2, msg.pos);
        m.repost(msg.ty, msg.id, a1, a2, None, pos);
    }
}

fn each_sound(m: &mut Manager) -> Vec<usize> {
    m.sounds.iter().map(|&(_, i)| i).collect()
}

pub fn dispatch_rest(m: &mut Manager, msg: &mut Message) -> bool {
    let now = m.now;
    match msg.ty {
        7 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    let idx = m.idx_of(msg.id).unwrap();
                    let s = m.store[idx].as_mut().unwrap();
                    set_atten1c(s, &mut m.log, 10000);
                } else {
                    let copy = *msg;
                    m.queue_sound(msg.id, &copy);
                }
            }
        }
        8 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    let idx = m.idx_of(msg.id).unwrap();
                    let s = m.store[idx].as_mut().unwrap();
                    set_atten1c(s, &mut m.log, 0);
                } else {
                    let copy = *msg;
                    m.queue_sound(msg.id, &copy);
                }
            }
        }
        10 | 12 => focus_fade(m, msg),
        13 => {
            m.focus = msg.id != 0;
            let duration = ((if m.focus { m.setting_focus } else { m.setting_unfocus }) as f64 * 1000.0) as u32;
            let ty = if m.focus { 10 } else { 12 };
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                if s.flags & 0x20 == 0 && s.flags & 4 == 0 && s.flags & 0x800 == 0 && s.flags & 0x10_0000 == 0 {
                    let id = s.id;
                    let atten = m.setting_atten;
                    m.repost(ty, id, now as i32, now.wrapping_add(duration), None, Vec3::new(atten, 0.0, 0.0));
                }
            }
        }
        14 => {
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                refresh_volume(s, &mut m.log);
            }
        }
        16 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    let v = ((msg.arg1 as f32) as f64 / 1000.0) as f32;
                    m.log.push(format!("v3c:{}:{}", msg.id, v));
                    m.register(msg.id);
                } else if !m.get_ref(msg.id).unwrap().stopped10() {
                    let (id, a1) = (msg.id, msg.arg1);
                    m.repost(16, id, a1, 0, None, Vec3::default());
                }
            }
        }
        20 => {
            if let Some(s) = m.get(msg.id) {
                s.flags |= 0x40;
                s.random_percent = msg.arg1 as u8;
            }
        }
        24 => {
            let threshold = msg.id;
            let mask = msg.arg1 as u32;
            m.flags170 |= mask;
            let duration = msg.arg2 as i32;
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                if s.flags & mask != 0 && s.flags & 0x800 == 0 && s.flags & 0x10_0000 == 0 {
                    let id = s.id;
                    if duration != 0 && threshold > 5000 {
                        m.repost(9, id, now as i32, now.wrapping_add(duration as u32), None, Vec3::default());
                    } else if duration == 0 {
                        let s = m.store[idx].as_mut().unwrap();
                        set_flag_apply(s, &mut m.log, true);
                        refresh_volume(s, &mut m.log);
                    }
                }
            }
        }
        25 => {
            let mask = msg.arg1 as u32;
            m.flags170 &= !mask;
            let duration = msg.arg2 as i32;
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                if s.flags & mask != 0 && s.flags & 0x800 == 0 && s.flags & 0x10_0000 == 0 {
                    let id = s.id;
                    if duration != 0 {
                        m.repost(11, id, now as i32, now.wrapping_add(duration as u32), None, Vec3::default());
                    } else {
                        let s = m.store[idx].as_mut().unwrap();
                        set_flag_apply(s, &mut m.log, false);
                        refresh_volume(s, &mut m.log);
                    }
                }
            }
        }
        26 => {
            let mask = msg.arg1 as u32;
            m.log.push(format!("category:{mask}:false"));
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                let v04 = s.v04_result;
                if v04 && s.flags & mask != 0 && s.flags & 0x800 == 0 && s.flags & 0x10_0000 == 0 && s.flags & 0x40_0000 == 0 {
                    m.log.push(format!("v34:{}", s.id));
                } else if s.flags & mask != 0 && s.flags & 0x40_0000 != 0 {
                    let s = m.store[idx].as_mut().unwrap();
                    set_flag_apply(s, &mut m.log, true);
                }
            }
        }
        27 => {
            let mask = msg.arg1 as u32;
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                if !s.stopped10() && s.v0c_result && s.flags & mask != 0 && s.flags & 0x800 == 0 && s.flags & 0x10_0000 == 0 && s.flags & 0x40_0000 == 0 {
                    m.log.push(format!("v30:{}:false", s.id));
                } else if s.flags & mask != 0 && s.flags & 0x40_0000 != 0 {
                    let s = m.store[idx].as_mut().unwrap();
                    set_flag_apply(s, &mut m.log, false);
                }
            }
            m.log.push(format!("category_end:{mask}:0"));
        }
        28 => {
            let mask = msg.arg1 as u32;
            m.log.push(format!("category:{mask}:true"));
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                if !s.v08_result && s.v04_result && s.flags & mask == mask && s.flags & 0x800 == 0 && s.flags & 0x10_0000 == 0 && s.flags & 0x40_0000 == 0 && !s.stopped10() {
                    m.log.push(format!("v34:{}", s.id));
                } else if s.flags & mask == mask && s.flags & 0x40_0000 != 0 {
                    let s = m.store[idx].as_mut().unwrap();
                    set_flag_apply(s, &mut m.log, true);
                }
            }
        }
        29 => {
            let mask = msg.arg1 as u32;
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                if !s.stopped10() && s.v0c_result && s.flags & mask == mask && s.flags & 0x800 == 0 && s.flags & 0x10_0000 == 0 && s.flags & 0x40_0000 == 0 {
                    m.log.push(format!("v30:{}:false", s.id));
                } else if s.flags & mask == mask && s.flags & 0x40_0000 != 0 {
                    let s = m.store[idx].as_mut().unwrap();
                    set_flag_apply(s, &mut m.log, false);
                }
            }
            m.log.push(format!("category_end:{mask}:1"));
        }
        _ => return crate::reatk_b1_bc0000::msg_dispatch3::dispatch_rest2(m, msg),
    }
    false
}
