//! m11: 0x004724d0 (weapon model attach).

/// Attach flow observations.
#[derive(Clone, Debug, Default)]
pub struct WeaponInput {
    /// Weapon present.
    pub has_weapon: bool,
    /// Weapon form type (must be 0x28).
    pub form_type: i32,
    /// Weapon equals parent and a scene already exists (guard).
    pub weapon_is_parent_with_scene: bool,
    /// Actor is the player global.
    pub actor_is_player: bool,
    /// Scene creation succeeded.
    pub scene_created: bool,
    /// Weapon flag set.
    pub weapon_flag: bool,
    /// Other object present.
    pub has_other: bool,
    /// Actor is an actor.
    pub actor_is_actor: bool,
    /// Process present.
    pub has_process: bool,
    /// Global loading flag.
    pub loading: bool,
    /// This equals the player's first object.
    pub is_player_first: bool,
    /// Blocked query result.
    pub blocked: bool,
    /// Animation object present.
    pub has_anim: bool,
}

/// 0x004724d0 trace; returns the event log and side-effect flags
/// (other_culled, actor_marked).
pub fn attach_weapon(input: &WeaponInput) -> (Vec<&'static str>, bool, bool) {
    let mut log = Vec::new();
    let mut other_culled = false;
    let mut actor_marked = false;
    if !input.has_weapon || input.form_type != 0x28 || input.weapon_is_parent_with_scene {
        return (log, other_culled, actor_marked);
    }
    log.push("attach_form");
    log.push(if input.actor_is_player { "create_scene_player" } else { "create_scene_plain" });
    if !input.scene_created { return (log, other_culled, actor_marked); }
    log.push("format_scene_name");
    log.push("set_scene_name");
    if input.weapon_flag && input.has_other {
        other_culled = true;
        log.push("set_other_culled_true");
    }
    if input.actor_is_actor {
        if input.has_process && !input.loading && !input.is_player_first {
            actor_marked = true;
            log.push("actor_mark_true");
        }
        if input.has_process && !input.blocked {
            log.push(if input.actor_is_player && input.is_player_first { "get_anim_player" } else { "get_anim_actor" });
            if input.has_anim { log.push("anim_call_4_false"); }
            log.push(if input.actor_is_player && input.is_player_first { "update_weapon_drawn_player" } else { "update_weapon_drawn_actor" });
        }
    }
    (log, other_culled, actor_marked)
}
