// Script command/evaluator functions, batch D (stateful commands).

/// VA 0051f680: menu toggle command. Flips the global bool, applies it,
/// logs the new state.
pub fn cmd_0051f680(
    state: &mut bool,
    apply: &mut dyn FnMut(bool),
    log_enabled: bool,
    log: &mut Vec<String>,
) -> bool {
    *state = !*state;
    apply(*state);
    if log_enabled {
        log.push(format!("Menus -> {}", if *state { "On" } else { "Off" }));
    }
    true
}

/// VA 0051f830: flag toggle. Canon calls the enabled-getter twice (once
/// for the negation, once for the log ternary).
pub fn cmd_0051f830(
    enabled: &dyn Fn() -> bool,
    set_flag19: &mut dyn FnMut(bool),
    log_enabled: bool,
    log: &mut Vec<String>,
    on_text: &str,
    off_text: &str,
) -> bool {
    let enabled_now = enabled();
    set_flag19(!enabled_now);
    if log_enabled {
        log.push(format!(
            "0051f830 {}",
            if enabled() { on_text } else { off_text }
        ));
    }
    true
}

/// VA 0051e840: Activate command. `parse` returns (target token, normal
/// flag) or None on parse failure. Depth guard is a thread-state seam.
pub trait Ref51e840 {
    fn default_target(&self) -> Option<usize>;
    fn target_disabled(&self, target: usize) -> bool;
    fn was_default(&mut self, mode: i32) -> bool; // 0x004e8040
    fn set_flag(&mut self, mode: i32); // 0x004e8050
    fn clear_flag(&mut self, mode: i32); // 0x004e80c0
    fn activate(&mut self, target: usize, a: bool, b: i32, c: i32); // 0x004ee000
}
pub struct ActivationState {
    pub depth: i32,
}
pub fn cmd_0051e840(
    state: &mut ActivationState,
    player_token: usize,
    ref_token: usize,
    parse: &dyn Fn() -> Option<(Option<usize>, i32)>,
    refr: Option<&mut dyn Ref51e840>,
) -> bool {
    // Canon: if the player global pointer equals ref, return false.
    if ref_token == player_token {
        return false;
    }
    let (target, normal) = match parse() {
        Some(v) => v,
        None => return false,
    };
    if let Some(r) = refr {
        if state.depth > 5 {
            return true;
        }
        state.depth += 1;
        let target = target.or_else(|| r.default_target());
        if let Some(t) = target {
            if !r.target_disabled(t) {
                if normal == 0 {
                    let was_default = r.was_default(1);
                    if !was_default {
                        r.set_flag(1);
                    }
                    r.set_flag(2);
                    r.activate(t, false, 0, 1);
                    r.clear_flag(2);
                    if !was_default {
                        r.clear_flag(1);
                    }
                } else {
                    r.activate(t, false, 0, 1);
                }
            }
        }
        state.depth -= 1;
    }
    true
}

/// VA 0051fb20: refraction-fire command. Outer gate is a two-global
/// condition in canon, modelled as one seam bool.
pub fn cmd_0051fb20(
    gate_open: bool,
    parse: &dyn Fn(&mut f32, &mut i32) -> bool,
    this_is_actor: bool,
    node_present: bool,
    apply: &mut dyn FnMut(bool, f32, i32),
    console_mode: bool,
    ref_name: String,
    log: &mut Vec<String>,
) -> bool {
    if gate_open {
        let mut amount: f32 = 0.0;
        let mut period: i32 = 0;
        if !parse(&mut amount, &mut period) {
            return false;
        }
        if !this_is_actor {
            amount = amount.min(1.0f32).max(0.0f32);
            let enable = amount > 0.0;
            if node_present {
                apply(enable, amount, period);
                if console_mode {
                    log.push(format!(
                        "{} refraction fire has been set to {}, period of {}",
                        ref_name, amount, period
                    ));
                }
            }
        }
    }
    true
}

/// VA 00515850: line-of-sight visibility evaluator.
pub trait Other515850 {
    fn token(&self) -> usize;
    fn is_npc(&self) -> bool;
    fn scene_object(&self) -> Option<usize>;
    fn base_has_bounds(&self) -> bool;
    fn pos(&self) -> (f32, f32, f32);
    fn bound_max_z(&self) -> f32;
    fn bound_min_z(&self) -> f32;
    fn name(&self) -> String;
}
pub struct LosSeams<'a> {
    pub scene_in_frustum: &'a dyn Fn(usize) -> bool,
    pub bound_in_frustum: &'a dyn Fn((f32, f32, f32), f32) -> bool,
    pub camera_origin: (f32, f32, f32),
    pub player_filter: &'a dyn Fn() -> u32,
    /// Ray cast with (origin, destination, filter, target actor token);
    /// returns the hit object token, if any.
    pub ray_cast: &'a dyn Fn((f32, f32, f32), (f32, f32, f32), u32, Option<usize>) -> Option<usize>,
    pub hit_owner: &'a dyn Fn(usize) -> usize,
    pub perception: &'a dyn Fn() -> f64,
}
pub trait Ref515850 {
    fn is_actor(&self) -> bool;
    fn is_player(&self) -> bool;
    fn name(&self) -> String;
}
pub fn eval_00515850(
    reference: Option<&dyn Ref515850>,
    other: Option<&dyn Other515850>,
    seams: &LosSeams,
    log_enabled: bool,
    log: &mut Vec<String>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(r) = reference {
        if r.is_actor() {
            if let Some(o) = other {
                if r.is_player() {
                    let mut in_view = false;
                    if let Some(scene) = o.scene_object() {
                        if (seams.scene_in_frustum)(scene) {
                            in_view = true;
                        }
                    }
                    if !in_view && o.base_has_bounds() {
                        let center = o.pos();
                        if (seams.bound_in_frustum)(center, 1.0) {
                            in_view = true;
                        }
                    }
                    if in_view {
                        let origin = seams.camera_origin;
                        let target_actor = if o.is_npc() { Some(o.token()) } else { None };
                        let player_filter = (seams.player_filter)();
                        let mut filter: u32 = 0;
                        filter = (filter & !0x7f) | 0x25;
                        filter = (filter & 0xffff) | (player_filter & 0xffff0000);
                        let mut destination = o.pos();
                        let height = o.bound_max_z() - o.bound_min_z();
                        let heights: [f32; 3] = [
                            height * 0.75 + destination.2,
                            height * 0.5 + destination.2,
                            height * 0.25 + destination.2,
                        ];
                        let mut visible = false;
                        for h in heights {
                            destination.2 = h;
                            let hit = (seams.ray_cast)(origin, destination, filter, target_actor);
                            match hit {
                                None => {
                                    visible = true;
                                    break;
                                }
                                Some(h) => {
                                    if (seams.hit_owner)(h) == o.token() {
                                        visible = true;
                                        break;
                                    }
                                }
                            }
                        }
                        if visible {
                            *result = 1.0;
                        } else {
                            *result = (seams.perception)();
                        }
                    }
                } else {
                    *result = (seams.perception)();
                }
                if log_enabled {
                    if *result != 0.0 {
                        log.push(format!("{} sees {}", r.name(), o.name()));
                    } else {
                        log.push(format!("{} can't see {}", r.name(), o.name()));
                    }
                }
            }
        }
    }
    true
}
