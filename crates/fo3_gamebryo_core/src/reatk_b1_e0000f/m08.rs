//! 0x004f0de0: initialise a reference after load.
//! Trace notes: the warning counter is saved, zeroed, and restored at
//! the end; the intervening count decides the final log line, whose
//! form depends on the parent cell. Corrupt position/rotation (any
//! non-finite or infinite component, checked in x,y,z order with
//! short-circuit) resets to the zero global and logs. Health other
//! than 1.0 is rescaled by the base maximum. The linked-reference block
//! toggles a global guard and restores it. Actor setup, template and
//! essential flags come from the base; the player writes a global via
//! the value seam.

pub struct InitState {
    pub initialized: bool,
    pub check_a: bool,
    pub base_type: u8,
    pub base_deleted: bool,
    pub base_present: bool,
    pub pos_finite: [bool; 3],
    pub pos_inf: [bool; 3],
    pub rot_finite: [bool; 3],
    pub rot_inf: [bool; 3],
    pub health: f32,
    pub max_health: i32,
    pub type41_extra: i32,
    pub has_39f90: bool,
    pub scale: f32,
    pub scale_extra: bool,
    pub world: bool,
    pub is_actor: bool,
    pub actor_ready: bool,
    pub has_actor_state: bool,
    pub check_7d80: bool,
    pub is_npc: bool,
    pub npc_flag: bool,
    pub base_data_check: bool,
    pub check_7a00: bool,
    pub essential: bool,
    pub check_edf90: bool,
    pub linked: bool,
    pub linked_extra510: bool,
    pub linked_disabled: bool,
    pub disabled: bool,
    pub check_564e60: bool,
    pub parent_cell: bool,
    pub parent_interior: bool,
    pub check_b010: bool,
    pub extra110: bool,
    pub warning_count_after: i32,
    pub container: bool,
    pub selection_check: bool,
    pub base_549580: bool,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub warning_count: i32,
    pub events: Vec<String>,
}

fn corrupt(finite: [bool; 3], inf: [bool; 3]) -> bool {
    !finite[0] || !finite[1] || !finite[2] || inf[0] || inf[1] || inf[2]
}

pub fn initialize_ref(s: &mut InitState) {
    if s.initialized {
        return;
    }
    if s.check_a {
        s.events.push("fixup_a".to_string());
    }
    let previous_debug = s.warning_count;
    s.events.push("warn_state_on".to_string());
    s.warning_count = 0;
    s.events.push("warn_count_zero".to_string());
    if s.base_present && (s.base_type == 44 || s.base_type == 45) {
        s.events.push("log_type4445".to_string());
    }
    if s.base_present && s.base_deleted {
        s.events.push("set_deleted".to_string());
    }
    if corrupt(s.pos_finite, s.pos_inf) {
        s.events.push("log_corrupt_pos".to_string());
        s.position = [0.0, 0.0, 0.0];
    }
    if corrupt(s.rot_finite, s.rot_inf) {
        s.events.push("log_corrupt_rot".to_string());
        s.rotation = [0.0, 0.0, 0.0];
    }
    s.events.push("extra_init".to_string());
    if s.health != 1.0 {
        let v = s.health * s.max_health as f32;
        s.events.push(format!("set_health:{}", v));
    }
    if s.base_type == 41 && s.type41_extra == 1 {
        s.events.push("set_component".to_string());
    }
    if s.has_39f90 {
        if s.scale != 1.0 {
            if !s.scale_extra {
                s.events.push("scale_extra_create".to_string());
            }
            s.events.push("scale_extra_set".to_string());
            s.events.push("set_scale_1".to_string());
        }
        if s.world {
            s.events.push("world_add".to_string());
        }
    }
    if s.is_actor {
        if !s.actor_ready {
            s.events.push("init_actor".to_string());
        }
        if !s.has_actor_state && s.check_7d80 {
            s.events.push("actor_state_2".to_string());
            s.events.push("actor_state_event".to_string());
        }
        if s.is_npc {
            s.events.push("set_template".to_string());
        }
        if s.base_data_check && !s.check_7a00 {
            s.events.push("base_data_apply".to_string());
        }
        s.events.push("set_essential".to_string());
        // The canon's player-only global write (identity seam on the
        // actor) has no observable effect on this state and is noted in
        // the lane STATUS seam list.
    } else if s.check_edf90 {
        s.events.push("set_ref_vector".to_string());
    }
    s.events.push("allow_changes_on".to_string());
    if s.linked {
        s.events.push("guard_save".to_string());
        if s.linked_extra510 {
            s.events.push("set_disabled_mirror".to_string());
        } else {
            s.events.push("set_disabled_linked".to_string());
        }
        if s.disabled && s.check_564e60 && s.parent_cell {
            s.events.push("parent_cell_event".to_string());
        }
        s.events.push("guard_restore".to_string());
    }
    s.events.push("call_ed250".to_string());
    s.events.push("allow_changes_restore".to_string());
    s.events.push(format!("set_b010:{}", s.check_b010));
    s.events.push("wrap_rot_z".to_string());
    s.events.push("set_4240_true".to_string());
    if s.base_present && s.base_type != 40 && s.extra110 {
        s.events.push("extra_remove_110".to_string());
    }
    s.events.push("warn_state_off".to_string());
    let errors = s.warning_count_after;
    s.warning_count = previous_debug;
    if errors != 0 {
        if s.parent_cell && s.parent_interior {
            s.events.push("log_warn_interior".to_string());
        } else if s.parent_cell {
            s.events.push("log_warn_exterior".to_string());
        } else {
            s.events.push("log_warn_nocell".to_string());
        }
    }
    if s.container {
        s.events.push("sel_init".to_string());
        s.events.push("sel_54d0".to_string());
        s.events.push("sel_5790".to_string());
        if s.selection_check {
            s.events.push("extra_b8e0".to_string());
        }
    }
    s.events.push("call_eb9f0".to_string());
    s.events.push("init_flag_clear".to_string());
    if s.base_549580 && s.disabled && s.world {
        s.events.push("world_notify".to_string());
    }
}
