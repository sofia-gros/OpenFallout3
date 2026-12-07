//! Port of the canon function at 0x00bd4200: the audio manager's
//! message dispatcher (65 message types). This module holds the
//! shared types and the first group of types (37, 38, 58, 59, 39, 64,
//! 63, 1, 2, 3, 4, 5); the rest are in msg_dispatch2. Seam inputs: the
//! current time, per-sound predicate results, setting values, the
//! random range result, and (for type 37) the prior-sound lookup.
//! Seam outputs: every virtual sound call, reposted messages, and
//! manager helper calls, recorded in order in the seam log.

use crate::reatk_b1_bc0000::common::{SeamLog, Vec3};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Message {
    pub ty: u32,
    pub id: u32,
    pub arg1: i32,
    pub arg2: u32,
    pub object: Option<u32>,
    pub pos: Vec3,
    pub shorts: [u16; 5],
}

#[derive(Clone, Debug, Default)]
pub struct Sound {
    pub id: u32,
    pub flags: u32,
    pub flags0c: u32,
    pub state: u32,
    pub volume: f32,
    pub value164: u32,
    pub value168: u32,
    pub value16c: i32,
    pub value170: i32,
    pub value188: i32,
    pub value15c: i32,
    pub value28: f32,
    pub value2c: f32,
    pub random_percent: u8,
    pub messages: Vec<Message>,
    // Scripted seam answers:
    pub in_range: bool,
    pub special: bool,
    pub paused_check: bool,
    pub v0c_result: bool,
    pub v04_result: bool,
    pub v08_result: bool,
    pub load_ok: bool,
    pub resource_check_ok: bool,
    pub freq: f32,
    pub resource144: u32,
    pub resource148: u32,
}

impl Sound {
    pub fn ready800(&self) -> bool { self.state & 0x800 != 0 }
    pub fn ready100(&self) -> bool { self.state & 0x100 != 0 }
    pub fn stopped10(&self) -> bool { self.state & 0x10 != 0 }
}

#[derive(Clone, Copy, Debug)]
pub struct ObjRef {
    pub obj: u32,
    pub refcount: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Manager {
    pub sounds: Vec<(u32, usize)>,
    pub store: Vec<Option<Sound>>,
    pub objects: Vec<(u32, ObjRef)>,
    pub flags170: u32,
    pub focus: bool,
    pub alternate: bool,
    pub value0a8: f32,
    pub thread_id: u32,
    pub has_thread: bool,
    pub multithreaded: bool,
    pub listener_present: bool,
    pub listener_dirty: bool,
    pub now: u32,
    pub current_thread: u32,
    pub random_value: f32,
    pub setting_focus: f32,
    pub setting_unfocus: f32,
    pub setting_atten: f32,
    /// Sound carried by a type-37 message (argument 2), if any.
    pub arg_sound: Option<Sound>,
    /// Store index of the prior sound found by the type-37 lookup
    /// seam, when the lookup is consulted.
    pub prior_index: Option<usize>,
    pub reposted: Vec<Message>,
    pub log: SeamLog,
}

impl Manager {
    pub fn get(&mut self, id: u32) -> Option<&mut Sound> {
        let idx = self.sounds.iter().find(|&&(k, _)| k == id).map(|&(_, i)| i)?;
        self.store[idx].as_mut()
    }
    pub fn get_ref(&self, id: u32) -> Option<&Sound> {
        let idx = self.sounds.iter().find(|&&(k, _)| k == id).map(|&(_, i)| i)?;
        self.store[idx].as_ref()
    }
    pub fn idx_of(&self, id: u32) -> Option<usize> {
        self.sounds.iter().find(|&&(k, _)| k == id).map(|&(_, i)| i)
    }
    pub fn ready(&self, id: u32) -> bool {
        self.get_ref(id).map(|s| s.ready800() && s.ready100()).unwrap_or(false)
    }
    pub fn set_at(&mut self, id: u32, s: Sound) {
        if let Some(&(_, idx)) = self.sounds.iter().find(|&&(k, _)| k == id) {
            self.store[idx] = Some(s);
            return;
        }
        let idx = self.store.len();
        self.store.push(Some(s));
        self.sounds.push((id, idx));
    }
    pub fn repost(&mut self, ty: u32, id: u32, arg1: i32, arg2: u32, object: Option<u32>, pos: Vec3) {
        self.log.push(format!("repost:{ty},{id},{arg1},{arg2}"));
        self.reposted.push(Message { ty, id, arg1, arg2, object, pos, shorts: [0; 5] });
    }
    pub fn register(&mut self, id: u32) {
        self.log.push(format!("register:{id}"));
    }
    /// Shared queue path (canon label reached from several cases):
    /// pop a record from the stack seam, copy the message into it,
    /// and enqueue it on the sound.
    pub fn queue_sound(&mut self, id: u32, msg: &Message) {
        self.log.push("stack_pop".to_string());
        if let Some(s) = self.get(id) {
            s.messages.push(*msg);
        }
        self.log.push(format!("enqueue:{id}"));
    }
}

// --- shared sound seam helpers ---

pub fn set10(s: &mut Sound, log: &mut SeamLog, b: bool) {
    s.state = if b { s.state | 0x10 } else { s.state & !0x10 };
    log.push(format!("set10:{}:{}", s.id, b));
}
pub fn set200(s: &mut Sound, log: &mut SeamLog, b: bool) {
    s.state = if b { s.state | 0x200 } else { s.state & !0x200 };
    log.push(format!("set200:{}:{}", s.id, b));
}
pub fn set2000(s: &mut Sound, log: &mut SeamLog, b: bool) {
    s.state = if b { s.state | 0x2000 } else { s.state & !0x2000 };
    log.push(format!("set2000:{}:{}", s.id, b));
}
pub fn set10000(s: &mut Sound, log: &mut SeamLog, b: bool) {
    s.state = if b { s.state | 0x10000 } else { s.state & !0x10000 };
    log.push(format!("set10000:{}:{}", s.id, b));
}
pub fn refresh_volume(s: &Sound, log: &mut SeamLog) {
    log.push(format!("v3c:{}:{}", s.id, s.volume));
}
pub fn set_flag_apply(s: &mut Sound, log: &mut SeamLog, b: bool) {
    s.state = if b { s.state | 0x400 } else { s.state & !0x400 };
    log.push(format!("flag_apply:{}:{}", s.id, b));
    refresh_volume(s, log);
}
pub fn set_atten1c(s: &Sound, log: &mut SeamLog, v: u16) {
    log.push(format!("atten1c:{}:{}", s.id, v));
}
pub fn set_atten20(s: &Sound, log: &mut SeamLog, v: u16) {
    log.push(format!("atten20:{}:{}", s.id, v));
}
pub fn set_fade1c(s: &Sound, log: &mut SeamLog, fraction: f64) {
    let v = (fraction * 3500.0) as u16;
    log.push(format!("atten1c:{}:{}", s.id, v));
}
pub fn set_fade20(s: &Sound, log: &mut SeamLog, value: f64) {
    let v = value as u16;
    log.push(format!("atten20:{}:{}", s.id, v));
}

pub fn dispatch(m: &mut Manager, msg: &mut Message) -> bool {
    m.log.push("memctx:11".to_string());
    match msg.ty {
        37 => case37(m, msg),
        38 => {
            if m.get_ref(msg.id).is_some() {
                let idx = m.idx_of(msg.id).unwrap();
                let s = m.store[idx].as_mut().unwrap();
                set10(s, &mut m.log, true);
                set200(s, &mut m.log, false);
            }
        }
        58 => {
            if m.get_ref(msg.id).is_some() {
                let (a1, a2) = (msg.arg1, msg.arg2);
                let idx = m.idx_of(msg.id).unwrap();
                let s = m.store[idx].as_mut().unwrap();
                s.value164 = a2;
                s.value16c = a1;
            }
        }
        59 => {
            if m.get_ref(msg.id).is_some() {
                let (a1, a2) = (msg.arg1, msg.arg2);
                let idx = m.idx_of(msg.id).unwrap();
                let s = m.store[idx].as_mut().unwrap();
                s.value168 = a2;
                s.value170 = a1;
            }
        }
        39 => {
            let incoming = msg.object;
            if let Some(pos) = m.objects.iter().position(|&(k, _)| k == msg.id) {
                let old = m.objects.remove(pos).1;
                if old.refcount == 1 {
                    m.log.push(format!("release_object:{}", old.obj));
                }
                m.log.push(format!("decref:{}", old.obj));
            }
            if let Some(obj) = incoming {
                m.objects.push((msg.id, ObjRef { obj, refcount: 1 }));
            }
            msg.object = None;
        }
        64 => {
            if m.get_ref(msg.id).is_some() {
                let enabled = msg.arg1 != 0;
                let idx = m.idx_of(msg.id).unwrap();
                let s = m.store[idx].as_mut().unwrap();
                if enabled {
                    s.flags |= 0x40000;
                } else {
                    s.flags &= !0x40000;
                }
            }
        }
        63 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    m.log.push(format!("v6c:{}:{}", msg.id, msg.arg1));
                } else {
                    let copy = *msg;
                    m.queue_sound(msg.id, &copy);
                }
            }
        }
        1 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    crate::reatk_b1_bc0000::msg_dispatch2::play_sequence(m, msg.id, false);
                } else {
                    let copy = *msg;
                    m.queue_sound(msg.id, &copy);
                }
            }
        }
        2 | 3 | 4 => {
            if m.get_ref(msg.id).is_some() {
                if m.ready(msg.id) {
                    match msg.ty {
                        2 => m.log.push(format!("v30:{}:true", msg.id)),
                        3 => m.log.push(format!("v34:{}", msg.id)),
                        _ => m.log.push(format!("v38:{}", msg.id)),
                    }
                    m.register(msg.id);
                } else {
                    let copy = *msg;
                    m.queue_sound(msg.id, &copy);
                }
            }
        }
        5 => {
            if (msg.arg1 as u32) <= m.now {
                if m.get_ref(msg.id).is_some() {
                    if m.ready(msg.id) {
                        crate::reatk_b1_bc0000::msg_dispatch2::play_sequence(m, msg.id, true);
                    } else {
                        let (id, a1, a2) = (msg.id, msg.arg1, msg.arg2);
                        m.repost(1, id, a1, a2, None, Vec3::default());
                    }
                }
            } else {
                let (id, a1, a2) = (msg.id, msg.arg1, msg.arg2);
                m.repost(5, id, a1, a2, None, Vec3::default());
            }
        }
        9 | 11 => crate::reatk_b1_bc0000::msg_dispatch2::fade_dispatch(m, msg),
        _ => return crate::reatk_b1_bc0000::msg_dispatch2::dispatch_rest(m, msg),
    }
    false
}

fn case37(m: &mut Manager, msg: &Message) {
    // Reposting is decided by the absence of the thread object, not by
    // the presence of the argument sound: with no thread object the
    // message is reposted; with a thread object and no sound, nothing
    // happens.
    if !m.has_thread {
        let (id, a1, a2) = (msg.id, msg.arg1, msg.arg2);
        m.repost(37, id, a1, a2, None, Vec3::default());
        return;
    }
    if m.arg_sound.is_none() {
        return;
    }
    let mut pk = m.arg_sound.take().unwrap();
    let alternate = !pk.load_ok;
    m.log.push(format!("load_check:{}", pk.resource144));
    let prior = if pk.flags & 0x10000 == 0 { m.prior_index } else { None };
    match prior {
        None => {
            m.log.push(format!("io_task:{}", pk.id));
            pk.state |= 0x1000;
            m.set_at(msg.id, pk);
        }
        Some(pidx) => {
            let same144 = m.store[pidx].as_ref().unwrap().resource144 == pk.resource144;
            m.store[pidx].as_mut().unwrap().flags = pk.flags;
            if !alternate && same144 {
                m.log.push(format!("delete_sound:{}", pk.id));
            } else if pk.resource_check_ok {
                m.log.push(format!("init_sound:{}", pk.id));
            }
            let mut prior_sound = m.store[pidx].take().unwrap();
            prior_sound.id = msg.id;
            m.set_at(msg.id, prior_sound);
            m.register(msg.id);
        }
    }
}
