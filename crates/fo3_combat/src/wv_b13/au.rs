//! Batch AU drafts (600+ line bodies).
use super::Log;

// 0x007c5260: projectile stick-to-actor processing: static offset =
// *setting (first call). no-move = global check. If impacts not
// empty: node = own node virtual; parent = its parent virtual. owner
// = impacts current item; if impact result == 4: owner = next item or
// null. If owner and owner ref and ref is-actor: if owner flag 28:
// return. ref = owner ref; if ref contains (owner part id): holder =
// ref holder chain; found = scan holder entries for (id == (char)
// owner part id and entry flag); ref node = owner ref node; if ref
// node and !found: name = global name table [part id]; child = ref
// node find (name); saved scale = child scale; clone = child clone
// (controller 1); clone set scale (1); ref part call (part id); child
// = clone; child call (0); child set scale (saved); child parent =
// child parent virtual; if parent: for each of its children: if child
// and child check: move-child call (parent, child, parent, 0). Update
// child (zero-time data). World = parent cell world; if world: world
// add (child, 1, 0, 0, 1). Child set position (zero point); set
// rotation (identity). If parent node and parent first-child getter
// (0) nonzero: transform = first child transform; if !no-move:
// position call (owner position); attach sibling (0, 0) [007c7730];
// update parent node; combined = parent world transform combine
// transform; combined pos y -= static offset; first child set
// position/rotation/scale (combined). Parent attach child (child, 1);
// child time call (global time); global node calls (child, 1, 1) and
// (child, 6, 1, 1, 1); update parent node. blocked = false; ray block:
// ray origin = own position - direction * 512 (direction from own
// rotation matrix applied to own world direction, normalized); ray
// direction = direction * global length; if raycast sibling
// (&ray, child, 0, 1) [007c9760] and result count > 0: hit node =
// body from first result; if hit node: own body = collision body of
// own node; other body = collision body of hit node; if other and
// other != own: build constraint path (other, own); names from both
// bodies' shapes; direction from own node rotation (row 1) converted;
// offset point from own transform applied to (-global * offset);
// path set (names, offset point, direction); constraint = new
// constraint (&path); other add constraint; other set world (parent
// cell world); second ray: handle from light manager if present else
// fallback construction (flag check and global node chain); ray2
// origin = own position; ray2 direction = direction * (first light
// parameter - light value helper); world add ray (ray2); for each
// result in order while !blocked: record from entry; body node/body/
// object resolved; type = body ? body type : 0; if body and type in
// {1, 2, 9, 0x11, 0xd, 0x14} and body group in {7, 6}: blocked = true;
// else if body and object != this and object and object != owner ref:
// break. Owner flag 28 = 1. If blocked: if global manager: its call
// (0); global node calls (child, 1, 1); if light manager: node call
// (child, light transform, 1, 1); if !no-move: position call (owner
// position); light manager set position (owner position vector);
// attach sibling (0, 0). If !no-move: field 88 = 0. Else (!blocked):
// if !no-move: position call (owner position); attach sibling (0, 0);
// global call (4, true); virtual 2a4; node calls on parent (attach
// transform from ref world transform, 1, 1) and flags (parent, 1, 1,
// 0); velocity = own velocity helper scaled by 2 (via the direction
// helper chain); apply velocity (parent, &velocity, 1); if VATS
// manager current target == this: VATS queue sibling (0) [007d0830].
// Return (after the contains block, hit or not). If !contains:
// cleanup sibling (007c8650); return. If the owner/ref/actor gate
// failed (or impacts empty): impact result = 4; sibling (007c4fb0).
#[allow(clippy::too_many_arguments)]
pub struct StickInputs {
    pub impacts_empty: bool,
    pub impact_result: i32,
    pub has_owner: bool,
    pub owner_flag28: bool,
    pub ref_contains: bool,
    pub holder_found: bool,
    pub has_ref_node: bool,
    pub parent_has_first_child: bool,
    pub no_move: bool,
    pub raycast_ok: bool,
    pub raycast_count: i32,
    pub other_body_differs: bool,
    pub blocked: bool,
    pub has_light_manager: bool,
    pub has_global_manager: bool,
    pub vats_current_is_self: bool,
}
pub fn projectile_stick_process(inp: &StickInputs, owner_flag28_out: &mut bool, impact_result_out: &mut i32, log: &mut Log) {
    if !inp.impacts_empty {
        log.rec("node_virtual()");
        log.rec("owner_assign(impacts_item)");
        if inp.impact_result == 4 {
            log.rec("owner_assign(next_item)");
        }
        if inp.has_owner {
            if inp.owner_flag28 {
                return;
            }
            if inp.ref_contains {
                log.rec("ref_contains(part_id)");
                log.rec("holder_scan(part_id)");
                if inp.has_ref_node && !inp.holder_found {
                    log.rec("child_find(name_table[part])");
                    log.rec("child_clone(ctrl_1)");
                    log.rec("ref_part_call(part_id)");
                    log.rec("child_reparent_scan()");
                    log.rec("child_update(zero)");
                    log.rec("world_add(child,1,0,0,1)");
                    log.rec("child_set_pos(zero)");
                    log.rec("child_set_rot(identity)");
                    if inp.parent_has_first_child {
                        if !inp.no_move {
                            log.rec("position_call(owner_pos)");
                        }
                        log.rec("attach_sibling_7730(0,0)");
                        log.rec("parent_update(zero)");
                        log.rec("child0_set_transform(combined-offset)");
                    }
                    log.rec("parent_attach(child,1)");
                    log.rec("child_time(global_time)");
                    log.rec("node_calls(child)");
                    log.rec("parent_update(zero)");
                    log.rec("ray_build(origin-512dir)");
                    if inp.raycast_ok && inp.raycast_count > 0 {
                        log.rec("raycast_sibling_9760(&ray,child,0,1)");
                        if inp.other_body_differs {
                            log.rec("constraint_build(other,own)");
                            log.rec("other_add_constraint(ref)");
                            log.rec("other_set_world(world)");
                            log.rec("ray2_build(handle)");
                            log.rec("world_add_ray(ray2)");
                            log.rec("blocked_scan(results)");
                        }
                    }
                    *owner_flag28_out = true;
                    if inp.blocked {
                        if inp.has_global_manager {
                            log.rec("global_call(0)");
                        }
                        log.rec("node_calls(child)");
                        if inp.has_light_manager {
                            log.rec("node_call(child,light_xform,1,1)");
                            if !inp.no_move {
                                log.rec("position_call(owner_pos)");
                                log.rec("light_set_position(owner_vec)");
                            }
                            log.rec("attach_sibling_7730(0,0)");
                        }
                        if !inp.no_move {
                            log.rec("field88_clear()");
                        }
                    } else {
                        if !inp.no_move {
                            log.rec("position_call(owner_pos)");
                        }
                        log.rec("attach_sibling_7730(0,0)");
                        log.rec("global_call(4,true)");
                        log.rec("virtual_2a4()");
                        log.rec("node_calls(parent)");
                        log.rec("apply_velocity(parent,&vel2,1)");
                        if inp.vats_current_is_self {
                            log.rec("vats_queue_sibling_0830(0)");
                        }
                    }
                    return;
                }
                log.rec("cleanup_sibling_8650()");
                return;
            }
            log.rec("cleanup_sibling_8650()");
            return;
        }
    }
    *impact_result_out = 4;
    log.rec("sibling_4fb0()");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> StickInputs {
        StickInputs {
            impacts_empty: true, impact_result: 0, has_owner: false, owner_flag28: false,
            ref_contains: false, holder_found: false, has_ref_node: false,
            parent_has_first_child: false, no_move: false, raycast_ok: false, raycast_count: 0,
            other_body_differs: false, blocked: false, has_light_manager: false,
            has_global_manager: false, vats_current_is_self: false,
        }
    }

    #[test]
    fn empty_impacts_falls_through() {
        let mut log = Log::default();
        let (mut f, mut r) = (false, 0i32);
        projectile_stick_process(&inputs(), &mut f, &mut r, &mut log);
        assert_eq!(r, 4);
    }

    #[test]
    fn owner_flag_returns_early() {
        let mut log = Log::default();
        let mut inp = inputs();
        inp.impacts_empty = false;
        inp.has_owner = true;
        inp.owner_flag28 = true;
        let (mut f, mut r) = (false, 0i32);
        projectile_stick_process(&inp, &mut f, &mut r, &mut log);
        assert_eq!(r, 0);
    }
}
