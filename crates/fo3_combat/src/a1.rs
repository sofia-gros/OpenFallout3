//! 0x007923d0 candidate scan tick; 0x00790d80 actor score scan.
use crate::Id;

pub struct ScanMgr {
    pub actors: Vec<Id>,
    pub timer: f32,
}

pub trait ScanHost {
    fn actor_present(&mut self, a: Id) -> bool; // array slot non-null
    fn actor_v100(&mut self, a: Id) -> bool;
    fn actor_flag_bit21(&mut self, a: Id) -> bool; // (field+0x08 >> 21) & 1
    fn actor_unk_fc(&mut self, a: Id) -> i32;
    fn actor_proc(&mut self, a: Id) -> Id;
    fn proc_unk28(&mut self, p: Id) -> i32;
    fn proc_v608(&mut self, p: Id) -> bool;
    fn actor_v160(&mut self, a: Id) -> bool;
    fn actor_f8d40(&mut self, a: Id) -> bool;
    fn actor_f7d80(&mut self, a: Id, x: i32) -> bool;
    fn proc_score(&mut self, p: Id) -> f32; // v04ac slot
    fn actor_extra_ref(&mut self, a: Id) -> Id;
    fn extra_check(&mut self, e: Id) -> bool; // 0x00645c20
    fn crowded_global(&mut self) -> bool; // seam byte 0x0107a0f2
    fn seam_timer_crowded(&mut self) -> f32;
    fn seam_timer_calm(&mut self) -> f32;
    fn seam_min_cand_crowded(&mut self) -> u32;
    fn seam_min_cand_calm(&mut self) -> u32;
    fn seam_min_active_crowded(&mut self) -> u32;
    fn seam_min_active_calm(&mut self) -> u32;
    fn seam_best_init(&mut self) -> f32;
    fn start_procedure(&mut self, a: Id); // 0x0072fe50 via proc
}

// 0x007923d0
pub fn scan_tick<H: ScanHost>(m: &mut ScanMgr, h: &mut H, delta: f32) {
    let t = m.timer - delta;
    m.timer = t;
    if t <= 0.0 {
        let mut n_cand: u32 = 0;
        let mut n_active: u32 = 0;
        let mut list: Vec<Id> = Vec::new();
        let mut i = 0usize;
        while i < m.actors.len() {
            // canon re-reads the count field each iteration; Vec len is the model
            let actor = m.actors[i];
            i += 1;
            if !h.actor_present(actor) {
                continue;
            }
            if !h.actor_v100(actor) || h.actor_flag_bit21(actor) {
                continue;
            }
            n_active += 1;
            if h.actor_unk_fc(actor) != 2 {
                continue;
            }
            let proc = h.actor_proc(actor);
            if proc == 0 || h.proc_unk28(proc) != 0 {
                continue;
            }
            if h.proc_v608(proc) {
                continue;
            }
            if h.actor_v160(actor) || h.actor_f8d40(actor) || h.actor_f7d80(actor, 0) {
                continue;
            }
            if h.proc_score(proc) < 0.0 {
                let extra = h.actor_extra_ref(actor);
                if extra == 0 || h.extra_check(extra) {
                    n_cand += 1;
                    list.push(actor);
                }
            }
        }
        let mut crowded = h.crowded_global();
        if n_active < 25 {
            crowded = false;
        }
        m.timer = if crowded { h.seam_timer_crowded() } else { h.seam_timer_calm() };
        let min_cand = if crowded { h.seam_min_cand_crowded() } else { h.seam_min_cand_calm() };
        let min_active = if crowded { h.seam_min_active_crowded() } else { h.seam_min_active_calm() };
        if n_cand >= min_cand && n_active >= min_active {
            if crowded {
                for &a in &list {
                    if n_cand < min_cand {
                        break;
                    }
                    h.start_procedure(a);
                    n_cand -= 1;
                }
            } else {
                let mut best = h.seam_best_init();
                let mut best_actor: Id = 0;
                for &a in &list {
                    let pa = h.actor_proc(a);
                    // canon calls the score twice here (compare, then assign)
                    if best_actor == 0 || h.proc_score(pa) < best {
                        best_actor = a;
                        best = h.proc_score(pa);
                    }
                }
                if best_actor != 0 {
                    h.start_procedure(best_actor);
                }
            }
        }
        // list destroyed here in canon
    }
}

pub struct ScoreMgr {
    pub refs: Vec<Id>,
}

pub trait ScoreHost {
    fn ref_present(&mut self, r: Id) -> bool;
    fn ref_v100(&mut self, r: Id) -> bool;
    fn ref_v22c(&mut self, r: Id, x: i32) -> bool;
    fn ref_flag_bit11(&mut self, r: Id) -> bool; // (field+0x08 >> 11) & 1
    fn ref_unk_fc(&mut self, r: Id) -> i32;
    fn player(&mut self) -> Id;
    fn player_flag5cc(&mut self) -> bool;
    fn set_player_flag5cc(&mut self, v: i32);
    fn set_player_flag584(&mut self, v: i32);
    fn dist(&mut self, a: Id, b: Id) -> f32; // 0x004edbf0
    fn seam_detect_range(&mut self) -> f32;
    fn ref_unk_f8(&mut self, r: Id) -> i32;
    fn ref_f6ff0(&mut self, r: Id) -> bool;
    fn ref_owner(&mut self, r: Id) -> Id; // v41c slot
    fn owner_field_c0(&mut self, o: Id) -> Id;
    fn owner_f99540(&mut self, o: Id) -> bool;
    fn ref_f55f0(&mut self, r: Id) -> Id;
    fn proc_score180(&mut self, r: Id, actor: Id) -> i32; // proc v2d0 slot
    fn ref_f10630(&mut self, r: Id, other: Id, out: &mut i32) -> bool;
    fn build_seen_list(&mut self, actor: Id) -> Vec<Id>; // 0x00790c60
}

// 0x00790d80
pub fn score_scan<H: ScoreHost>(m: &ScoreMgr, h: &mut H, actor: Id, skip: bool) -> i32 {
    let player = h.player();
    h.set_player_flag5cc(0);
    let mut score: i32 = -100;
    let mut best: i32 = i32::MAX;
    for &o in &m.refs {
        let r = if h.ref_present(o) && h.ref_v100(o) { o } else { 0 };
        let mut found = false;
        if !skip && r != 0 {
            let list = h.build_seen_list(actor);
            for item in list {
                if item == r {
                    found = true;
                    break;
                }
            }
        }
        if !found
            && r != 0
            && !h.ref_v22c(r, 0)
            && !h.ref_flag_bit11(r)
            && h.ref_unk_fc(r) != 3
        {
            if actor == player && !h.player_flag5cc() {
                let f = h.dist(actor, r);
                if f <= h.seam_detect_range() {
                    h.set_player_flag5cc(1);
                }
            }
            if h.ref_unk_f8(r) != 0 || h.ref_f6ff0(r) {
                if h.ref_unk_f8(r) != 0 {
                    let owner = h.ref_owner(r);
                    if owner != 0 && h.owner_field_c0(owner) == actor && !h.owner_f99540(owner) {
                        return 100;
                    }
                }
                if h.ref_f6ff0(r) && h.ref_f55f0(r) == player {
                    return 100;
                }
            }
            score = h.proc_score180(r, actor);
            if score == i32::MAX {
                score = 0;
            } else {
                let mut call = true;
                if score > 100 {
                    score = 100;
                } else if score < -100 {
                    score = -100;
                    call = false;
                } else if score <= 0 {
                    call = false;
                }
                if call {
                    let mut out = 0i32;
                    if h.ref_f10630(r, player, &mut out) {
                        h.set_player_flag584(1);
                    }
                }
            }
        }
        if best == i32::MAX || best < score {
            best = score;
        }
    }
    if best == i32::MAX {
        best = 0;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Mock {
        v100: HashMap<Id, bool>,
        fc: HashMap<Id, i32>,
        proc: HashMap<Id, Id>,
        score: HashMap<Id, f32>,
        started: Vec<Id>,
        crowded: bool,
    }
    impl ScanHost for Mock {
        fn actor_present(&mut self, a: Id) -> bool { a != 0 }
        fn actor_v100(&mut self, a: Id) -> bool { *self.v100.get(&a).unwrap_or(&true) }
        fn actor_flag_bit21(&mut self, _a: Id) -> bool { false }
        fn actor_unk_fc(&mut self, a: Id) -> i32 { *self.fc.get(&a).unwrap_or(&2) }
        fn actor_proc(&mut self, a: Id) -> Id { *self.proc.get(&a).unwrap_or(&100) }
        fn proc_unk28(&mut self, _p: Id) -> i32 { 0 }
        fn proc_v608(&mut self, _p: Id) -> bool { false }
        fn actor_v160(&mut self, _a: Id) -> bool { false }
        fn actor_f8d40(&mut self, _a: Id) -> bool { false }
        fn actor_f7d80(&mut self, _a: Id, _x: i32) -> bool { false }
        fn proc_score(&mut self, p: Id) -> f32 { *self.score.get(&p).unwrap_or(&-2.0) }
        fn actor_extra_ref(&mut self, _a: Id) -> Id { 0 }
        fn extra_check(&mut self, _e: Id) -> bool { false }
        fn crowded_global(&mut self) -> bool { self.crowded }
        fn seam_timer_crowded(&mut self) -> f32 { 9.0 }
        fn seam_timer_calm(&mut self) -> f32 { 7.0 }
        fn seam_min_cand_crowded(&mut self) -> u32 { 2 }
        fn seam_min_cand_calm(&mut self) -> u32 { 1 }
        fn seam_min_active_crowded(&mut self) -> u32 { 25 }
        fn seam_min_active_calm(&mut self) -> u32 { 1 }
        fn seam_best_init(&mut self) -> f32 { 1.0e30 }
        fn start_procedure(&mut self, a: Id) { self.started.push(a); }
    }

    #[test]
    fn tick_timer_positive() {
        let mut m = ScanMgr { actors: vec![1], timer: 5.0 };
        let mut h = Mock::default();
        scan_tick(&mut m, &mut h, 1.0);
        assert_eq!(m.timer, 4.0);
        assert!(h.started.is_empty());
    }

    #[test]
    fn tick_scan_best() {
        let mut m = ScanMgr { actors: vec![1], timer: 0.0 };
        let mut h = Mock::default();
        scan_tick(&mut m, &mut h, 1.0);
        assert_eq!(h.started, vec![1]);
        assert_eq!(m.timer, 7.0);
    }

    #[test]
    fn tick_crowded_min() {
        let mut actors: Vec<Id> = (1..=25).collect();
        actors.push(26);
        let mut m = ScanMgr { actors, timer: 0.0 };
        let mut h = Mock::default();
        h.crowded = true;
        // canon stops when nCand < minCand: starts 26-2+1 = 25 times
        scan_tick(&mut m, &mut h, 1.0);
        assert_eq!(h.started.len(), 25);
        assert_eq!(m.timer, 9.0);
    }

    #[derive(Default)]
    struct SMock {
        fc: HashMap<Id, i32>,
        f8: HashMap<Id, i32>,
        owner: HashMap<Id, Id>,
        pscore: HashMap<Id, i32>,
        rel: bool,
        flag584: i32,
        flag5cc: i32,
    }
    impl ScoreHost for SMock {
        fn ref_present(&mut self, r: Id) -> bool { r != 0 }
        fn ref_v100(&mut self, _r: Id) -> bool { true }
        fn ref_v22c(&mut self, _r: Id, _x: i32) -> bool { false }
        fn ref_flag_bit11(&mut self, _r: Id) -> bool { false }
        fn ref_unk_fc(&mut self, r: Id) -> i32 { *self.fc.get(&r).unwrap_or(&0) }
        fn player(&mut self) -> Id { 999 }
        fn player_flag5cc(&mut self) -> bool { self.flag5cc != 0 }
        fn set_player_flag5cc(&mut self, v: i32) { self.flag5cc = v; }
        fn set_player_flag584(&mut self, v: i32) { self.flag584 = v; }
        fn dist(&mut self, _a: Id, _b: Id) -> f32 { 10.0 }
        fn seam_detect_range(&mut self) -> f32 { 100.0 }
        fn ref_unk_f8(&mut self, r: Id) -> i32 { *self.f8.get(&r).unwrap_or(&0) }
        fn ref_f6ff0(&mut self, _r: Id) -> bool { false }
        fn ref_owner(&mut self, r: Id) -> Id { *self.owner.get(&r).unwrap_or(&0) }
        fn owner_field_c0(&mut self, _o: Id) -> Id { 555 }
        fn owner_f99540(&mut self, _o: Id) -> bool { false }
        fn ref_f55f0(&mut self, _r: Id) -> Id { 0 }
        fn proc_score180(&mut self, r: Id, _a: Id) -> i32 { *self.pscore.get(&r).unwrap_or(&0) }
        fn ref_f10630(&mut self, _r: Id, _o: Id, _out: &mut i32) -> bool { self.rel }
        fn build_seen_list(&mut self, _a: Id) -> Vec<Id> { vec![] }
    }

    #[test]
    fn score_stale_best() {
        let m = ScoreMgr { refs: vec![1] };
        let mut h = SMock::default();
        h.fc.insert(1, 3); // rejected: unkFC == 3
        let best = score_scan(&m, &mut h, 555, false);
        assert_eq!(best, -100);
    }

    #[test]
    fn score_return_100() {
        let m = ScoreMgr { refs: vec![1] };
        let mut h = SMock::default();
        h.f8.insert(1, 1);
        h.owner.insert(1, 77);
        let best = score_scan(&m, &mut h, 555, false);
        assert_eq!(best, 100);
    }

    #[test]
    fn score_clamp_call() {
        let m = ScoreMgr { refs: vec![1] };
        let mut h = SMock::default();
        h.pscore.insert(1, 50);
        h.rel = true;
        let best = score_scan(&m, &mut h, 555, false);
        assert_eq!(best, 50);
        assert_eq!(h.flag584, 1);
    }
}
