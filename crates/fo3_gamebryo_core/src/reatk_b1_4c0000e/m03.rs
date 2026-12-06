//! Per-frame cell view update (canon body at 0x004df9a0).
//!
//! Trace notes, in canon order: (1) when flag bit0 is set and the
//! state is 6, the scene root is updated if present. (2) The
//! threaded predicate is evaluated unconditionally. (3) The dynamic
//! node (reached through the loaded data's stage chain) is updated
//! unless `skip_loaded`; its post-update submits to the task manager
//! when the global threshold exceeds 1, with the shadow/animation
//! queues only in threaded mode — the dynamic path does NOT do the
//! shadow-scene submit the other paths do. (4) The water refcount
//! trigger, the water restart block and the water timer block run in
//! that order; the timer increment happens whether or not the timer
//! expired. The water accessor yields nothing when flag bit0 is set.
//! (5) Without loaded data the function returns. (6) With
//! `skip_loaded`, the reference list is walked (advancing before the
//! node check) and the function returns. (7) Otherwise the actor
//! map, the colour map and the light map are walked in that order.
//! Colour unpacking uses the 1/255 scale; a type-0x37 form resolves
//! its weather (falling back to the global lookup seam) and applies
//! the sky colour sequence; a type-0x1e form unpacks its packed
//! colour. Lights start from the global default colour, apply their
//! source form the same way, then multiply by their base form's
//! packed colour when the base is type 0x1e and write back through
//! the holder, incrementing its update count.

pub const COLOR_SCALE: f32 = 1.0 / 255.0;

#[derive(Default)]
pub struct ViewState {
    pub flags24: u8,
    pub state26: u8,
    pub ref_expected_a8: i16,
    pub ref_count_aa: i16,
    pub water_present: bool,
    pub water_timer: f32,
    pub water_ce: bool,
    pub water_cf: bool,
    pub water_d0: bool,
    pub water_d2: bool,
    pub has_loaded: bool,
    pub dynamic_node: Option<u32>,
    pub root_present: bool,
}

pub struct ViewGlobals {
    /// Task-submit threshold global: submits happen when it is > 1.
    pub task_threshold: i32,
    /// Water timer limit factor A global.
    pub timer_factor_a: f32,
    /// Water timer limit factor B global.
    pub timer_factor_b: f32,
    /// Water timer per-frame step global.
    pub timer_step: f32,
    /// Sky colour value multiplier global.
    pub color_extra: f32,
    /// Default light colour global.
    pub default_color: [f32; 3],
    /// Camera id global passed to the actor check seam.
    pub camera_id: u32,
    /// Fallback light source form (the player-light global).
    pub player_light: Option<FormView>,
}

#[derive(Clone)]
pub struct FormView {
    pub form_type: u32,
    pub has_weather: bool,
    pub color_a4: u32,
    pub color: [f32; 3],
}

pub struct RefEntry {
    pub node: Option<u32>,
    pub has_next: bool,
}

pub struct ActorNode {
    pub id: u32,
    pub root: Option<u32>,
}

pub struct ActorEntry {
    pub key_type: u8,
    pub node: Option<ActorNode>,
}

pub struct LightObject {
    pub color: [f32; 3],
    pub update_count: i32,
}

pub struct LightEntry {
    pub present: bool,
    pub source: Option<FormView>,
    pub base: FormView,
    pub object: Option<LightObject>,
}

fn unpack_packed(packed: u32) -> [f32; 3] {
    [
        (packed as u8) as f32 * COLOR_SCALE,
        (((packed as u16) >> 8) as u8) as f32 * COLOR_SCALE,
        ((packed >> 16) as u8) as f32 * COLOR_SCALE,
    ]
}

fn sky_sequence(
    color: &mut [f32; 3],
    extra: f32,
    ev: &mut dyn FnMut(&str),
    sky_blend: &mut dyn FnMut() -> f32,
) {
    let _ = color;
    ev("sky_get");
    ev("sky_sample_a");
    ev("sky_sample_b");
    let value = sky_blend() * extra;
    ev(&format!("sky_apply:{value}"));
}

fn apply_form_color(
    form_type: u32,
    has_weather: bool,
    color_a4: u32,
    color: &mut [f32; 3],
    extra: f32,
    ev: &mut dyn FnMut(&str),
    weather_found: &mut dyn FnMut() -> bool,
    sky_blend: &mut dyn FnMut() -> f32,
) {
    match form_type & 0xff {
        0x37 => {
            if has_weather || weather_found() {
                sky_sequence(color, extra, ev, sky_blend);
            }
        }
        0x1e => {
            *color = unpack_packed(color_a4);
        }
        _ => {}
    }
}

/// Post-update submits shared by the node paths. `with_shadow`
/// distinguishes the dynamic path (no shadow-scene submit) from the
/// reference/actor paths. Order: shadow submit, then task submit,
/// then (threaded only) shadow queue and animation queue.
fn post_update(
    id: u32,
    flags: (bool, bool, bool),
    with_shadow: bool,
    threaded: bool,
    g: &ViewGlobals,
    ev: &mut dyn FnMut(&str),
) {
    let (update_shadow, queue_shadow, queue_animation) = flags;
    if with_shadow && update_shadow {
        ev(&format!("shadow_submit:{id}"));
    }
    if g.task_threshold > 1 {
        ev(&format!("task_submit:{id}"));
        if threaded {
            if queue_shadow {
                ev(&format!("queue_shadow:{id}"));
            }
            if queue_animation {
                ev(&format!("queue_anim:{id}"));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_view(
    st: &mut ViewState,
    g: &ViewGlobals,
    time: f32,
    skip_loaded: bool,
    refs: Vec<RefEntry>,
    actors: Vec<ActorEntry>,
    colors: &mut [FormView],
    lights: &mut [LightEntry],
    ev: &mut dyn FnMut(&str),
    is_threaded: &mut dyn FnMut() -> bool,
    update_node: &mut dyn FnMut(u32, f32, bool) -> (bool, bool, bool),
    check_actor: &mut dyn FnMut() -> bool,
    weather_found: &mut dyn FnMut() -> bool,
    sky_blend: &mut dyn FnMut() -> f32,
) {
    if st.flags24 & 1 != 0 && st.state26 == 6 && st.root_present {
        ev("update_root");
    }
    let threaded = is_threaded();
    let dynamic_node = if st.has_loaded { st.dynamic_node } else { None };
    if let Some(id) = dynamic_node {
        if !skip_loaded {
            ev(&format!("update_node:{id}"));
            let flags = update_node(id, time, threaded);
            post_update(id, flags, false, threaded, g, ev);
        }
    }
    let water_effective = st.flags24 & 1 == 0 && st.water_present;
    if st.ref_count_aa > 0 && st.ref_expected_a8 == st.ref_count_aa && st.state26 != 0 && !st.water_ce {
        st.water_timer = 0.0;
        st.water_ce = true;
        st.water_cf = false;
    }
    if st.water_d2 && water_effective && st.state26 == 6 {
        st.water_d0 = true;
        st.water_ce = false;
        st.water_cf = false;
        if water_effective {
            ev("water_enable");
        }
        st.water_d2 = false;
    }
    if st.water_ce {
        if st.water_timer >= g.timer_factor_a * g.timer_factor_b {
            if water_effective && !st.water_d0 {
                ev("water_enable");
            }
            st.water_d0 = true;
            st.water_ce = false;
            st.water_cf = false;
        }
        st.water_timer += g.timer_step;
    }
    if !st.has_loaded {
        return;
    }
    if skip_loaded {
        for entry in &refs {
            if !(entry.has_next || entry.node.is_some()) {
                break;
            }
            if let Some(id) = entry.node {
                ev(&format!("update_node:{id}"));
                let flags = update_node(id, time, threaded);
                post_update(id, flags, true, threaded, g, ev);
            }
        }
        return;
    }
    for actor in &actors {
        if let Some(node) = &actor.node {
            if node.root != dynamic_node && (actor.key_type != 0x25 || check_actor()) {
                ev(&format!("update_node:{}", node.id));
                let flags = update_node(node.id, time, threaded);
                post_update(node.id, flags, true, threaded, g, ev);
            }
        }
    }
    for form in colors.iter_mut() {
        let (t, w, packed) = (form.form_type, form.has_weather, form.color_a4);
        apply_form_color(t, w, packed, &mut form.color, g.color_extra, ev, weather_found, sky_blend);
    }
    for light in lights.iter_mut() {
        if !light.present {
            continue;
        }
        let mut color = g.default_color;
        let source = light.source.as_ref().or(g.player_light.as_ref());
        if let Some(src) = source {
            let (t, w, packed) = (src.form_type, src.has_weather, src.color_a4);
            apply_form_color(t, w, packed, &mut color, g.color_extra, ev, weather_found, sky_blend);
        }
        if (light.base.form_type & 0xff) as u8 == 0x1e {
            let packed = unpack_packed(light.base.color_a4);
            color[0] = packed[0] * color[0];
            color[1] = packed[1] * color[1];
            color[2] = packed[2] * color[2];
            if let Some(obj) = &mut light.object {
                obj.color = color;
                obj.update_count = obj.update_count.wrapping_add(1);
            }
        }
    }
}
