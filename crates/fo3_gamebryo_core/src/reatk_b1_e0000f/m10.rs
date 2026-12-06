//! 0x004fb3f0: load (or fetch) a reference's 3D scene; returns the
//! scene id (0 = none).
//! Trace notes: deleted or disabled references return null before any
//! work. Type 35 (water) touches the water manager and may enable the
//! cell toggle. Creation runs only when there is no scene yet or a
//! primitive extra exists: a transform source supplies the scene (its
//! transform w is zeroed unless a global is set), otherwise the base
//! creates it; immediate loads attach directly and add a reference,
//! others go through the placement seam. Collision, destructible,
//! texture-swap, random-phase, position fix-up and the 0x004f9c50
//! animation seam all run in canon order inside the creation block.
//! The tail handles the finalizer flag, type 30/35 light linking, the
//! was-null linked attach, TLS clearing for immediate loads, and the
//! was-null type 35 bounds check with its failure log.

pub struct LoadState {
    pub deleted: bool,
    pub disabled: bool,
    pub base_present: bool,
    pub base_type: u8,
    pub cell_toggle: bool,
    pub scene: i32,
    pub created_scene: i32,
    pub source_scene: i32,
    pub prim: bool,
    pub transform_source: bool,
    pub global_716c4: bool,
    pub base_special_id: bool,
    pub immediate: u8,
    pub needs_reset: bool,
    pub destructible: bool,
    pub modifier_value: f32,
    pub damaged: bool,
    pub tex_swap: bool,
    pub base_special: bool,
    pub is_actor: bool,
    pub collision: bool,
    pub havok_disabled: bool,
    pub random_phase: bool,
    pub random_value: u32,
    pub flag150: bool,
    pub check_6a20: bool,
    pub world_diff: [f32; 3],
    pub enable_chain: bool,
    pub flag15c: bool,
    pub flagb8: bool,
    pub had_extra_11f20: bool,
    pub linked_present: bool,
    pub link_missing: bool,
    pub base_flag30: bool,
    pub bounds_ok: bool,
    pub scale: f32,
    pub events: Vec<&'static str>,
    pub position: [f32; 3],
}

impl Default for LoadState {
    fn default() -> Self {
        LoadState { deleted: false, disabled: false, base_present: true, base_type: 0,
            cell_toggle: false, scene: 0, created_scene: 0, source_scene: 0, prim: false,
            transform_source: false, global_716c4: false, base_special_id: false, immediate: 0,
            needs_reset: false, destructible: false, modifier_value: 0.0, damaged: false,
            tex_swap: false, base_special: false, is_actor: false, collision: false,
            havok_disabled: false, random_phase: false, random_value: 0, flag150: false,
            check_6a20: false, world_diff: [0.0; 3], enable_chain: false, flag15c: false,
            flagb8: false, had_extra_11f20: false, linked_present: false, link_missing: false,
            base_flag30: false, bounds_ok: false, scale: 1.0, events: Vec::new(),
            position: [0.0; 3] }
    }
}

pub fn load_3d(s: &mut LoadState) -> i32 {
    if s.deleted || s.disabled {
        return 0;
    }
    if s.base_present && s.base_type == 35 {
        s.events.push("water_343b0");
        if s.cell_toggle {
            s.events.push("cell_toggle_enable");
        }
    }
    s.events.push("prepare_4000");
    let mut scene = s.scene;
    let was_null = scene == 0;
    if scene == 0 || s.prim {
        if s.base_present {
            if s.transform_source {
                s.events.push("source_prepare");
                scene = s.source_scene;
                if !s.global_716c4 {
                    s.events.push("source_zero_w");
                }
                if !s.base_special_id && scene != 0 {
                    s.events.push("scene_flag1");
                }
                s.events.push("flag_5f60_4");
            } else {
                scene = s.created_scene;
                s.events.push("create_from_base");
            }
            if s.immediate == 0 {
                s.events.push("fac30_scene");
            } else {
                s.events.push("direct_attach");
                if scene != 0 {
                    s.events.push("scene_addref");
                }
            }
            let mut has_collision = false;
            if scene != 0 {
                has_collision = s.collision;
                s.events.push(if has_collision { "flag_5f60_2_true" } else { "flag_5f60_2_false" });
            }
            if s.needs_reset {
                if scene != 0 {
                    s.events.push("scene_reset");
                }
                s.events.push("clear_reset");
            }
            if s.destructible && scene != 0 {
                if s.modifier_value != 0.0 {
                    s.events.push("modifier_bc90");
                }
                if s.damaged {
                    s.events.push("destructible_damage");
                }
                s.events.push("destructible_check");
            }
            if s.tex_swap && scene != 0 {
                s.events.push("tex_swap_apply");
            }
            if s.base_special {
                s.events.push("special_479030");
            }
            if scene != 0 {
                if s.is_actor && s.base_type == 43 {
                    s.events.push("actor43_flag");
                }
                if has_collision {
                    if !s.havok_disabled {
                        s.events.push("havok_4f37d0");
                    } else {
                        s.events.push("havok_4ef270");
                    }
                }
                if s.random_phase {
                    s.events.push("random_phase_set");
                }
                if s.base_type == 40 {
                    s.events.push("type40_4781c0");
                }
                s.events.push("scene_set_transform");
                if s.check_6a20 {
                    s.events.push("fixup_8d7880_off");
                    s.events.push("scene_update2");
                    s.events.push("fixup_8d7880_on");
                    for i in 0..3 {
                        s.position[i] += s.world_diff[i];
                    }
                    s.events.push("scene_set_position2");
                }
                s.events.push("scene_8da3b0");
                s.events.push("scene_set_owner_maybe");
                s.events.push("scene_adbf90");
                if s.base_special_id {
                    s.events.push("scene_flag1");
                }
                if s.enable_chain {
                    s.events.push("enable_chain_on");
                }
                s.events.push("scene_set_scale");
                s.events.push("set_animation_call");
                if s.is_actor && s.base_type == 42 {
                    s.events.push("npc_body_flag");
                }
                s.events.push("scene_8268a0");
                if s.is_actor {
                    s.events.push("actor_process_update");
                }
                s.events.push("extra_ded0");
                s.events.push("call_4f2a30");
                s.events.push("call_4eed40");
            }
        }
    }
    s.scene = scene;
    if s.flag15c {
        s.events.push("finalizer_5e54d0");
    }
    if s.flagb8 {
        s.events.push("b2b300_50");
    }
    if s.base_present && s.base_type == 30 {
        s.events.push("light_link_30");
    }
    if s.base_present && s.base_type == 35 {
        s.events.push("light_link_35");
    }
    if was_null && !s.had_extra_11f20 && s.linked_present && s.link_missing {
        s.events.push("linked_attach");
    }
    if s.immediate != 0 {
        s.events.push("clear_tls");
    }
    if was_null && s.base_present && s.base_type == 35 && !s.base_flag30 {
        s.events.push("bounds_check");
        if scene != 0 {
            s.events.push("update_bounds");
        }
        if !s.bounds_ok {
            s.events.push("log_bounds_fail");
        }
    }
    scene
}
