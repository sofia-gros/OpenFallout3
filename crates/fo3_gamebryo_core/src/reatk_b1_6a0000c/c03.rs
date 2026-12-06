//! Rows 0x006a8660, 0x006a8de0, 0x006aad90, 0x006ad840.
//! Unidentified callees and globals are received as seams.

use crate::reatk_b1_6a0000c::Vec3f;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActorInfo {
    pub id: i32,
    pub dead: bool,
    pub scale: f32,
    pub y_base: f32,
    pub z_extra: f32,
    pub is_player: bool,
    pub scene: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightData {
    pub color_packed: u32,
    pub dimmer: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightConsts {
    pub time_add: f32,
    pub time_mul: f32,
    pub base_value: f32,
    pub x_mul: f32,
    pub y_add: f32,
    pub z_mul: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LightState {
    pub light: Option<i32>,
    pub actor: Option<ActorInfo>,
    pub data: Option<LightData>,
}

/// 0x006a8660: only when no light exists yet, an actor is present and
/// alive, the global counter is within its bound, and the light data
/// record exists: create the light; unpack the color bytes (r, g, b)
/// and scale them; set the offset ((base + time_add) * time_mul, 0, 0);
/// set the dimmer; register with the global listener when present;
/// set the position from the actor scale and the constant seams;
/// attach to the scene (player scene when the actor is the player);
/// attach to the actor; increment the global counter.
#[allow(clippy::too_many_arguments)]
pub fn spawn_light(
    state: &mut LightState,
    counter: &mut i32,
    within_bound: bool,
    consts: LightConsts,
    listener_present: bool,
    player_scene: i32,
    mut event: impl FnMut(String),
) {
    let actor = state.actor;
    if state.light.is_none() {
        if let Some(actor) = actor {
            if !actor.dead && within_bound {
                if let Some(record) = state.data {
                    state.light = Some(0);
                    event("create_light".to_string());
                    let c = record.color_packed;
                    let r = (c & 0xff) as u8;
                    let g = ((c >> 8) & 0xff) as u8;
                    let b = ((c >> 16) & 0xff) as u8;
                    event(format!("set_color:{r}:{g}:{b}"));
                    event("scale_color".to_string());
                    let offset = (consts.base_value + consts.time_add) * consts.time_mul;
                    event(format!("set_offset:{offset}"));
                    event(format!("set_dimmer:{}", record.dimmer));
                    if listener_present {
                        event("register_light".to_string());
                    }
                    let x = actor.scale * consts.x_mul;
                    let y = (actor.y_base + consts.y_add) * actor.scale;
                    let z = actor.scale * consts.z_mul + actor.z_extra;
                    event(format!("set_pos:{x}:{y}:{z}"));
                    let scene = if actor.is_player { player_scene } else { actor.scene };
                    event(format!("attach_scene:{scene}"));
                    event("attach_actor".to_string());
                    *counter += 1;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaveFormB {
    pub field_a0: i32,
    pub field_80: i32,
    pub field_84: i32,
    pub type_: i32,
    pub field_a8: i32,
    pub object_value: Option<f32>,
}

/// 0x006a8de0: save the base part, then write a0, 80, 84 (only when
/// version < 100), type and a8 in order; when type == 2 also write the
/// object value (0.0 when there is no object).
pub fn save_form_b(form: &SaveFormB, version: u8, mut event: impl FnMut(String)) {
    event("save_base".to_string());
    event(format!("w4:a0:{}", form.field_a0));
    event(format!("w4:80:{}", form.field_80));
    if version < 100 {
        event(format!("w4:84:{}", form.field_84));
    }
    event(format!("w4:type:{}", form.type_));
    event(format!("w4:a8:{}", form.field_a8));
    if form.type_ == 2 {
        let value = form.object_value.unwrap_or(0.0);
        event(format!("w4:val:{value}"));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackRecord {
    pub reference: Option<Vec3f>,
    pub position: Vec3f,
    pub target: Vec3f,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackOutput {
    pub position: Vec3f,
    pub rotation: (f32, f32, f32),
}

/// 0x006aad90: when a reference exists, the record position becomes
/// the reference position; the output position copies the record
/// position; the subject is moved with (dt, direction length, speed,
/// update flag) where the flag is (current - previous > threshold);
/// pitch = atan2(dir.z, horizontal length), heading = atan2(dir.x,
/// dir.y); the output rotation is built from (heading, 0, -pitch).
pub fn update_tracking(
    record: &TrackRecord,
    dt: f32,
    speed: f32,
    current_time: f32,
    previous_time: f32,
    threshold: f32,
    mut event: impl FnMut(String),
) -> TrackOutput {
    let position = record.reference.unwrap_or(record.position);
    let direction = record.target.sub(position);
    let update = current_time - previous_time > threshold;
    event(format!("move:{dt}:{}:{speed}:{update}", direction.length()));
    let flat = Vec3f { z: 0.0, ..direction };
    let horizontal = flat.length();
    let pitch = (direction.z as f64).atan2(horizontal as f64) as f32;
    let heading = (direction.x as f64).atan2(direction.y as f64) as f32;
    TrackOutput { position, rotation: (heading, 0.0, -pitch) }
}

/// 0x006ad840: when the actor path applies, return the actor field;
/// else when the non-actor path applies and its reference exists,
/// return the reference value; otherwise return 0.
pub fn caster_id(actor_field: Option<i32>, other_ref_value: Option<i32>) -> i32 {
    if let Some(value) = actor_field {
        return value;
    }
    if let Some(value) = other_ref_value {
        return value;
    }
    0
}
