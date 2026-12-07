//! Module m05: weighted ambient-sound pick (007f0610).
use super::Pt;

#[derive(Default)]
pub struct F0610 {
    pub unk18: f32,
    pub current_sound: Option<u32>,
    pub last_sound: Option<u32>,
    pub sound_deadline: u32,
    pub volume: u8,
    pub next_time: u32,
    pub sel_type: i32,
    pub sel_sound: Option<u32>,
    pub sel_lookup: f32,
    pub counters: [u8; 6],
    pub type_index: usize,
    pub flag35: bool,
    pub flag36: bool,
    pub stamp: f32,
}
pub struct EntryKey {
    pub id: u32, pub is_last: bool, pub cell: Option<(u8, u32, i32)>,
    pub pos: Pt, pub active: bool, pub proc_ok: bool, pub los: bool, pub sound_value: i32,
}
pub struct Entry { pub ty: usize, pub weight: i32, pub key: Option<EntryKey>, pub chosen: i32 }
pub struct F0610Consts {
    pub arg_default: f32, pub timeout_mul: i32, pub reroll_hi: i32, pub reroll_lo: i32,
    pub base_range: f32, pub outer_add: f32,
}

// ---- v007f0610: weighted random selection. Header: default the interval,
// expire the last sound after its deadline, stop the current sound, and on
// the reroll timer clear the selection and reschedule. Weights: forced
// table entry = 10 when the gate seams pass, else the six counters with
// [1]=0, [2]+=20 when flag35, [2]-=15 when !flag36, [5]=0 when the process
// speed seam > 0. Entries are filtered by cell/world, distance (type 5 uses
// the outer radius), active and (type 5) process/LOS seams; surviving
// weights roulette by rand % total. On a pick the six counters increment
// (capped 0xff) and the picked counter resets to 1. No pick: type=-1,
// lookup=0, sound=None, volume=0x7f. Clock/rand/lookup are seams.
#[allow(clippy::too_many_arguments)]
pub fn v007f0610(st: &mut F0610, entries: &mut [Entry], now: u32, arg_value: Option<f32>,
                 gate_ok: bool, forced_index: usize, proc_speed: f32,
                 actor_pos: Pt, actor_cell: Option<(u8, u32, i32)>, actor_world: i32,
                 time_now: &dyn Fn() -> f32,
                 cell_override: Option<(Pt, Option<(u8, u32, i32)>, i32)>,
                 owner_pos: Option<(Pt, Option<(u8, u32, i32)>)>,
                 c: &F0610Consts, rand: &mut dyn FnMut() -> i32,
                 lookup: &dyn Fn(i32) -> f32, log: &mut Vec<String>) {
    log.push("clear_flag".into());
    log.push("precheck".into());
    if st.unk18 == 0.0 {
        if let Some(v) = arg_value { st.unk18 = v; }
        if st.unk18 == 0.0 { st.unk18 = c.arg_default; }
    }
    let cur = st.current_sound;
    if let (Some(cur_id), Some(last)) = (cur, st.last_sound) {
        if last != cur_id {
            st.sound_deadline = (c.timeout_mul * 1000) as u32 + now;
            st.last_sound = cur;
        }
    }
    if st.last_sound.is_some() && now > st.sound_deadline { st.last_sound = None; }
    if cur.is_some() { log.push(format!("sound_stop:{}", st.volume)); }
    log.push("reset".into());
    if now >= st.next_time {
        st.current_sound = None;
        st.volume = 0x7f;
        log.push("reselect_prep".into());
        let span = c.reroll_hi * 1000 - c.reroll_lo * 1000;
        st.next_time = (rand().rem_euclid(span.max(1)) + c.reroll_lo * 1000) as u32 + now;
    }
    let mut weights = [0i32; 6];
    if gate_ok {
        weights[forced_index] = 10;
    } else {
        for i in 0..6 { weights[i] = st.counters[i] as i32; }
        weights[1] = 0;
        if st.flag35 { weights[2] += 20; }
        if !st.flag36 { weights[2] -= 15; }
        if proc_speed > 0.0 { weights[5] = 0; }
    }
    let mut range = c.base_range;
    let (mut pos, mut cell) = (actor_pos, actor_cell);
    if let Some((p, cl, n)) = cell_override {
        pos = p; cell = cl;
        if n > 0 { range = n as f32; }
    }
    if let Some((p, cl)) = owner_pos { pos = p; cell = cl; }
    let ws = match cell { Some((_, _, w)) => w, None => actor_world };
    let outer = (range + c.outer_add) * (range + c.outer_add);
    let inner = range * range;
    let mut total = 0i32;
    for e in entries.iter_mut() {
        let mut w = weights[e.ty] * e.weight;
        if w <= 0 { w = 0; }
        log.push("actor_refresh".into());
        if let Some(key) = &e.key {
            if key.is_last { e.chosen = 0; continue; }
            if let (Some(ac), Some(kc)) = (cell, key.cell) {
                if (ac.0 & 1) != 0 || (kc.0 & 1) != 0 {
                    if ac.1 != kc.1 { continue; }
                } else if ws != kc.2 { continue; }
            } else if ws != match key.cell { Some((_, _, w)) => w, None => actor_world } { continue; }
            let is5 = e.ty == 5;
            let lim = if is5 { outer } else { inner };
            let d = key.pos.sub(pos);
            if d.dot(d) > lim { e.chosen = 0; continue; }
            if !key.active { e.chosen = 0; continue; }
            if is5 {
                if !key.proc_ok { e.chosen = 0; continue; }
                if key.los { e.chosen = 0; continue; }
            }
        }
        total += w;
        e.chosen = w;
    }
    if total > 0 {
        let mut r = rand() % total;
        let mut i = 0usize;
        while i < entries.len() {
            r -= entries[i].chosen;
            if r < 0 { break; }
            i += 1;
        }
        let sel = &entries[i.min(entries.len() - 1)];
        st.sel_type = sel.ty as i32;
        st.sel_sound = sel.key.as_ref().map(|k| k.id);
        let v = sel.key.as_ref().map(|k| k.sound_value).unwrap_or(-1);
        st.volume = if v < 0 { 0 } else { v as u8 };
        st.sel_lookup = lookup(st.sel_type);
        for j in 0..6 { if st.counters[j] < 0xff { st.counters[j] += 1; } }
        st.counters[st.sel_type as usize] = 1;
        if st.sel_sound.is_some() { log.push(format!("sound_start:{}", st.volume)); }
        st.stamp = time_now();
        return;
    }
    st.sel_type = -1;
    st.sel_lookup = 0.0;
    st.current_sound = None;
    st.sel_sound = None;
    st.volume = 0x7f;
    st.stamp = time_now();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn consts() -> F0610Consts {
        F0610Consts { arg_default: 3.0, timeout_mul: 1, reroll_hi: 2, reroll_lo: 1,
                      base_range: 10.0, outer_add: 5.0 }
    }
    fn run(st: &mut F0610, entries: &mut [Entry], randv: i32) {
        let mut log = Vec::new();
        let mut r = move || randv;
        v007f0610(st, entries, 0, None, false, 0, 0.0, Pt::default(), None, 0,
                  &|| 0.0, None, None, &consts(), &mut r, &|_| 0.0, &mut log);
    }
    #[test]
    fn t_f0610_weights() {
        // counters all zero except [2]=10; flag35 on, flag36 off:
        // w2 = 10 + 20 - 15 = 15; entry weight 1 -> chosen 15.
        let mut st = F0610::default(); st.counters = [0, 0, 10, 0, 0, 0];
        st.flag35 = true; st.flag36 = false; st.next_time = u32::MAX;
        let mut e = [Entry { ty: 2, weight: 1, key: None, chosen: 0 }];
        run(&mut st, &mut e, 0);
        assert_eq!(e[0].chosen, 15);
        assert_eq!(st.sel_type, 2);
    }
    #[test]
    fn t_f0610_roulette() {
        let mut st = F0610::default(); st.counters = [10, 0, 0, 0, 0, 0]; st.next_time = u32::MAX;
        let mut e = [Entry { ty: 0, weight: 0, key: None, chosen: 0 },
                     Entry { ty: 0, weight: 1, key: None, chosen: 0 }];
        // chosen = [0, 10], total 10, rand 25 -> r=5; 5-0=5, 5-10<0 -> idx 1
        run(&mut st, &mut e, 25);
        assert_eq!(st.sel_type, 0);
        assert_eq!(st.counters[0], 1); // picked counter reset to 1
    }
    #[test]
    fn t_f0610_none() {
        let mut st = F0610::default(); st.next_time = u32::MAX;
        let mut e = [Entry { ty: 0, weight: 0, key: None, chosen: 0 }];
        run(&mut st, &mut e, 0);
        assert_eq!(st.sel_type, -1);
        assert_eq!(st.volume, 0x7f);
        assert_eq!(st.sel_lookup, 0.0);
    }
}
