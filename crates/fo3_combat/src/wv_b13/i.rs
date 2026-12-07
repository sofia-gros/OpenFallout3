//! Batch I drafts (medium bodies).
use super::Log;

// 0x007c11a0: load: call the base load, then read value140 (4), then
// value144 (4).
pub fn load_two_values(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(value140,4)");
    log.rec("read(value144,4)");
}

// 0x007c4530: save: call the base save, then write value140 (4,0).
pub fn save_one_value(log: &mut Log) {
    log.rec("base_save(buffer)");
    log.rec("write(value140,4,0)");
}

// 0x007c4560: load: call the base load, then read value140 (4).
pub fn load_one_value(log: &mut Log) {
    log.rec("base_load(buffer)");
    log.rec("read(value140,4)");
}

// 0x007c1460: recursive scene query: result = 0. If node present: if the
// node is of the container kind: i = 0; do { if i >= node.count break;
// child = node.child_at(i); if child present and of the leaf kind,
// result = child.value24; i++ } while result == 0. Then list =
// node.child_list; if list present: for j in 0..list.count6: v =
// recurse(list[j]); if v > result, result = v. Return result.
// The do-while runs its body at least once even when count is 0 (the
// break check is inside), modelled by the loop below.
pub struct SceneNode {
    pub is_container_kind: bool,
    pub indexed_children: Vec<Option<(bool, f32)>>,
    pub list_children: Vec<SceneNode>,
    pub has_list: bool,
}
pub fn scene_max_value(node: Option<&SceneNode>) -> f32 {
    let mut result = 0.0f32;
    let node = match node {
        None => return result,
        Some(n) => n,
    };
    if node.is_container_kind {
        let mut i = 0usize;
        loop {
            if i >= node.indexed_children.len() {
                break;
            }
            if let Some((is_leaf, value)) = node.indexed_children[i] {
                if is_leaf {
                    result = value;
                }
            }
            i += 1;
            if result != 0.0 {
                break;
            }
        }
    }
    if node.has_list {
        for elem in &node.list_children {
            let v = scene_max_value(Some(elem));
            if v > result {
                result = v;
            }
        }
    }
    result
}

// 0x007c1640: clear list: amount = 0; while the sentinel list is not empty
// (next present or item present): if the head item is present, delete it;
// next = head.next; if next: head.next = next.next, head.item = next.item,
// delete next; else head.item = null. Then call the sibling reset; the
// owner flag = false. Modelled on the node item sequence (head first).
pub fn clear_sentinel_list(nodes: &mut Vec<Option<u32>>, amount: &mut f32, flag: &mut bool, log: &mut Log) {
    *amount = 0.0;
    // nodes[0] is the head node's item; nodes[1..] are following nodes.
    while !(nodes.len() <= 1 && nodes.first().copied().flatten().is_none()) {
        if nodes[0].is_some() {
            log.rec("delete(head_item)");
        }
        if nodes.len() > 1 {
            let next_item = nodes.remove(1);
            log.rec("delete(next_node)");
            nodes[0] = next_item;
        } else {
            nodes[0] = None;
        }
    }
    log.rec("sibling_reset()");
    *flag = false;
}

// 0x007c2620: apply worker: null object returns. container =
// object.field424; if container null or its get(0) fails, return. If the
// actor is present and its actor-test passes and settings.field7c == 0.0:
// value = measure(actor + 0x9c); if bound > value, bound = value. Then
// container is re-read; item = container ? container.get(0) : null; form =
// resolve(item); geometry = object.field8; data = geometry ?
// geometry.data() : null; call the apply slot with (form, &first, &second,
// data + 0x10, -1, 0x20).
pub struct ApplyState {
    pub bound: f32,
}
pub fn apply_to_object(
    state: &mut ApplyState,
    has_object: bool,
    container_get_ok: bool,
    actor_test_ok: bool,
    settings_field7c: f32,
    measured: f32,
    has_geometry: bool,
    log: &mut Log,
) {
    if !has_object {
        return;
    }
    if !container_get_ok {
        log.rec("container_get(0)");
        return;
    }
    log.rec("container_get(0)");
    if actor_test_ok && settings_field7c == 0.0 {
        log.rec("actor_test()");
        log.rec("measure(actor+0x9c)");
        if state.bound > measured {
            state.bound = measured;
        }
    }
    log.rec("container_get(0)");
    log.rec("resolve(item)");
    if has_geometry {
        log.rec("geometry_data()");
    }
    log.rec("apply_slot(form,first,second,data+0x10,-1,0x20)");
}

// 0x007c2840: return the stored position triple (word triple) by value.
pub fn stored_position(position: [u32; 3]) -> [u32; 3] {
    position
}

// 0x007c28f0: hit-data copy assignment from the query struct: copy every
// field in canon order — aggressor, target, source reference, hit location,
// hit flags, the five damage floats, sneak and critical multipliers, the
// two offset vectors (note: offsets are copied between the multipliers and
// the weapon in field order as written), weapon, weapon damage, the two
// objects at 0x50/0x54, flags at 0x58, value at 0x5c. The background-task
// field is NOT copied (absent from the canon body).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitData {
    pub aggressor: usize,
    pub target: usize,
    pub source_ref: usize,
    pub hit_location: u32,
    pub hit_flags: u32,
    pub damage: f32,
    pub armor_damage: f32,
    pub health_damage: f32,
    pub limb_damage: f32,
    pub fatigue_damage: f32,
    pub sneak_mult: f32,
    pub critical_mult: f32,
    pub offset1: [f32; 3],
    pub offset2: [f32; 3],
    pub weapon: usize,
    pub weapon_damage: f32,
    pub object50: usize,
    pub object54: usize,
    pub flags58: u32,
    pub value5c: f32,
    pub background_task: i32,
}
pub fn copy_hit_data(dst: &mut HitData, src: &HitData) {
    let keep_task = dst.background_task;
    *dst = *src;
    dst.background_task = keep_task;
}

// 0x007c3540: weighted pick: result = null; found = false; remaining =
// random_below(total); for i in 0..entries.len while !found: if remaining <
// weights[i] { result = entries[i]; found = true } remaining -= weights[i]
// (the subtraction also runs on the found iteration). Return result.
pub fn weighted_pick(entries: &[u32], weights: &[u32], random_below_total: u32) -> Option<u32> {
    let mut result = None;
    let mut found = false;
    let mut remaining = random_below_total;
    let mut i = 0;
    while i < entries.len() && !found {
        if remaining < weights[i] {
            result = Some(entries[i]);
            found = true;
        }
        remaining = remaining.wrapping_sub(weights[i]);
        i += 1;
    }
    result
}

// 0x007c41c0: setup damage data: null data returns. data.item = item;
// data.actor_a = a3; data.field30 = proj ? proj.field_f0 : null; mult =
// actor ? actor.mult(true) : 1.0; data.proj = proj; data.field34 = mult;
// val = proj.value_d4 (proj dereferenced unconditionally — a null proj is
// canon UB and is a named seam requirement, not modelled); data.field14 =
// val; if item present, data.field14 = val * item.field38; call the
// adjust worker (0, item, field30, a3, &field14) which may rewrite
// field14; data.field18 = data.field14; then data.step_a(), step_b(true),
// step_c(proj), step_d() in order.
pub struct DamageSetup {
    pub has_item: bool,
    pub field30: usize,
    pub field34: f32,
    pub field14: f32,
    pub field18: f32,
}
pub fn setup_damage(
    data: Option<&mut DamageSetup>,
    has_item: bool,
    item_factor: f32,
    proj_field_f0: Option<usize>,
    proj_value: f32,
    actor_mult: Option<f32>,
    adjust: impl Fn(f32) -> f32,
    log: &mut Log,
) {
    let d = match data {
        None => return,
        Some(d) => d,
    };
    d.has_item = has_item;
    d.field30 = proj_field_f0.unwrap_or(0);
    let mult = actor_mult.unwrap_or(1.0);
    d.field34 = mult;
    let val = proj_value;
    d.field14 = val;
    if has_item {
        d.field14 = val * item_factor;
    }
    log.rec("adjust(0,item,field30,a3,&field14)");
    d.field14 = adjust(d.field14);
    d.field18 = d.field14;
    log.rec("step_a()");
    log.rec("step_b(true)");
    log.rec("step_c(proj)");
    log.rec("step_d()");
}

// 0x007c46f0 is drafted in j.rs with its family.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_recursion() {
        let leaf = SceneNode { is_container_kind: false, indexed_children: vec![], list_children: vec![], has_list: false };
        let mut root = SceneNode {
            is_container_kind: true,
            indexed_children: vec![Some((false, 9.0)), Some((true, 3.0)), Some((true, 8.0))],
            list_children: vec![leaf],
            has_list: true,
        };
        assert_eq!(scene_max_value(Some(&root)), 3.0);
        root.indexed_children = vec![Some((false, 9.0))];
        root.list_children = vec![SceneNode {
            is_container_kind: true,
            indexed_children: vec![Some((true, 7.0))],
            list_children: vec![],
            has_list: false,
        }];
        assert_eq!(scene_max_value(Some(&root)), 7.0);
        assert_eq!(scene_max_value(None), 0.0);
    }

    #[test]
    fn sentinel_clear() {
        let mut log = Log::default();
        let mut nodes = vec![Some(1), Some(2), None];
        let mut amount = 5.0;
        let mut flag = true;
        clear_sentinel_list(&mut nodes, &mut amount, &mut flag, &mut log);
        assert_eq!(amount, 0.0);
        assert!(!flag);
        assert_eq!(nodes, vec![None]);
        assert_eq!(log.0.len(), 5); // delete item1, delete node, delete item2, delete node, sibling
    }

    #[test]
    fn weighted_and_damage() {
        assert_eq!(weighted_pick(&[10, 20, 30], &[5, 5, 5], 7), Some(20));
        assert_eq!(weighted_pick(&[10], &[5], 9), None);
        let mut log = Log::default();
        let mut d = DamageSetup { has_item: false, field30: 0, field34: 0.0, field14: 0.0, field18: 0.0 };
        setup_damage(Some(&mut d), true, 2.0, Some(7), 3.0, None, |v| v + 1.0, &mut log);
        assert_eq!((d.field14, d.field18, d.field34), (7.0, 7.0, 1.0));
        assert_eq!(log.0.len(), 5);
    }

    #[test]
    fn hit_copy_keeps_task() {
        let src = HitData {
            aggressor: 1, target: 2, source_ref: 3, hit_location: 4, hit_flags: 5,
            damage: 1.0, armor_damage: 2.0, health_damage: 3.0, limb_damage: 4.0,
            fatigue_damage: 5.0, sneak_mult: 6.0, critical_mult: 7.0,
            offset1: [1.0; 3], offset2: [2.0; 3], weapon: 8, weapon_damage: 9.0,
            object50: 10, object54: 11, flags58: 12, value5c: 13.0, background_task: 99,
        };
        let mut dst = HitData { background_task: 7, ..src };
        dst.aggressor = 0;
        copy_hit_data(&mut dst, &src);
        assert_eq!(dst.aggressor, 1);
        assert_eq!(dst.background_task, 7);
    }
}
