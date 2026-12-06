//! VA 0x005b6500: SimpleDecal finalize (property attach sequence) and
//! VA 0x005a09d0: timed effect tick (chance computation + bound record).
//! Scene-graph operations are recorded as events in order.

#[derive(Default)]
pub struct DecalIn {
    pub has_scene_object: bool,
    pub specular: f32,
    pub flag_first: bool,
    pub flag_second: bool,
    pub texture_created: bool,
    pub shader_flag1: bool,
    pub shader_flag3: bool,
    pub flag_before_float: bool,
    pub float_before: f32,
    pub scalar_state: i32,
    pub target_flagged: bool,
    pub lighting_global_bits: u32,
    pub has_texture_set: bool,
    pub permanent: bool,
    pub queued: bool,
    pub tail_count: u32,
    pub tail_limit: u32,
    pub has_parent: bool,
    pub parent_has_decal_node: bool,
    pub vertex_count: u32,
}

#[derive(Default, PartialEq, Debug)]
pub struct DecalOut {
    pub events: Vec<String>,
    pub tail_count: u32,
    pub was_playing: bool,
    pub result: bool,
}

/// VA 0x005b6500.
pub fn finalize_decal(input: &DecalIn) -> DecalOut {
    let mut out = DecalOut { tail_count: input.tail_count, ..Default::default() };
    if !input.has_scene_object {
        out.was_playing = true;
        return out;
    }
    let ev = &mut out.events;
    ev.push("material:alpha".into());
    ev.push("alpha-property:test-mode-4:ref-128".into());
    if input.texture_created { ev.push("stencil:draw-mode-3".into()); }
    let mut shader_used = false;
    if input.shader_flag1 {
        shader_used = true;
        if input.shader_flag3 {
            ev.push("shader:flag11".into());
            if input.flag_before_float {
                ev.push("shader:flag28".into());
                ev.push("shader:intensity-opacity".into());
            }
        }
        ev.push("shader:flag27".into());
        if input.target_flagged { ev.push("shader:flag53".into()); }
        ev.push("attach:shader".into());
    } else {
        if input.has_texture_set && (input.lighting_global_bits & 32) == 0 {
            ev.push("lighting:texture".into());
        }
        ev.push("lighting:flag27".into());
        if input.target_flagged { ev.push("lighting:flag53".into()); }
        ev.push("attach:lighting".into());
        if input.lighting_global_bits & 32 != 0 {
            ev.push(format!("lighting:yellow-colors:{}", input.vertex_count));
        }
    }
    let _ = shader_used;
    ev.push("recurse-update-type".into());
    ev.push(if input.permanent { "name:permanent".into() } else { "name:temp".into() });
    ev.push("prepare".into());
    ev.push("process-property-tree:5".into());
    if !input.permanent {
        if input.queued {
            ev.push("manager:remove-queued".into());
        } else {
            ev.push("manager:add-tail".into());
            out.tail_count += 1;
            if out.tail_count > input.tail_limit {
                ev.push("manager:remove-head".into());
                out.tail_count -= 1;
            }
        }
    }
    if !input.has_parent {
        out.was_playing = true;
        return out;
    }
    if !input.parent_has_decal_node { ev.push("decal-node:create".into()); }
    ev.push("decal-node:attach".into());
    ev.push("copy-transform".into());
    ev.push("update".into());
    ev.push("shadow-scene:add".into());
    ev.push("add-head-to-list".into());
    ev.push("refresh-geometry".into());
    out.was_playing = true;
    out.result = true;
    out
}

/// VA 0x005a09d0 helpers: level from the name tag and the resulting chance.
/// `marker` is the seam result of the substring search (position of the tag
/// character at offset 3), `default_level` / `chance_factor` are global seams.
pub fn effect_level(tag_digit: Option<char>, default_level: i32) -> i32 {
    match tag_digit {
        Some(c) => c as i32 - '0' as i32,
        None => default_level,
    }
}
pub fn effect_chance(level: i32, chance_factor: f32) -> f32 {
    level as f32 * chance_factor * 100.0
}
/// Random gate in the body: roll (0..=100 seam) <= chance.
pub fn chance_passes(roll: i32, chance: f32) -> bool { (roll as f32) <= chance }
/// World-space conversion seam factor application (toWorld in the body).
pub fn to_world(v: f32, world_scale: f32) -> f32 { v * world_scale }
/// Linear impulse speed: length * (1 - rand_range/100).
pub fn linear_speed(length: f32, rand_range_result: f32) -> f32 {
    length * (1.0 - rand_range_result / 100.0)
}
/// Angular impulse speed: length * (rand(0,20)/100 + 90).
pub fn angular_speed(length: f32, rand_0_20: f32) -> f32 {
    length * (rand_0_20 / 100.0 + 90.0)
}
