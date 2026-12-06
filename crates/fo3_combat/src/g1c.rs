//! Group 1C: temp-effect lists (0x007944b0 detach-by-owner, 0x00794740 update,
//! 0x00794950 parallel update) and nearby-ref query (0x00793d30).

use crate::Id;

// Shared intrusive-list model: node 0 is the list head object itself (canon m_58 / m_60).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FxNode {
    pub item: Id, // 0 = none
    pub next: i32, // index or -1
}
pub fn fx_empty(nodes: &[FxNode], head: usize) -> bool {
    nodes[head].next == -1 && nodes[head].item == 0
}

pub trait FxHost {
    fn effect_owner(&self, fx: Id) -> Id; // field at +0x0C
    fn set_effect_owner(&mut self, fx: Id, owner: Id);
    fn effect_detach_free(&mut self, fx: Id); // free call 0x006e3c00
    fn node_remove_next_match(&mut self, nodes: &mut Vec<FxNode>, at: usize, fx: Id); // 0x004c25a0 (refcount pair modelled by host)
    fn node_remove_head(&mut self, nodes: &mut Vec<FxNode>, head: usize); // 0x008fa360
    fn effect_update(&mut self, fx: Id, delta: f32) -> bool; // virtual Update
    fn effect_detach(&mut self, fx: Id); // virtual Detach (list58 path only in 0x00794740)
    fn list_remove_by_effect(&mut self, nodes: &mut Vec<FxNode>, head: usize, fx: Id); // 0x004c25a0 on head with smart-pointer arg
}

/// Canon body at 0x007944b0, applied to one list.
fn detach_by_owner<H: FxHost>(h: &mut H, nodes: &mut Vec<FxNode>, head: usize, owner: Id) {
    if fx_empty(nodes, head) {
        return;
    }
    let mut prev: i32 = -1;
    let mut cur: i32 = head as i32;
    while cur != -1 {
        let ci = cur as usize;
        if fx_empty(nodes, ci) {
            break;
        }
        let item = nodes[ci].item;
        if h.effect_owner(item) == owner {
            h.set_effect_owner(item, 0);
            h.effect_detach_free(item);
            if prev != -1 {
                h.node_remove_next_match(nodes, prev as usize, item);
                cur = nodes[prev as usize].next;
            } else {
                h.node_remove_head(nodes, ci);
                // canon: cur unchanged (head object mutated in place); loop re-reads it
            }
            continue;
        }
        prev = cur;
        cur = nodes[ci].next;
    }
}
/// Faithful port of 0x007944b0: list at +0x58 first, then list at +0x60.
pub fn detach_effects_by_owner<H: FxHost>(h: &mut H, l58: &mut Vec<FxNode>, l60: &mut Vec<FxNode>, owner: Id) {
    detach_by_owner(h, l58, 0, owner);
    detach_by_owner(h, l60, 0, owner);
}

pub trait FxUpdateHost: FxHost {
    fn item_at(&self, index: u32) -> Id; // array field at +0x08
    fn object_process(&self, obj: Id) -> Id; // current-process field at +0x60
    fn object_is_actor(&mut self, obj: Id) -> bool;
    fn process_initialized(&mut self, proc_: Id) -> bool;
    fn process_refresh(&mut self, proc_: Id, obj: Id);
    fn parallel_enabled(&self) -> bool; // global flag at 0x0108c434
    fn run_parallel(&mut self, updates: &mut [FxUpdate]); // task via manager global 0x0116d714, worker 0x0078d810 sets finished
}
#[derive(Clone, Copy)]
pub struct FxUpdate {
    pub effect: Id,
    pub delta: f32,
    pub global: u8,
    pub finished: u8,
}
/// Canon body at 0x00794740.
pub fn update_effects<H: FxUpdateHost>(h: &mut H, head: u32, tail: u32, l58: &mut Vec<FxNode>, l60: &mut Vec<FxNode>, delta: f32) {
    let mut i = head;
    while i < tail {
        let object = h.item_at(i);
        let proc_ = if object != 0 { h.object_process(object) } else { 0 };
        if h.object_is_actor(object) && proc_ != 0 && h.process_initialized(proc_) {
            h.process_refresh(proc_, object);
        }
        i += 1;
    }
    update_one_list(h, l58, delta, true);
    update_one_list(h, l60, delta, false);
}
fn update_one_list<H: FxUpdateHost>(h: &mut H, nodes: &mut Vec<FxNode>, delta: f32, with_detach: bool) {
    if fx_empty(nodes, 0) {
        return;
    }
    let mut cur: i32 = 0;
    let mut first = true;
    while cur != -1 {
        let ci = cur as usize;
        let effect = nodes[ci].item;
        if !first {
            cur = nodes[ci].next;
        }
        if effect != 0 && !h.effect_update(effect, delta) {
            if with_detach {
                h.effect_detach(effect);
            }
            h.effect_detach_free(effect);
            h.list_remove_by_effect(nodes, 0, effect);
            if first {
                // canon falls into else-if only when update succeeded; after removal with first=true
                // the loop re-reads the (mutated) head node without advancing.
            }
        } else if first {
            cur = nodes[ci].next;
            first = false;
        }
    }
}
/// Canon body at 0x00794950.
pub fn update_effects_parallel<H: FxUpdateHost>(h: &mut H, head: u32, tail: u32, l58: &mut Vec<FxNode>, l60: &mut Vec<FxNode>, delta: f32) {
    if !h.parallel_enabled() {
        update_effects(h, head, tail, l58, l60, delta);
        return;
    }
    let count = count_referenced(l58) + count_referenced(l60);
    if count == 0 {
        return;
    }
    let mut buffer: Vec<FxUpdate> = Vec::new();
    fill_buffer(l58, delta, 1, &mut buffer);
    fill_buffer(l60, delta, 0, &mut buffer);
    if !buffer.is_empty() {
        h.run_parallel(&mut buffer);
        for u in &buffer {
            if u.finished != 0 {
                h.effect_detach_free(u.effect);
                if u.global != 0 {
                    h.list_remove_by_effect(l58, 0, u.effect);
                } else {
                    h.list_remove_by_effect(l60, 0, u.effect);
                }
            }
        }
    }
}
fn count_referenced(nodes: &[FxNode]) -> u32 {
    let mut count = 0;
    let mut cur: i32 = 0;
    while cur != -1 {
        let ci = cur as usize;
        if nodes[ci].item != 0 {
            count += 1;
        }
        cur = nodes[ci].next;
    }
    count
}
fn fill_buffer(nodes: &[FxNode], delta: f32, global: u8, out: &mut Vec<FxUpdate>) {
    let mut cur: i32 = 0;
    while cur != -1 {
        let ci = cur as usize;
        if nodes[ci].item != 0 {
            out.push(FxUpdate { effect: nodes[ci].item, delta, global, finished: 0 });
        }
        cur = nodes[ci].next;
    }
}

// ---------- 0x00793d30 nearby-ref query ----------
pub struct QueryState {
    pub target: Id,
    pub flag10: bool, // query field at +0x10
}
pub trait QueryHost {
    fn ref_parent_cell(&self, r: Id) -> Id;
    fn ref_world(&mut self, r: Id) -> Id; // 0x004e8880
    fn ref_is_dead(&mut self, r: Id) -> bool;
    fn ref_flags08(&self, r: Id) -> u32;
    fn ref_package(&mut self, r: Id) -> Id; // 0x00766020
    fn package_type20(&self, p: Id) -> i32;
    fn package_accepts(&mut self, p: Id) -> bool; // 0x007ea390(query)
    fn cell_is_interior(&mut self, c: Id) -> bool;
    fn distance(&mut self, a: Id, b: Id) -> f32; // 0x004edbf0(a, b, 0, 0)
    fn distance_limit(&self) -> f32; // global float at 0x00f5e80c (seam)
    fn holder_of(&mut self, item: Id) -> Id; // item call 0x004e74a0
    fn holder_ref(&mut self, holder: Id) -> Id; // 0x004237e0
    fn sort_result(&mut self, result: &mut Vec<Id>); // sort with comparator at 0x0078bfc0
}
/// Faithful port of 0x00793d30. Canon iterates an actor-chain whose iterator node is
/// never advanced before first use (it starts null, so exactly the head ref of each
/// array element is examined, then the loop breaks) — that trace is preserved:
/// each refs[i] contributes at most its head ref.
pub fn query_nearby<H: QueryHost>(
    h: &mut H,
    query: &mut QueryState,
    refs: &[Id],
    items: &[(Id, bool)], // (item id, has-next-item flag modelled by list order)
) -> Vec<Id> {
    let mut result: Vec<Id> = Vec::new();
    let target = query.target;
    let target_cell = h.ref_parent_cell(target);
    let target_world = h.ref_world(target);
    query.flag10 = true;
    for &form in refs {
        let r = form; // AsActor conversion is a seam identity on ids
        if r == 0 {
            continue;
        }
        if !h.ref_is_dead(r) {
            let flags = h.ref_flags08(r);
            if ((flags >> 11) as u8 & 1) == 0 && ((flags >> 5) as u8 & 1) == 0 && !h.ref_is_dead(r) {
                let cell = h.ref_parent_cell(r);
                let world = h.ref_world(r);
                let pkg = h.ref_package(r);
                if pkg == 0 || h.package_type20(pkg) != 21 || !h.package_accepts(pkg) {
                    if (cell != 0 && cell == target_cell)
                        || (target_world == world
                            && ((cell != 0 && !h.cell_is_interior(cell))
                                || (target_cell != 0 && !h.cell_is_interior(target_cell))))
                    {
                        let dist = h.distance(r, target);
                        if dist <= h.distance_limit() {
                            result.push(r);
                        }
                    } else {
                        for &(item, _) in items {
                            if item == 0 {
                                break;
                            }
                            let holder = h.holder_of(item);
                            if holder != 0 {
                                let other = h.holder_ref(holder);
                                if h.ref_parent_cell(other) == cell
                                    || (h.ref_parent_cell(other) == 0 && h.ref_world(other) == h.ref_world(r))
                                {
                                    let dist = h.distance(r, other);
                                    if dist <= h.distance_limit() {
                                        result.push(r);
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // canon: iterator node starts null -> break after head ref (see module note)
    }
    h.sort_result(&mut result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fx_empty_head() {
        let nodes = vec![FxNode { item: 0, next: -1 }];
        assert!(fx_empty(&nodes, 0));
        let nodes2 = vec![FxNode { item: 3, next: -1 }];
        assert!(!fx_empty(&nodes2, 0));
    }
    #[test]
    fn count_referenced_counts_items_only() {
        let nodes = vec![
            FxNode { item: 5, next: 1 },
            FxNode { item: 0, next: 2 },
            FxNode { item: 7, next: -1 },
        ];
        assert_eq!(count_referenced(&nodes), 2);
    }
}
