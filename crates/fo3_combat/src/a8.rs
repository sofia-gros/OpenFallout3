//! 0x00781080 group merge / pending cleanup.
use crate::{Id, V3};

#[derive(Clone, Default)]
pub struct Group {
    pub members: Vec<Id>,
    pub states: Vec<Id>,
}

#[derive(Default)]
pub struct MergeState {
    pub self_actor: Id,
    pub self_group: Option<usize>,
    pub groups: Vec<Group>,
    pub pending_flag: bool,
}

pub trait MergeHost {
    fn queue_pending(&mut self) -> Option<Vec<Option<Id>>>; // 0x00790390 with seam float; None = null list
    fn queue_second(&mut self) -> Vec<Id>; // 0x0078bd80 list items
    fn player(&mut self) -> Id;
    fn actor_active(&mut self, a: Id) -> bool;
    fn make_group(&mut self) -> usize; // groups seam 0x007a7d70; returns new group index
    fn group_copy_from(&mut self, dst: usize, src: usize); // 0x007a1ca0
    fn group_accepts(&mut self, g: usize, a: Id) -> bool; // 0x007a3d70
    fn group_add(&mut self, g: usize, a: Id); // 0x007a1c20
    fn group_add_b(&mut self, g: usize, a: Id); // 0x007a3db0
    fn relation(&mut self, a: Id, b: Id, out: &mut i32) -> bool; // 0x00710630 (b,0,&rel,true)
    fn actor_f03b50(&mut self, a: Id) -> bool;
    fn actor_notify0(&mut self, a: Id);
    fn actor_position(&mut self, a: Id) -> V3;
    fn entry_destroy(&mut self, e: Id); // 0x007eacc0 + heap free
    fn dispatch(&mut self, nearest: Id, this: Id); // 0x0079cbc0 (nearest, self, 2, 11, 1, 0)
    fn actor_form(&mut self, a: Id) -> Id; // 0x00766020
    fn form_process(&mut self, form: Id, a: Id);
    fn entry_notify(&mut self, a: Id, e: Id); // 0x00703a50
    fn actor_set_group(&mut self, a: Id, g: usize);
    fn group_remove_member(&mut self, g: usize, a: Id); // 0x0079ef00
    fn seam_best_init(&mut self) -> f32;
}

// pending entry actor lookup is via host state in canon; entries are actor ids here
// 0x00781080
pub fn group_merge<H: MergeHost>(s: &mut MergeState, h: &mut H) -> i32 {
    let mut result: i32 = 0;
    let mut pending = match h.queue_pending() {
        None => return 0,
        Some(p) => p,
    };
    let player = h.player();
    let old = s.self_group;
    let _old_count = old.map(|g| s.groups[g].members.len()).unwrap_or(0);
    let mut eligible = 0usize;
    if let Some(g) = old {
        for &a in &s.groups[g].members.clone() {
            if a != player && !h.actor_active(a) {
                eligible += 1;
            }
        }
    }
    let mut temporary: Option<usize> = None;
    if eligible > 0 {
        let t = h.make_group();
        if let Some(g) = old {
            h.group_copy_from(t, g);
        }
        temporary = Some(t);
    }
    let group_count = s.groups.len();
    for cand in 0..group_count {
        if Some(cand) == old || Some(cand) == temporary {
            continue;
        }
        if !h.group_accepts(cand, s.self_actor) {
            continue;
        }
        let mut compatible = true;
        let candidate_count = s.groups[cand].members.len();
        let cand_members = s.groups[cand].members.clone();
        let mut rejected = false;
        for &a in &cand_members {
            let mut relation = 0i32;
            if h.relation(a, s.self_actor, &mut relation) {
                rejected = true;
                break;
            }
            if compatible && eligible > 0 {
                if let Some(g) = old {
                    for &b in &s.groups[g].members.clone() {
                        if b == player || h.actor_active(b) {
                            continue;
                        }
                        let mut r2 = 0i32;
                        if h.relation(a, b, &mut r2) || h.relation(b, a, &mut r2) {
                            compatible = false;
                            break;
                        }
                    }
                }
            }
        }
        if rejected {
            continue;
        }
        let mut best = h.seam_best_init();
        let mut nearest: Id = 0;
        let position = h.actor_position(s.self_actor);
        if let Some(g) = old {
            for &a in &s.groups[g].members.clone() {
                if !compatible && !h.actor_active(a) && a != player {
                    if let Some(t) = temporary {
                        h.group_add_b(t, a);
                    }
                } else {
                    h.group_add(cand, a);
                }
            }
        } else {
            h.group_add(cand, s.self_actor);
        }
        let state_actors = s.groups[cand].states.clone();
        let mut si = 0usize;
        while si < state_actors.len() {
            let a = state_actors[si];
            if a != 0 && h.actor_active(a) && !h.actor_f03b50(a) {
                h.group_add(cand, a);
                h.actor_notify0(a);
                // canon --i: re-examine same index; model by not advancing
                // (host add does not change the state snapshot; advance to avoid infinite loop
                //  only when the actor would repeat — canon removes it from states via add)
                si += 1;
            } else {
                si += 1;
            }
        }
        for mi in 0..candidate_count {
            result += 1;
            let a = cand_members[mi];
            if let Some(g) = old {
                h.group_add(g, a);
            }
            if compatible {
                if let Some(t) = temporary {
                    h.group_add(t, a);
                }
            }
            let delta = position.sub(h.actor_position(a));
            let distance = delta.sq_len();
            if distance < best {
                best = distance;
                nearest = a;
            }
            // pending cleanup for actor a
            let mut idx = 0usize;
            let mut prev: Option<usize> = None;
            while idx < pending.len() && (idx + 1 < pending.len() || pending[idx].is_some()) {
                let entry = pending[idx];
                let remove = match entry {
                    None => true,
                    Some(e) => {
                        if e == a {
                            h.entry_destroy(e);
                            true
                        } else {
                            false
                        }
                    }
                };
                if remove {
                    match prev {
                        None => {
                            pending.remove(idx);
                        }
                        Some(_) => {
                            pending.remove(idx);
                        }
                    }
                } else {
                    prev = Some(idx);
                    idx += 1;
                }
            }
        }
        if nearest != 0 {
            h.dispatch(nearest, s.self_actor);
        }
    }
    for item in h.queue_second() {
        if item != 0 {
            let form = h.actor_form(item);
            h.form_process(form, item);
        }
    }
    s.pending_flag = false;
    for e in pending.iter().flatten() {
        h.entry_notify(*e, *e);
    }
    if let Some(t) = temporary {
        let members = s.groups[t].members.clone();
        for &a in &members {
            h.actor_set_group(a, t);
            if let Some(g) = old {
                h.group_remove_member(g, a);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        pending: Option<Vec<Option<Id>>>,
        dispatched: Vec<Id>,
        added: Vec<(usize, Id)>,
    }
    impl MergeHost for Mock {
        fn queue_pending(&mut self) -> Option<Vec<Option<Id>>> { self.pending.clone() }
        fn queue_second(&mut self) -> Vec<Id> { vec![] }
        fn player(&mut self) -> Id { 999 }
        fn actor_active(&mut self, _a: Id) -> bool { false }
        fn make_group(&mut self) -> usize { 2 }
        fn group_copy_from(&mut self, _d: usize, _s: usize) {}
        fn group_accepts(&mut self, _g: usize, _a: Id) -> bool { true }
        fn group_add(&mut self, g: usize, a: Id) { self.added.push((g, a)); }
        fn group_add_b(&mut self, _g: usize, _a: Id) {}
        fn relation(&mut self, _a: Id, _b: Id, _o: &mut i32) -> bool { false }
        fn actor_f03b50(&mut self, _a: Id) -> bool { false }
        fn actor_notify0(&mut self, _a: Id) {}
        fn actor_position(&mut self, _a: Id) -> V3 { V3::default() }
        fn entry_destroy(&mut self, _e: Id) {}
        fn dispatch(&mut self, n: Id, _t: Id) { self.dispatched.push(n); }
        fn actor_form(&mut self, _a: Id) -> Id { 0 }
        fn form_process(&mut self, _f: Id, _a: Id) {}
        fn entry_notify(&mut self, _a: Id, _e: Id) {}
        fn actor_set_group(&mut self, _a: Id, _g: usize) {}
        fn group_remove_member(&mut self, _g: usize, _a: Id) {}
        fn seam_best_init(&mut self) -> f32 { 1.0e30 }
    }

    #[test]
    fn group_no_pending() {
        let mut s = MergeState::default();
        let mut h = Mock::default();
        assert_eq!(group_merge(&mut s, &mut h), 0);
    }

    #[test]
    fn group_merge_basic() {
        let mut s = MergeState {
            self_actor: 1,
            self_group: Some(0),
            groups: vec![
                Group { members: vec![7], states: vec![] },
                Group { members: vec![8, 9], states: vec![] },
                Group::default(),
            ],
            pending_flag: true,
        };
        let mut h = Mock::default();
        h.pending = Some(vec![Some(8)]);
        let r = group_merge(&mut s, &mut h);
        assert_eq!(r, 2); // candidate member count
        assert_eq!(h.dispatched, vec![8]); // nearest = first at distance 0 < init, second equal not <
    }
}
