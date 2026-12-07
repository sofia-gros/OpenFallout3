//! Port of the canon function at 0x00bd69e0: per-frame update over
//! the manager's sound map. Seam inputs: device presence, two tick
//! values, the time-scale global, and per-sound predicate results.
//! Seam outputs: prepare/register/unregister calls, message dispatch
//! (data-modelled call into the message dispatcher), virtual sound
//! calls, and the moving-sound/device updates at the end.

use crate::reatk_b1_bc0000::common::SeamLog;

#[derive(Clone, Debug, Default)]
pub struct Sound {
    pub id: u32,
    pub state: u32,
    pub flags: u32,
    pub delay: u32,
    pub distance: f32,
    pub max_distance: f32,
    pub frequency: f32,
    pub messages: Vec<u32>,
    // Scripted seam answers:
    pub playing: bool,
    pub paused: bool,
    pub gate_a: bool,
    pub gate_b: bool,
    pub in_range: bool,
    pub callback_arg: Option<u32>,
    /// State applied by the prepare seam, if any.
    pub state_after_prepare: Option<u32>,
}

impl Sound {
    pub fn has(&self, mask: u32) -> bool {
        self.state & mask != 0
    }
    pub fn flag(&self, mask: u32) -> bool {
        self.flags & mask != 0
    }
    pub fn looping(&self) -> bool {
        self.flag(0x10) || self.flag(0x40_0000) || self.flag(0x20_0000)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Manager {
    /// Sound map in iteration order: (key, sound index).
    pub sounds: Vec<(u32, usize)>,
    pub store: Vec<Option<Sound>>,
    /// Node map: sound id -> referenced object id.
    pub nodes: Vec<(u32, u32)>,
    pub last_tick: u32,
    pub range: f32,
    pub dirty: bool,
    pub has_device: bool,
    pub log: SeamLog,
}

pub fn manager_update(m: &mut Manager, tick1: u32, tick2: u32, time_scale_in: f32) {
    if !m.has_device {
        return;
    }
    let previous = m.last_tick;
    m.last_tick = tick1.wrapping_sub(previous);
    let delta_tick = m.last_tick;
    let mut time_scale = time_scale_in;
    if time_scale < 0.25 {
        time_scale = 0.25;
    }
    let mut object: Option<u32> = None;
    let order: Vec<(u32, usize)> = m.sounds.clone();
    for (_key, idx) in order {
        if m.store[idx].is_none() {
            continue;
        }
        // --- prepare + message drain ---
        let (do_prepare, after) = {
            let s = m.store[idx].as_ref().unwrap();
            (s.has(1) && !s.has(0x800) && s.has(0x100), s.state_after_prepare)
        };
        if do_prepare {
            m.log.push(format!("prepare:{}", m.store[idx].as_ref().unwrap().id));
            if let Some(ns) = after {
                m.store[idx].as_mut().unwrap().state = ns;
            }
            m.log.push(format!("register_pending:{}", m.store[idx].as_ref().unwrap().id));
            let ready = {
                let s = m.store[idx].as_ref().unwrap();
                s.has(0x800) && s.has(0x100) && !s.messages.is_empty()
            };
            if ready {
                let mut temp: Vec<u32> = Vec::new();
                {
                    let s = m.store[idx].as_mut().unwrap();
                    while !s.messages.is_empty() {
                        let msg = s.messages.remove(0);
                        temp.push(msg);
                    }
                }
                for &msg in &temp {
                    if msg == 30 {
                        m.log.push("dispatch:30".to_string());
                    }
                }
                while !temp.is_empty() {
                    let msg = temp.remove(0);
                    m.log.push(format!("dispatch:{msg}"));
                    m.log.push(format!("release_msg:{msg}"));
                }
            }
        }
        // --- range maintenance + update ---
        let range_block = {
            let s = m.store[idx].as_ref().unwrap();
            s.has(1) && s.has(0x800) && s.has(0x100)
        };
        if range_block {
            let s = m.store[idx].as_mut().unwrap();
            if !s.has(0x10000) && !s.in_range {
                s.state |= 0x10000;
                m.log.push(format!("set_range:{}:true", s.id));
            } else if s.has(0x10000) && s.in_range {
                s.state &= !0x10000;
                m.log.push(format!("set_range:{}:false", s.id));
            }
            m.log.push(format!("update:{}", s.id));
        }
        // --- stopped marking ---
        {
            let s = m.store[idx].as_mut().unwrap();
            if s.has(0x2000) && !s.playing && s.flag(0x100) && !s.paused && s.has(0x800) {
                s.state |= 0x10;
                m.log.push(format!("set_stopped:{}", s.id));
            }
        }
        // --- delay countdown ---
        {
            let s = m.store[idx].as_mut().unwrap();
            if s.has(0x10) && !s.has(0x200) && !s.has(0x1000) && s.delay > 0 {
                s.delay = if s.delay > delta_tick { s.delay - delta_tick } else { 0 };
            }
        }
        // --- expiry / delete ---
        let expired = {
            let s = m.store[idx].as_ref().unwrap();
            s.has(0x10) && !s.has(0x200) && !s.has(0x1000) && s.delay == 0
        };
        if expired {
            let id = m.store[idx].as_ref().unwrap().id;
            m.log.push(format!("update:{id}"));
            let s = m.store[idx].as_ref().unwrap();
            if let Some(arg) = s.callback_arg {
                let has100 = s.has(0x100);
                m.log.push(format!("callback:{arg},{has100}"));
            }
            m.sounds.retain(|&(_, i)| i != idx);
            m.log.push(format!("map_remove:{id}"));
            if let Some(pos) = m.nodes.iter().position(|&(k, _)| k == id) {
                object = Some(m.nodes[pos].1);
                m.nodes.remove(pos);
                m.log.push(format!("node_remove:{id}"));
            }
            if let Some(obj) = object {
                m.log.push(format!("release_object:{obj}"));
                object = None;
            }
            let s = m.store[idx].as_mut().unwrap();
            while !s.messages.is_empty() {
                let msg = s.messages.remove(0);
                m.log.push(format!("release_msg:{msg}"));
            }
            m.log.push(format!("unregister:{id}"));
            m.store[idx] = None;
            continue;
        } else if m.store[idx].as_ref().unwrap().has(0x800) {
            let id = m.store[idx].as_ref().unwrap().id;
            m.log.push(format!("register:{id}"));
        }
        // --- distance stop / resume ---
        {
            let s = m.store[idx].as_mut().unwrap();
            let gates = s.gate_a || s.gate_b;
            if gates && !s.flag(0x100) && !s.has(0x20000) && s.playing && s.looping()
                && !s.flag(0x20_0000) && (s.distance as f64) > (s.max_distance as f64) * 1.05
            {
                m.log.push(format!("stop:{}", s.id));
                m.log.push(format!("pause:{}:true", s.id));
            } else if s.has(0x20000) && !s.paused && s.distance < s.max_distance {
                m.log.push(format!("pause:{}:false", s.id));
                m.log.push(format!("resume:{}:true", s.id));
            }
        }
        // --- frequency tracking ---
        {
            let s = m.store[idx].as_ref().unwrap();
            let current = s.frequency;
            let delta = time_scale - current;
            let battle = s.flag(0x80);
            let slowing = delta < 0.0;
            if ((delta as f64).abs() as f32) > 0.01f32 && (!battle || slowing) && s.has(0x800)
                && !s.flag(0x40_0000) && !s.flag(0x10_0000) && !s.flag(0x800) && !s.flag(0x20) && !s.flag(0x200_000)
            {
                m.log.push(format!("set_frequency:{}:{}", s.id, time_scale));
            }
        }
    }
    m.dirty = false;
    m.log.push("update_moving".to_string());
    m.log.push("device_update".to_string());
    m.last_tick = tick2;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mgr(sounds: Vec<Sound>) -> Manager {
        let mut m = Manager { has_device: true, last_tick: 100, range: 50.0, dirty: true, ..Default::default() };
        for s in sounds {
            let idx = m.store.len();
            let id = s.id;
            m.store.push(Some(s));
            m.sounds.push((id, idx));
        }
        m
    }

    // Precondition: no audio device -> immediate return, last_tick
    // untouched, dirty untouched.
    #[test]
    fn no_device() {
        let mut m = mgr(vec![]);
        m.has_device = false;
        manager_update(&mut m, 500, 900, 1.0);
        assert_eq!(m.last_tick, 100);
        assert!(m.dirty);
    }

    // Precondition: one sound, state 0x10, delay 30; tick delta =
    // 150-100 = 50 >= delay -> delay becomes 0 in the countdown, then
    // the expiry path runs in the same call: update, map removal,
    // unregister, delete. Final last_tick = tick2.
    #[test]
    fn delay_expiry_deletes() {
        let s = Sound { id: 7, state: 0x10, delay: 30, ..Default::default() };
        let mut m = mgr(vec![s]);
        manager_update(&mut m, 150, 900, 1.0);
        assert!(m.store[0].is_none());
        assert!(m.sounds.is_empty());
        assert_eq!(m.last_tick, 900);
        assert!(!m.dirty);
        assert!(m.log.0.iter().any(|e| e == "unregister:7"));
    }

    // Boundary: delay exactly equal to the delta (50) -> remaining 0
    // via the else arm, expiry still triggers.
    #[test]
    fn delay_equal_delta() {
        let s = Sound { id: 7, state: 0x10, delay: 50, ..Default::default() };
        let mut m = mgr(vec![s]);
        manager_update(&mut m, 150, 900, 1.0);
        assert!(m.store[0].is_none());
    }

    // Boundary: delay one above the delta -> survives with delay 1.
    #[test]
    fn delay_above_delta_survives() {
        let s = Sound { id: 7, state: 0x10, delay: 51, ..Default::default() };
        let mut m = mgr(vec![s]);
        manager_update(&mut m, 150, 900, 1.0);
        assert_eq!(m.store[0].as_ref().unwrap().delay, 1);
    }

    // Precondition: prepare path: state 1|0x100, prepare seam applies
    // state 0x800|0x100|1; messages [30, 5]: type-30 dispatched in the
    // first pass and again in the main pass (2 dispatch:30 entries),
    // 5 dispatched once; both released in the main pass.
    #[test]
    fn prepare_and_message_drain() {
        let s = Sound { id: 3, state: 0x101, messages: vec![30, 5], state_after_prepare: Some(0x901), ..Default::default() };
        let mut m = mgr(vec![s]);
        manager_update(&mut m, 150, 900, 1.0);
        assert_eq!(m.log.count("dispatch:30"), 2);
        assert_eq!(m.log.count("dispatch:5"), 1);
        assert_eq!(m.log.count("release_msg:"), 2);
    }

    // Precondition: time scale 0.1 clamps to 0.25; sound frequency
    // 1.0, state 0x800 -> delta -0.75, |delta| > 0.01, not battle ->
    // set_frequency with the clamped scale.
    #[test]
    fn time_scale_clamp_and_frequency() {
        let s = Sound { id: 9, state: 0x800, frequency: 1.0, ..Default::default() };
        let mut m = mgr(vec![s]);
        manager_update(&mut m, 150, 900, 0.1);
        assert!(m.log.0.iter().any(|e| e == "set_frequency:9:0.25"));
    }

    // Boundary: frequency delta exactly 0.01 -> no set_frequency
    // (strict >). frequency 0.99 vs scale 1.0.
    #[test]
    fn frequency_delta_boundary() {
        let s = Sound { id: 9, state: 0x800, frequency: 0.99, ..Default::default() };
        let mut m = mgr(vec![s]);
        manager_update(&mut m, 150, 900, 1.0);
        assert_eq!(m.log.count("set_frequency"), 0);
    }

    // Precondition: battle sound (flags 0x80) with positive delta ->
    // no frequency change; with negative delta -> change.
    #[test]
    fn battle_sound_direction() {
        let s = Sound { id: 9, state: 0x800, flags: 0x80, frequency: 0.5, ..Default::default() };
        let mut m = mgr(vec![s]);
        manager_update(&mut m, 150, 900, 1.0);
        assert_eq!(m.log.count("set_frequency"), 0);
        let s2 = Sound { id: 9, state: 0x800, flags: 0x80, frequency: 1.5, ..Default::default() };
        let mut m2 = mgr(vec![s2]);
        manager_update(&mut m2, 150, 900, 1.0);
        assert_eq!(m2.log.count("set_frequency"), 1);
    }

    // Precondition: looping sound beyond max*1.05 -> stop + pause.
    // distance 106 > 100*1.05 = 105. Boundary 105 -> no stop.
    #[test]
    fn distance_stop_boundary() {
        let s = Sound { id: 4, state: 0x800, flags: 0x10, playing: true, gate_a: true, distance: 106.0, max_distance: 100.0, ..Default::default() };
        let mut m = mgr(vec![s]);
        manager_update(&mut m, 150, 900, 1.0);
        assert!(m.log.0.iter().any(|e| e == "stop:4"));
        let s2 = Sound { distance: 105.0, ..Sound { id: 4, state: 0x800, flags: 0x10, playing: true, gate_a: true, max_distance: 100.0, ..Default::default() } };
        let mut m2 = mgr(vec![s2]);
        manager_update(&mut m2, 150, 900, 1.0);
        assert_eq!(m2.log.count("stop:"), 0);
    }
}
