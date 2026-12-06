//! Group 1J: dialogue gate (0x0079cbc0), actor partition (0x00791a20), search-area finalize (0x0079fdb0).
use crate::Id;
use crate::g1d::P3;
// ---------- 0x0079cbc0 dialogue gate ----------
pub struct DialogueOut {
    pub allowed: bool,
}
pub trait DialogueHost {
    fn global_mute(&self) -> bool; // global 0x0108c7e8
    fn speaker_is_actor(&mut self, s: Id) -> bool;
    fn speaker_input(&mut self, s: Id) -> Id; // GetInput when context null
    fn context_group(&self, c: Id) -> Id;
    fn context_combat(&self, c: Id) -> Id;
    fn timer_delay(&self, kind: u8) -> (f32, f32); // (started, delay) for chosen timer; kind: 0 greet,1 bye,2 combat,3 idle,4 slot
    fn now_global(&self) -> f32; // global 0x0108cba0
    fn speaker_state(&self, s: Id) -> i32;
    fn speaker_rank(&mut self, s: Id) -> i32; // 0x007650b0, truthy rejects
    fn process_blocked(&mut self, s: Id) -> bool;
    fn process_action(&mut self, s: Id) -> i32; // GetAction kind, -1 none
    fn process_primary(&mut self, s: Id) -> i32; // GetPrimaryAction kind, -1 none
    fn speaker_busy(&mut self, s: Id) -> bool;
    fn player(&self) -> Id;
    fn player_field58c(&self) -> bool;
    fn random_range(&mut self, pair: u8) -> f32; // setting-pair random via 0x0044a330 (seam pair index)
    fn timer_set(&mut self, kind: u8, now: f32, delay: f32);
    fn pick_listener(&mut self, s: Id, ctx: Id) -> Id; // closest-candidate scan (canon loop, seam-compressed)
    fn topic_for(&mut self, ty: i32, sub: i32) -> Id; // free call 0x00563cf0
    fn player_speak_path(&mut self, s: Id, topic: Id) -> bool; // item fetch/play chain; true when item handled
    fn speak_direct(&mut self, s: Id, listener: Id, topic: Id) -> bool; // Speak(...)
    fn process_say(&mut self, s: Id, topic: Id); // process Say(...)
}
/// Faithful port of 0x0079cbc0 (control flow; setting pairs are seams).
pub fn dialogue_gate<H: DialogueHost>(
    h: &mut H,
    speaker: Id,
    mut context: Id,
    ty: i32,
    subtype: i32,
    other: Id,
    force: bool,
) -> bool {
    let _ = other;
    if h.global_mute() {
        return false;
    }
    if !h.speaker_is_actor(speaker) {
        return false;
    }
    if context == 0 {
        context = h.speaker_input(speaker);
    }
    let mut timer_kind: Option<u8> = None;
    if context != 0 {
        if ty == 2 {
            timer_kind = match subtype {
                0 | 1 => Some(0),
                4 => Some(1),
                5 => Some(2),
                3 => Some(3),
                _ => None,
            };
        } else if ty == 4 {
            timer_kind = Some(4);
        }
    }
    if let Some(k) = timer_kind {
        let (started, delay) = h.timer_delay(k);
        if !(h.now_global() - started > delay) {
            return false;
        }
    }
    if h.speaker_state(speaker) == 3 || h.speaker_rank(speaker) != 0 {
        return false;
    }
    let mut direct = true;
    if !force {
        if h.process_blocked(speaker) || h.process_action(speaker) != -1 {
            return false;
        }
        if h.process_primary(speaker) == 28 {
            return false;
        }
        if h.process_action(speaker) == 28 || h.process_action(speaker) == 26 {
            return false;
        }
        if speaker == h.player() && h.player_field58c() {
            return false;
        }
    } else if h.speaker_busy(speaker) {
        direct = false;
    } else if h.process_action(speaker) == 26 {
        direct = false;
    }
    if let Some(k) = timer_kind {
        let pair = match (ty, subtype) {
            (2, 0) | (2, 1) => 0,
            (2, 4) => 1,
            (2, 5) => 2,
            (2, 3) => 3,
            (4, x) if (0..=1).contains(&x) => 4,
            (4, _) => 5,
            _ => 0,
        };
        let delay = h.random_range(pair);
        h.timer_set(k, h.now_global(), delay);
    }
    let mut listener = 0;
    if direct && context != 0 {
        listener = h.pick_listener(speaker, context);
    }
    if listener == 0 {
        listener = speaker;
    }
    let topic = h.topic_for(ty, subtype);
    if topic == 0 {
        return false;
    }
    if speaker == h.player() {
        h.player_speak_path(speaker, topic);
    } else if direct {
        if h.speak_direct(speaker, listener, topic) {
            return true;
        }
    } else {
        h.process_say(speaker, topic);
        return true;
    }
    false
}
// ---------- 0x00791a20 ----------
pub trait PartitionHost {
    fn is_actor(&mut self, a: Id) -> bool;
    fn is_excluded(&mut self, a: Id) -> bool; // 0x004e6b10, negated in canon
    fn distance_to_player(&mut self, a: Id) -> f32; // 0x004edbf0(player,0,0)
    fn delete_actor(&mut self, a: Id);
    fn has_flag87(&mut self, a: Id) -> bool; // Unk_87()
    fn name_of(&mut self, a: Id) -> u32; // 0x004f5730 (opaque name id)
    fn names_equal(&self, a: u32, b: u32) -> bool; // CompareNames791, negated in canon branch
    fn list_clear(&mut self, which: u8); // 0x006c8220 + delete for both lists at the end
}
/// Faithful port of 0x00791a20. Lists i (near) / h (far) preserve canon order:
/// appends go to the head (canon list insert), iteration follows list order.
pub fn partition_actors<H: PartitionHost>(h: &mut H, actors: &[Id], mode: i32) -> Vec<Id> {
    let mut near: Vec<Id> = Vec::new();
    let mut far: Vec<Id> = Vec::new();
    let mut deleted: Vec<Id> = Vec::new();
    let mut f = 0usize;
    let mut data: Vec<Id> = actors.to_vec();
    while f < data.len() {
        let p = data[f];
        if p != 0 && h.is_actor(p) && !h.is_excluded(p) {
            if mode != 2 {
                if h.distance_to_player(p) > 3000.0 {
                    far.insert(0, p);
                } else {
                    near.insert(0, p);
                }
            } else {
                h.delete_actor(p);
                deleted.push(p);
                data.remove(f);
                f = 0;
                continue;
            }
        }
        f += 1;
    }
    if mode == 1 {
        let (primary, primary_is_near) = if far.is_empty() { (near.clone(), true) } else { (far.clone(), false) };
        let mut primary = primary;
        while let Some(p) = primary.first().copied() {
            primary.remove(0);
            if h.has_flag87(p) && !primary_is_near {
                let mut q = near.clone();
                let mut qi = 0usize;
                while qi < q.len() {
                    let a = q[qi];
                    let (na, np) = (h.name_of(a), h.name_of(p));
                    if !h.names_equal(na, np) {
                        near.retain(|&x| x != a);
                        q.retain(|&x| x != a);
                        h.delete_actor(a);
                        deleted.push(a);
                        q = near.clone();
                        qi = 0;
                    } else {
                        qi += 1;
                    }
                }
            }
            h.delete_actor(p);
            deleted.push(p);
        }
    } else if mode == 0 {
        for p in far.clone() {
            h.delete_actor(p);
            deleted.push(p);
        }
    }
    h.list_clear(0);
    h.list_clear(1);
    deleted
}
// ---------- 0x0079fdb0 ----------
pub struct SearchPoint {
    pub pos: P3,
    pub cell: Id,
    pub cell_kind_ok: bool, // cell byte +4 == 0x39
}
pub trait SearchHost {
    fn setting_pair(&mut self, point: &SearchPoint, group_flag: bool) -> (f32, f32); // 0x0079e480 via table 0x00f6fc80 (seams)
    fn group_flag(&self) -> bool; // field +0xD0 >= 2
    fn record_weight(&mut self, r: Id) -> f32;
    fn record_point(&self, r: Id) -> SearchPoint;
    fn dist_sq(&self, a: &SearchPoint, b: &SearchPoint) -> f32; // 0x004c0dc0
    fn ref_rank(&mut self, r: Id) -> i32; // 0x007650b0
    fn ref_point(&mut self, r: Id) -> SearchPoint; // 0x004eea80
    fn set_center(&mut self, pos: P3, cell: Id);
    fn set_selected(&mut self, pos: P3);
    fn set_radius(&mut self, max_dist: f32, lower: f32, upper: f32);
    fn set_radius_direct(&mut self, v: f32);
    fn center(&self) -> SearchPoint;
    fn best_weight_init(&self) -> f32; // global 0x00db7260 (seam)
}
/// Faithful port of 0x0079fdb0.
pub fn finalize_search_area<H: SearchHost>(h: &mut H, records: &[Id], references: &[Id]) {
    let count = records.len();
    if count > 0 {
        if count > 1 {
            let mut best_weight = h.best_weight_init();
            let mut best_index = 0usize;
            for (i, &r) in records.iter().enumerate() {
                let w = h.record_weight(r);
                if w > best_weight {
                    best_weight = w;
                    best_index = i;
                }
            }
            let best = h.record_point(records[best_index]);
            let (lower, upper) = h.setting_pair(&best, h.group_flag());
            let mut sum = P3::default();
            let mut weight_sum = 0.0f32;
            for &r in records {
                let rp = h.record_point(r);
                let radius_sq = (upper as f64) * (upper as f64);
                if !(h.dist_sq(&best, &rp) as f64 > radius_sq) {
                    let w = h.record_weight(r);
                    sum = sum.add(rp.pos.mul(w));
                    weight_sum += w;
                }
            }
            sum = sum.mul(1.0 / weight_sum);
            h.set_center(sum, best.cell);
            h.set_selected(best.pos);
            let center = h.center();
            let mut max_dist = 0.0f32;
            for &r in records {
                let rp = h.record_point(r);
                if rp.cell == center.cell {
                    let d = h.dist_sq(&center, &rp);
                    if d > max_dist {
                        max_dist = d;
                        if d > upper * upper {
                            break;
                        }
                    }
                }
            }
            h.set_radius(max_dist, lower, upper);
        } else {
            let p = h.record_point(records[0]);
            h.set_center(p.pos, p.cell);
            h.set_selected(p.pos);
            let (lower, _upper) = h.setting_pair(&p, h.group_flag());
            h.set_radius_direct(lower);
        }
        return;
    }
    if h.center().cell != 0 {
        return;
    }
    let count = references.len();
    if count > 1 {
        let mut best_rank = 4i32;
        let mut best: Id = 0;
        for &r in references {
            let rank = h.ref_rank(r);
            if rank < best_rank {
                best_rank = rank;
                best = r;
            }
        }
        let selected_point = h.ref_point(best);
        let (lower, upper) = h.setting_pair(&selected_point, h.group_flag());
        let mut sum = P3::default();
        let mut included = 0u32;
        for &r in references {
            let radius_sq = (upper as f64) * (upper as f64);
            let point = h.ref_point(r);
            if !(h.dist_sq(&selected_point, &point) as f64 > radius_sq) {
                sum = sum.add(point.pos);
                included += 1;
            }
        }
        sum = sum.mul(1.0 / included as f32);
        h.set_center(sum, selected_point.cell);
        h.set_selected(selected_point.pos);
        let center = h.center();
        let mut max_dist = 0.0f32;
        for &r in references {
            let point = h.ref_point(r);
            if point.cell == center.cell {
                let d = h.dist_sq(&center, &point);
                if d > max_dist {
                    max_dist = d;
                    if d > upper * upper {
                        break;
                    }
                }
            }
        }
        h.set_radius(max_dist, lower, upper);
    } else {
        let p = h.ref_point(references[0]);
        h.set_center(p.pos, p.cell);
        h.set_selected(p.pos);
        let (lower, _u) = h.setting_pair(&p, h.group_flag());
        h.set_radius_direct(lower);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dialogue_muted() {
        struct DH;
        impl DialogueHost for DH {
            fn global_mute(&self) -> bool { true }
            fn speaker_is_actor(&mut self, _s: Id) -> bool { true }
            fn speaker_input(&mut self, _s: Id) -> Id { 0 }
            fn context_group(&self, _c: Id) -> Id { 0 }
            fn context_combat(&self, _c: Id) -> Id { 0 }
            fn timer_delay(&self, _k: u8) -> (f32, f32) { (0.0, 0.0) }
            fn now_global(&self) -> f32 { 0.0 }
            fn speaker_state(&self, _s: Id) -> i32 { 0 }
            fn speaker_rank(&mut self, _s: Id) -> i32 { 0 }
            fn process_blocked(&mut self, _s: Id) -> bool { false }
            fn process_action(&mut self, _s: Id) -> i32 { -1 }
            fn process_primary(&mut self, _s: Id) -> i32 { -1 }
            fn speaker_busy(&mut self, _s: Id) -> bool { false }
            fn player(&self) -> Id { 99 }
            fn player_field58c(&self) -> bool { false }
            fn random_range(&mut self, _p: u8) -> f32 { 0.0 }
            fn timer_set(&mut self, _k: u8, _n: f32, _d: f32) {}
            fn pick_listener(&mut self, _s: Id, _c: Id) -> Id { 0 }
            fn topic_for(&mut self, _t: i32, _s: i32) -> Id { 0 }
            fn player_speak_path(&mut self, _s: Id, _t: Id) -> bool { false }
            fn speak_direct(&mut self, _s: Id, _l: Id, _t: Id) -> bool { false }
            fn process_say(&mut self, _s: Id, _t: Id) {}
        }
        assert!(!dialogue_gate(&mut DH, 1, 0, 2, 0, 0, false));
    }
}
