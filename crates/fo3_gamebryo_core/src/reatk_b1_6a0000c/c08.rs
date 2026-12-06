//! Rows 0x006bb970, 0x006bc360, 0x006bd420.
//! Unidentified callees and globals are received as seams.

use crate::reatk_b1_6a0000c::Vec3f;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeB {
    pub form_type: u32,
    pub scene: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActivateState {
    pub node: Option<NodeB>,
    pub has_unk28: bool,
    pub value50: f32,
    pub field5a4: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActivateInput {
    pub data_present: bool,
    pub obj: Option<i32>,
    pub obj_flags: u32,
    pub listener: Option<i32>,
    pub player_flag: bool,
    pub busy: bool,
    pub pos_a: Vec3f,
    pub pos_b: Vec3f,
    pub view: Option<Vec3f>,
    pub data78: Option<i32>,
    pub sub_valid: bool,
}

/// 0x006bb970: every failed guard runs the same failure call and
/// returns: node and field 0x28 present, form type != 0x1b, scene
/// present, scene data present, object present. On success: run the
/// pre-call with the object; only when (flags & 0x7f) is 4 or 5,
/// construct the effect, set the listener mode 6 when a listener
/// exists, run the player update when its flag holds, set value50
/// to 10000 when the stream is not busy, run the player action with
/// the node and value50, fetch both positions, and when not busy
/// recompute value50 from the view offset (also stored to field
/// 0x5a4) and set the range; then, when the sub data exists,
/// construct the sub effect and register or destroy it.
pub fn activate_object(state: &mut ActivateState, input: &ActivateInput, mut event: impl FnMut(String)) {
    let node = match state.node {
        Some(node) if state.has_unk28 => node,
        _ => {
            event("fail".to_string());
            return;
        }
    };
    if node.form_type == 0x1b {
        event("fail".to_string());
        return;
    }
    if node.scene.is_none() {
        event("fail".to_string());
        return;
    }
    if !input.data_present {
        event("fail".to_string());
        return;
    }
    let obj = match input.obj {
        Some(obj) => obj,
        None => {
            event("fail".to_string());
            return;
        }
    };
    event(format!("pre:{obj}"));
    let kind = input.obj_flags & 0x7f;
    if kind != 4 && kind != 5 {
        event("fail".to_string());
        return;
    }
    event(format!("construct_effect:{obj}"));
    if let Some(listener) = input.listener {
        event(format!("listener_set:{listener}"));
    }
    if input.player_flag {
        event("player_update".to_string());
    }
    if !input.busy {
        state.value50 = 10000.0;
    }
    event(format!("player_action:3:{}", state.value50));
    event("get_pos".to_string());
    if !input.busy {
        if let Some(view) = input.view {
            let offset = view.sub(input.pos_a);
            let value = input.pos_b.dot(offset);
            state.value50 = value;
            state.field5a4 = value;
            event(format!("set_range:{value}"));
        }
    }
    if let Some(extra) = input.data78 {
        event(format!("construct_sub:{extra}"));
        if input.sub_valid {
            event("register_sub".to_string());
        } else {
            event("destroy_sub".to_string());
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActorPair {
    pub id: i32,
    pub active: bool,
    pub process: Option<i32>,
}

/// 0x006bc360: when enabled, resolve the source actor and the target
/// object; when the actor exists and is active, call the actor
/// method with the target; when the target exists and the actor has
/// a process, call the process method with (actor, target).
pub fn apply_pair(enabled: bool, actor: Option<ActorPair>, other: Option<i32>, mut event: impl FnMut(String)) {
    if enabled {
        if let Some(actor) = actor {
            if actor.active {
                event(format!("actor_method:{}:{}", actor.id, other.unwrap_or(0)));
                if let Some(other_id) = other {
                    if let Some(process) = actor.process {
                        event(format!("process_method:{process}:{}:{other_id}", actor.id));
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundForm {
    pub static_atten: f32,
    pub min: u32,
    pub max: u32,
    pub a: i32,
    pub b: i32,
    pub shorts: [i16; 5],
    pub short5a: i16,
    pub byte5c: u8,
    pub data_flags: u32,
    pub atten_byte: u8,
}

/// 0x006bd420: no form means return 0 with no calls. Otherwise set
/// the static attenuation; min defaults to 0xe and max to 0x3c when
/// zero; set the a/b pair when either is nonzero; set the range
/// (min * 5.0, max * 100.0); set the five shorts, the 0x5a short and
/// the 0x5c byte; data flag 1 sets output flag 0x40 and applies the
/// attenuation byte; data flag 0x800 sets output flag 0x8000000;
/// data flag 0x1000 sets bit 1 of the caller's flags when present;
/// finally add the converted data flags and return the result.
pub fn configure_sound(
    form: Option<&SoundForm>,
    flags_out: Option<&mut u32>,
    convert: impl Fn(u32) -> u32,
    mut event: impl FnMut(String),
) -> u32 {
    let form = match form {
        Some(form) => form,
        None => return 0,
    };
    let mut flags: u32 = 0;
    event(format!("set_atten:{}", form.static_atten));
    let mut min = form.min;
    let mut max = form.max;
    if min == 0 {
        min = 0xe;
    }
    if max == 0 {
        max = 0x3c;
    }
    if form.a != 0 || form.b != 0 {
        event(format!("set_ab:{}:{}", form.a, form.b));
    }
    event(format!("set_range:{}:{}", min * 5, max * 100));
    event(format!(
        "set_shorts:{}:{}:{}:{}:{}",
        form.shorts[0], form.shorts[1], form.shorts[2], form.shorts[3], form.shorts[4]
    ));
    event(format!("set_5a:{}", form.short5a));
    event(format!("set_byte:{}", form.byte5c));
    if form.data_flags & 1 != 0 {
        flags |= 0x40;
        event(format!("set_atten_byte:{}", form.atten_byte));
    }
    if form.data_flags & 0x800 != 0 {
        flags |= 0x800_0000;
    }
    if let Some(out) = flags_out {
        if form.data_flags & 0x1000 != 0 {
            *out |= 1;
        }
    }
    flags |= convert(form.data_flags);
    flags
}
