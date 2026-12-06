// 00563d20: ordering predicate. Null on either side -> false. With flag:
// diff = b.f28 - a.f28; diff > 0.0001 -> true; else approx-equal(diff,0,0.001)
// -> name comparison > 0. Without flag: name comparison > 0 directly.
pub fn precedes_00563d20(a: Option<(f32, i32)>, b: Option<(f32, i32)>, flag: bool,
                         approx_eq: &dyn Fn(f32, f32, f32) -> bool) -> bool {
    let (a, b) = match (a, b) { (Some(x), Some(y)) => (x, y), _ => return false };
    if flag {
        let diff = b.0 - a.0;
        if diff > 0.0001 { return true; }
        if approx_eq(diff, 0.0, 0.001) { return b.1 > a.1; }
        false
    } else { b.1 > a.1 }
}
// 00565aa0: group-form check. Requires group header tag match, a parent
// topic, then either the parent-group route (when allowed) or the fallback:
// group field[3] == 7 and the parent contains field[2].
pub fn check_group_00565aa0(tag_ok: bool, parent: Option<(bool, bool)>, allow_parent: bool,
                            group_kind: u32) -> bool {
    if !tag_ok { return false; }
    let (parent_route, contains) = match parent { None => return false, Some(x) => x };
    let mut retval = false;
    if allow_parent { retval = parent_route; }
    if !retval && group_kind == 7 && contains { retval = true; }
    retval
}
// 0056fdc0: actor-with-check predicate, else handle flags == 0x48 exactly.
pub fn qualifies_0056fdc0(is_actor_with_check: bool, handle_flags: u32) -> bool {
    if is_actor_with_check { return true; }
    handle_flags == 0x48
}
// 00570f30: first node with matching key: when the global flag bit1 is clear,
// run the per-key seam, always run the second seam, then return.
pub fn dispatch_key_00570f30(nodes: &[(u32, ())], key: u32, global_bit1_set: bool,
                             log: &mut Vec<String>) {
    for (k, _) in nodes {
        if *k == key {
            if !global_bit1_set { log.push(format!("per_key:{k}")); }
            log.push("second".into());
            return;
        }
    }
}
// 00565360: for 8 types, create every missing topic entry in order, wiring
// id/name and registering it with both registries. Returns creation count.
pub fn build_topics_00565360(counts: &[u32; 8], present: &dyn Fn(usize, usize) -> bool,
                             log: &mut Vec<String>) -> usize {
    let mut made = 0;
    for t in 0..8usize {
        for i in 0..counts[t] as usize {
            if !present(t, i) {
                log.push(format!("create:{t}:{i}"));
                log.push(format!("register_data:{t}:{i}"));
                log.push(format!("register_name:{t}:{i}"));
                made += 1;
            }
        }
    }
    made
}
