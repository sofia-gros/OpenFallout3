//! Third part of the 0x00bd4200 dispatcher: types 30-65.

use crate::reatk_b1_bc0000::common::Vec3;
use crate::reatk_b1_bc0000::msg_dispatch::*;

fn each_sound(m: &Manager) -> Vec<usize> {
    m.sounds.iter().map(|&(_, i)| i).collect()
}

pub fn dispatch_rest2(m: &mut Manager, msg: &mut Message) -> bool {
    match msg.ty {
        30 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    m.log.push(format!("v4c:{}:{},{},{}", msg.id, msg.pos.x, msg.pos.y, msg.pos.z));
                } else {
                    let found = {
                        let idx = m.idx_of(msg.id).unwrap();
                        let s = m.store[idx].as_mut().unwrap();
                        if let Some(existing) = s.messages.iter_mut().find(|q| q.ty == 30) {
                            *existing = *msg;
                            true
                        } else {
                            false
                        }
                    };
                    if found {
                        m.log.push(format!("replace_queued:{}", msg.id));
                    } else {
                        let copy = *msg;
                        m.queue_sound(msg.id, &copy);
                    }
                }
            }
        }
        31 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    m.log.push(format!("set_origin:{}:{},{},{}", msg.id, msg.pos.x, msg.pos.y, msg.pos.z));
                } else if !m.get_ref(msg.id).unwrap().stopped10() {
                    let (id, a1, a2, obj, pos) = (msg.id, msg.arg1, msg.arg2, msg.object, msg.pos);
                    m.repost(31, id, a1, a2, obj, pos);
                    msg.object = None;
                }
            }
        }
        33 | 34 => {
            if let Some(sid) = m.get_ref(msg.id).map(|s| s.id) {
                let v = msg.arg1 as u16;
                if msg.ty == 33 {
                    m.log.push(format!("atten18:{}:{}", sid, v));
                } else {
                    m.log.push(format!("atten1a:{}:{}", sid, v));
                }
            }
        }
        35 => {
            if m.get_ref(msg.id).is_some() {
                let duration = ((msg.arg2 as f32) as f64 / 1000.0) as f32;
                if m.ready(msg.id) {
                    let start = (msg.arg1 as f64 / 1000.0) as f32;
                    m.log.push(format!("v5c:{}:{},{}", msg.id, start, duration));
                } else if !m.get_ref(msg.id).unwrap().stopped10() {
                    let (id, a1, a2) = (msg.id, msg.arg1, msg.arg2);
                    m.repost(35, id, a1, a2, None, Vec3::default());
                }
            }
        }
        36 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    m.log.push(format!("v60:{}:{:?}", msg.id, msg.shorts));
                } else {
                    m.log.push(format!("set_atten_all:{}:{:?}", msg.id, msg.shorts));
                }
            }
        }
        40 => {
            let keys: Vec<u32> = m.objects.iter().map(|&(k, _)| k).collect();
            for key in keys {
                if let Some(pos) = m.objects.iter().position(|&(k, _)| k == key) {
                    let old = m.objects.remove(pos).1;
                    if old.refcount == 1 {
                        m.log.push(format!("release_object:{}", old.obj));
                    }
                    m.log.push(format!("decref:{}", old.obj));
                }
                if m.get_ref(key).is_some() {
                    m.log.push(format!("v38:{key}"));
                    let idx = m.idx_of(key).unwrap();
                    let s = m.store[idx].as_mut().unwrap();
                    set10(s, &mut m.log, true);
                    set200(s, &mut m.log, false);
                }
            }
        }
        41 => {
            let target = msg.object;
            let mask = msg.arg2 as i32;
            let entries: Vec<(u32, u32)> = m.objects.iter().map(|&(k, v)| (k, v.obj)).collect();
            for (key, obj) in entries {
                if Some(obj) == target && m.get_ref(key).is_some() {
                    let (flags, do_v38) = {
                        let s = m.get_ref(key).unwrap();
                        (s.flags, mask == 0 || (mask & s.flags as i32) != 0)
                    };
                    if do_v38 {
                        m.log.push(format!("v38:{key}"));
                    }
                    // Canon quirk, kept: (flags && 0x2000000) ||
                    // (flags && 0x4000000) is true iff flags != 0.
                    if flags != 0 {
                        let idx = m.idx_of(key).unwrap();
                        let s = m.store[idx].as_mut().unwrap();
                        s.flags |= 0x100;
                    }
                }
            }
        }
        42 => {
            let mask = msg.arg1 as u32;
            for idx in each_sound(m) {
                let flags = m.store[idx].as_ref().unwrap().flags;
                if flags & mask != 0 && flags & 0x800 == 0 && flags & 0x10_0000 == 0 {
                    let id = m.store[idx].as_ref().unwrap().id;
                    m.log.push(format!("v38:{id}"));
                    let s = m.store[idx].as_mut().unwrap();
                    set200(s, &mut m.log, false);
                    set10(s, &mut m.log, true);
                }
            }
        }
        51 => {
            if m.arg_sound.is_some() {
                let pk = m.arg_sound.take().unwrap();
                m.log.push(format!("add_sound:{}", pk.id));
                m.log.push(format!("delete_sound:{}", pk.id));
            }
        }
        52 | 53 => {
            m.log.push("stack_push".to_string());
            if m.multithreaded && m.current_thread == m.thread_id && m.has_thread {
                m.multithreaded = false;
                if msg.ty == 52 {
                    m.log.push("thread_signal_wait".to_string());
                } else {
                    m.log.push("leave_crit".to_string());
                    m.log.push("thread_signal_wait_done".to_string());
                    m.log.push("enter_crit".to_string());
                    return true;
                }
            } else if msg.ty == 53 && m.current_thread != m.thread_id {
                m.log.push("debug_break".to_string());
            }
        }
        55 => {
            let alt = m.alternate;
            for idx in each_sound(m) {
                let s = m.store[idx].as_ref().unwrap();
                if !s.stopped10() && (s.flags0c & 1 != 0 || s.flags & 0x1000 != 0) {
                    m.log.push(format!("apply_alternate:{}:{}", s.id, alt));
                }
            }
        }
        56 => {
            if m.listener_present {
                m.log.push(format!("listener_move:{},{},{}", msg.pos.x, msg.pos.y, msg.pos.z));
                m.listener_dirty = true;
            }
        }
        57 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    m.log.push(format!("v48:{}:{}", msg.id, msg.arg1));
                } else if !m.get_ref(msg.id).unwrap().stopped10() {
                    let (id, a1) = (msg.id, msg.arg1);
                    m.repost(57, id, a1, 0, None, Vec3::default());
                }
            }
        }
        60 => {
            if m.get_ref(msg.id).is_some() {
                if m.get_ref(msg.id).unwrap().ready100() {
                    let a1 = msg.arg1;
                    let idx = m.idx_of(msg.id).unwrap();
                    let s = m.store[idx].as_mut().unwrap();
                    s.value15c = a1;
                    s.flags |= 0x100_0000;
                } else if !m.get_ref(msg.id).unwrap().stopped10() {
                    let (id, a1, a2) = (msg.id, msg.arg1, msg.arg2);
                    m.repost(60, id, a1, a2, None, Vec3::default());
                }
            }
        }
        61 => {
            if m.get_ref(msg.id).is_some() {
                if m.get_ref(msg.id).unwrap().ready100() {
                    let idx = m.idx_of(msg.id).unwrap();
                    let s = m.store[idx].as_mut().unwrap();
                    s.value15c = 0;
                    s.flags &= !0x100_0000;
                } else if !m.get_ref(msg.id).unwrap().stopped10() {
                    let (id, a1, a2) = (msg.id, msg.arg1, msg.arg2);
                    m.repost(61, id, a1, a2, None, Vec3::default());
                }
            }
        }
        62 => {
            if let Some(s) = m.get(msg.id) {
                s.value28 = (msg.arg1 as f64 * 0.09375) as f32;
                s.value2c = ((msg.arg2 as u16) as f64 * 0.09375) as f32;
            }
        }
        65 => {
            if let Some(s) = m.get(msg.id) {
                s.value188 = msg.arg1;
            }
        }
        _ => {}
    }
    false
}

