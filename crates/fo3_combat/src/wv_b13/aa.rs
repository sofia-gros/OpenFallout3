//! Batch AA drafts (250-600-line bodies).
use crate::Log;

// 0x007c6980: init owner update (free function): owner null returns;
// ref null returns. If owner virtual (0x100) true: proc = owner
// process; null returns. If !(proc record (virtual 0x6b0) present and
// record form14 == ref base form and record form18 == ref field f0):
// proc reset (virtual 0x6bc); proc set (virtual 0x6ac) (ref, owner).
// If proc record present: record update call. Else: manager call
// (global manager, ref, owner).
pub fn init_owner_update(
    has_owner: bool,
    has_ref: bool,
    owner_virtual: bool,
    has_proc: bool,
    record_matches: bool,
    has_record: bool,
    log: &mut Log,
) {
    if !has_owner || !has_ref {
        return;
    }
    if owner_virtual {
        if !has_proc {
            return;
        }
        if !record_matches {
            log.rec("proc_reset_virtual()");
            log.rec("proc_set_virtual(ref,owner)");
        }
        if has_record {
            log.rec("record_update()");
        }
    } else {
        log.rec("manager_call(ref,owner)");
    }
}

// 0x007c6a50: attach node transform (arg ref): if no held node (field
// 0c), return. If !ref or !ref node-owner or !ref node (virtual),
// return. p: if ref virtual (0x100): p = ref parent node (virtual);
// else if lookup present: p = lookup find (ref node); else p = null.
// time = 0; update = false. If !p return. If ref is the player global
// and player byte at 0x5a9 clear: node = player node helper (1); if
// node: build inverse transform: rot = inverse of node world rot;
// scale = 1 / node world scale; pos = -node world pos; pos = rot *
// pos; pos scale-apply (scale). xf = inverse composed with p world;
// update = true; fov object = player fov helper (1) called twice in
// canon; time = fov ? fov field at 0xd0 : 0. Else: xf = p world; node
// = ref node-owner's node. If node and node != held node's child
// (field18): if global check false: node attach virtual (held, true);
// else manager attach (held, node, 1, 0). Global fade call (held
// object, 1). s = |xf scale| (double fabs); held local pos/rot = xf
// pos/rot; held local scale = s. If update: if global check false:
// build update data (time, all flags false); held update (data); else
// if the global byte set: clear it.
#[allow(clippy::too_many_arguments)]
pub fn attach_node_transform(
    has_held: bool,
    has_ref: bool,
    ref_node_ok: bool,
    ref_virtual: bool,
    has_lookup: bool,
    has_p: bool,
    is_player: bool,
    player_byte: bool,
    has_player_node: bool,
    fov_value: Option<f32>,
    has_node: bool,
    node_is_child: bool,
    global_check: bool,
    global_byte: &mut bool,
    world_scale: f32,
    log: &mut Log,
) -> Option<f32> {
    if !has_held {
        return None;
    }
    if !has_ref || !ref_node_ok {
        return None;
    }
    log.rec(if ref_virtual { "ref_parent_node()" } else if has_lookup { "lookup_find(ref_node)" } else { "no_source()" });
    if !has_p {
        return None;
    }
    let mut update = false;
    let mut time = 0.0f32;
    if is_player && !player_byte {
        if has_player_node {
            log.rec("build_inverse_transform()");
        }
        log.rec("compose_with_p_world()");
        update = true;
        time = fov_value.unwrap_or(0.0);
        log.rec("player_fov_helper(1)");
        log.rec("player_fov_helper(1)");
    } else {
        log.rec("xf_assign_p_world()");
        log.rec("ref_owner_node()");
    }
    if has_node && !node_is_child {
        if !global_check {
            log.rec("node_attach_virtual(held,true)");
        } else {
            log.rec("manager_attach(held,node,1,0)");
        }
        log.rec("global_fade(held_obj,1)");
    }
    let s = (world_scale as f64).abs() as f32;
    log.rec("held_local_assign(xf,s)");
    if update {
        if !global_check {
            log.rec("held_update(data)");
        } else if *global_byte {
            *global_byte = false;
        }
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_owner_paths() {
        let mut log = Log::default();
        init_owner_update(true, true, true, true, false, true, &mut log);
        assert_eq!(log.0.len(), 3);
        let mut log2 = Log::default();
        init_owner_update(true, true, false, false, false, false, &mut log2);
        assert_eq!(log2.0, vec!["manager_call(ref,owner)"]);
    }

    #[test]
    fn attach_player_branch() {
        let mut log = Log::default();
        let mut byte = true;
        let s = attach_node_transform(true, true, true, false, true, true, true, false, true, Some(0.7), true, false, false, &mut byte, -2.0, &mut log);
        assert_eq!(s, Some(2.0));
        assert!(byte);
    }
}
