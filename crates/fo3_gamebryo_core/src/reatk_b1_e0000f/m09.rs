//! 0x004fc020: replace or clear a reference's 3D node.
//! Trace notes: an unchanged node returns at once (clearing through
//! the unregister pair only when the replacement is null). A high or
//! middle-high process actor being unloaded warns and clears its
//! process slots. Type 0x25 references with both an old node and a
//! replacement return before any swap. The old-node block detaches,
//! registers the node with the scene manager, and — only when clearing
//! — runs the fade/changed-data/extra cleanup, in canon order. The
//! replacement is then placed at the saved transform under the old
//! parent and (except type 0x25) bound back to the reference.

pub struct Set3dState {
    pub same_node: bool,
    pub has_3d: bool,
    pub old_has_parent: bool,
    pub render_state: bool,
    pub render_node: bool,
    pub is_actor: bool,
    pub is_player: bool,
    pub process_level: Option<u32>,
    pub prim: bool,
    pub base_type: u8,
    pub has_modifier: bool,
    pub modifier_value: f32,
    pub node_24eb0: bool,
    pub temporary: bool,
    pub special: bool,
    pub deleted: bool,
    pub global_e63b0: bool,
    pub changed4: bool,
    pub changed_big: bool,
    pub save_check: bool,
    pub holder: bool,
    pub holder_object: bool,
    pub level_x: i32,
    pub has_process: bool,
    pub owned: bool,
    pub other_list: bool,
    pub fade17: bool,
    pub node17: bool,
    pub collision: bool,
    pub has_sound: bool,
    pub controller: bool,
    pub parent_cell_attached: bool,
    pub global_count: i32,
    pub render_flag4: bool,
    pub flags: u32,
    pub obstacle: bool,
    pub events: Vec<&'static str>,
}

pub fn set_3d(s: &mut Set3dState, replacement: bool, warn: bool) {
    if s.same_node {
        if !replacement {
            s.events.push("unregister");
            s.events.push("clear_5f00");
        }
        return;
    }
    if s.has_3d && !s.old_has_parent {
        s.events.push("unregister");
    }
    if s.render_state && s.render_node && !replacement && s.is_actor {
        if let Some(level) = s.process_level {
            if level <= 1 {
                if warn {
                    s.events.push("warn_unload");
                }
                s.events.push("proc_clear_a");
                s.events.push("proc_clear_b");
                s.events.push("proc_clear_c");
                s.events.push("proc_56180");
            }
        }
    }
    if s.render_state {
        s.events.push("render_b_clear");
    }
    if s.prim && !replacement {
        s.events.push("prim_clear");
    }
    if !replacement {
        s.events.push("call_f89a0");
    }
    if s.has_3d && replacement && s.base_type == 0x25 {
        return;
    }
    if s.has_modifier && s.modifier_value != 0.0 {
        if s.node_24eb0 && !replacement {
            s.events.push("modifier_bd90");
        } else if replacement && !s.node_24eb0 {
            s.events.push("modifier_bc90");
        }
    }
    if s.has_3d {
        if s.old_has_parent {
            if !(s.temporary && s.base_type == 0x25) {
                s.events.push("detach_child");
            }
        }
        s.events.push("scene_register_old");
        if s.special {
            s.events.push("scene_special_old");
        }
        if !replacement {
            if s.fade17 {
                s.events.push("fade_assign_null");
            }
            if s.node17 {
                s.events.push("cleanup_4ef1f0");
            }
            s.events.push("call_4e71a0");
            s.events.push("registry_7d0570");
            if !s.deleted && s.global_e63b0 {
                if s.changed4 {
                    s.events.push("save_text_small");
                }
                if s.changed_big {
                    // canon: save starts false; only a non-actor runs
                    // the save check seam.
                    let save = if !s.is_actor { s.save_check } else { false };
                    if save {
                        s.events.push("save_text_big");
                    } else {
                        s.events.push("clear_changed_big");
                    }
                }
            }
            if s.holder {
                if s.holder_object {
                    s.events.push("holder_scene_free");
                }
                s.events.push("holder_clear");
            }
            if s.special {
                s.events.push("clear_changed_big");
                if s.level_x <= 1 && s.has_process {
                    s.events.push("proc_clear808");
                } else {
                    s.events.push("remove_extra10");
                }
            } else {
                s.events.push("remove_extra10");
            }
            if s.is_actor {
                s.events.push("call_ed800");
            }
            s.events.push("clear_slot0");
            s.events.push(if s.collision { "render_flag_collision" } else { "render_flag_none" });
            if s.collision {
                s.events.push("collision_4ef270");
            }
            if s.is_actor {
                if s.controller {
                    s.events.push("controller_clear");
                }
                if s.has_process {
                    s.events.push("proc_clear5ec");
                }
                if s.owned {
                    s.events.push("owned_delete");
                }
                if s.other_list {
                    s.events.push("other_clear");
                }
            }
            if s.fade17 || s.has_sound || s.special {
                s.events.push("audio_stop");
            }
            s.events.push("call_f3de0");
        }
        if !s.parent_cell_attached {
            s.events.push("event_791020");
            if s.global_count > 0 {
                s.events.push("call_726d90");
            }
        }
        if s.is_actor && !s.is_player {
            if let Some(level) = s.process_level {
                if level <= 1 {
                    s.events.push("proc_clear_high");
                }
            }
            s.events.push("node_cleanup_actor");
        } else {
            s.events.push("node_cleanup_generic");
        }
        s.events.push("fac30_null");
        if !replacement && s.base_type != 0 {
            if (s.flags & 0x80000) == 0 {
                if !s.render_flag4 {
                    s.events.push("base_init_from_3d");
                }
            } else {
                s.events.push("unregister");
            }
        }
    } else if !replacement {
        s.events.push("unregister");
    }
    if !replacement {
        s.events.push("clear_5f00");
    }
    s.events.push(if replacement { "fac30_repl" } else { "fac30_null" });
    if replacement && s.old_has_parent {
        s.events.push("repl_set_transform");
        s.events.push("repl_attach_parent");
        s.events.push("repl_update");
    }
    if replacement && s.base_type != 0x25 {
        s.events.push("repl_assign_ref");
    }
    if !replacement && s.base_type != 0 {
        // enable-data cell clear in the canon needs the global toggle
        // off; modelled in the FIN integration seam list.
    }
    if s.obstacle {
        if replacement {
            s.events.push("obstacle_add");
        } else {
            s.events.push("obstacle_remove");
        }
    }
    if !replacement && s.base_type == 0x1c {
        s.events.push("nav_56780");
    }
}
