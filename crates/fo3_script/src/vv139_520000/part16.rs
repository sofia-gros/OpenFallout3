//! Part 16: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x0052f120 (canon 28456-28868): force the actor's target package.
// The extraction result is ignored in canon. The object (dereferenced
// unconditionally) passes its check slot: with neither value, the
// object apply and its process package call run with the player and
// the function returns; with an actor other than the player, the same
// pair runs on that actor and returns; a player actor with no second
// value returns at once. Otherwise the manager lookup (second value,
// 1, 1) yields an actor: a sub-check actor whose form getter returns
// a form resolves through the manager (form type 8 uses the first
// lookup form, else the second), and a resolved object takes the
// apply while the looked-up actor's process takes the package call;
// a non-sub-check actor takes both calls itself.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn force_target_package(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut Option<usize>) -> bool,
    object: Option<usize>,
    check: &mut dyn FnMut(usize) -> bool,
    player: usize,
    apply: &mut dyn FnMut(usize, usize, i32, i32),
    process_of: &mut dyn FnMut(usize) -> usize,
    package_call: &mut dyn FnMut(usize, usize, usize, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    manager_lookup_a: &mut dyn FnMut(usize, i32, i32) -> Option<usize>,
    sub_check: &mut dyn FnMut(usize) -> bool,
    form_of: &mut dyn FnMut(usize) -> Option<usize>,
    form_type: &mut dyn FnMut(usize) -> i32,
    manager_lookup_b: &mut dyn FnMut(usize, i32) -> Option<usize>,
) -> bool {
    let mut x: Option<usize> = None;
    let mut y: Option<usize> = None;
    let _ = extract(&mut x, &mut y);
    let obj = object.expect("canon dereferences the object");
    if check(obj) {
        match x {
            None => {
                if y.is_none() {
                    apply(obj, player, 0, 1);
                    let process = process_of(obj);
                    package_call(process, obj, player, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0);
                    return true;
                }
            }
            Some(actor) => {
                if actor != player {
                    apply(actor, player, 0, 1);
                    let process = process_of(actor);
                    package_call(process, actor, player, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0);
                    return true;
                }
                if y.is_none() {
                    return true;
                }
            }
        }
        let y_id = y.expect("canon passes the value to the lookup");
        if let Some(found) = manager_lookup_a(y_id, 1, 1) {
            if sub_check(found) {
                if let Some(form) = form_of(found) {
                    let form_again = form_of(found).expect("checked above");
                    let resolved = if form_type(form_again) == 8 {
                        manager_lookup_a(form_again, 0, 1)
                    } else {
                        manager_lookup_b(form_again, 0)
                    };
                    if let Some(resolved_id) = resolved {
                        apply(resolved_id, player, 0, 1);
                        let process = process_of(found);
                        package_call(process, found, player, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0);
                    }
                }
            } else {
                apply(found, player, 0, 1);
                let process = process_of(found);
                package_call(process, found, player, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052f3b0 (canon 3684-4237): move within the group. The count is
// extracted (failure -> false). With a non-zero count, an actor and
// its predicate: the walk starts at the base node and steps while the
// count lasts — negative counts follow previous links (a missing link
// zeroes the count and breaks), positive counts follow next links the
// same way. When the node changed, the base apply runs with the node
// and (the actor when its second predicate passes, else null), and
// the actor refresh runs.
// ---------------------------------------------------------------------------

pub struct LinkNode {
    pub previous: Option<usize>,
    pub next: Option<usize>,
}

pub fn move_within_group(
    extract: &mut dyn FnMut(&mut i32) -> bool,
    actor: Option<usize>,
    predicate: &mut dyn FnMut(usize) -> bool,
    base_of: &mut dyn FnMut(usize) -> usize,
    base_node: &mut dyn FnMut(usize) -> usize,
    nodes: &[LinkNode],
    base_apply: &mut dyn FnMut(usize, usize, Option<usize>),
    second_predicate: &mut dyn FnMut(usize) -> bool,
    refresh: &mut dyn FnMut(usize),
) -> bool {
    let mut count = 0i32;
    if !extract(&mut count) {
        return false;
    }
    if count != 0 {
        if let Some(actor_id) = actor {
            if predicate(actor_id) {
                let base = base_of(actor_id);
                let initial = base_node(base);
                let mut node = initial;
                while count != 0 {
                    if count < 0 {
                        match nodes[node].previous {
                            Some(previous) => {
                                node = previous;
                                count += 1;
                            }
                            None => {
                                count = 0;
                                break;
                            }
                        }
                    } else {
                        match nodes[node].next {
                            Some(next) => {
                                node = next;
                                count -= 1;
                            }
                            None => {
                                count = 0;
                                break;
                            }
                        }
                    }
                }
                if node != initial {
                    let other = if second_predicate(actor_id) {
                        Some(actor_id)
                    } else {
                        None
                    };
                    base_apply(base, node, other);
                    refresh(actor_id);
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052f490 (canon 39791-40339): set the group from a target. The
// target is extracted (failure -> false). With a target and actor
// both passing the predicate and their base nodes differing: the
// depth of the actor's base node is counted up its parent chain; the
// target node climbs to its root, then descends child links while
// depth remains; the free call takes the actor base, the base apply
// runs with (node, null), and the actor refresh runs.
// ---------------------------------------------------------------------------

pub struct TreeNode {
    pub parent: Option<usize>,
    pub child: Option<usize>,
}

pub fn set_group_from_target(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    actor: Option<usize>,
    predicate: &mut dyn FnMut(usize) -> bool,
    base_of: &mut dyn FnMut(usize) -> usize,
    base_node: &mut dyn FnMut(usize) -> usize,
    nodes: &[TreeNode],
    free_call: &mut dyn FnMut(usize),
    base_apply: &mut dyn FnMut(usize, usize, Option<usize>),
    refresh: &mut dyn FnMut(usize),
) -> bool {
    let mut target: Option<usize> = None;
    if !extract(&mut target) {
        return false;
    }
    if let (Some(target_id), Some(actor_id)) = (target, actor) {
        if predicate(target_id) && predicate(actor_id) {
            let mut node = base_node(base_of(target_id));
            let base = base_of(actor_id);
            if node != base_node(base) {
                let mut depth = 0i32;
                let mut n = nodes[base_node(base)].parent;
                while let Some(current) = n {
                    depth += 1;
                    n = nodes[current].parent;
                }
                while let Some(parent) = nodes[node].parent {
                    node = parent;
                }
                while nodes[node].child.is_some() && depth != 0 {
                    node = nodes[node].child.expect("checked above");
                    depth -= 1;
                }
                free_call(base);
                base_apply(base, node, None);
                refresh(actor_id);
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00530560 (canon 52676-53047): set the player target. The
// reference is extracted (failure -> false) and stored in the player
// target field unconditionally; with a reference whose world getter
// returns a value (getter evaluated twice), the world apply runs.
// ---------------------------------------------------------------------------

pub fn set_player_target(
    extract: &mut dyn FnMut(&mut Option<usize>) -> bool,
    set_target: &mut dyn FnMut(Option<usize>),
    world_of: &mut dyn FnMut(usize) -> Option<usize>,
    world_apply: &mut dyn FnMut(usize),
) -> bool {
    let mut reference: Option<usize> = None;
    if !extract(&mut reference) {
        return false;
    }
    set_target(reference);
    if let Some(reference_id) = reference {
        if world_of(reference_id).is_some() {
            let world = world_of(reference_id).expect("checked above");
            world_apply(world);
        }
    }
    true
}
