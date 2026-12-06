//! Module m04: the per-frame update at 0x006a92b0. A lifetime check
//! runs first (dt >= 60 notifies slot 0xc4 with 1), then, for
//! non-negative dt, a state switch: state 0 stores 1 and falls into the
//! state-1 body; state 1 moves the object while flag bit 5 is clear;
//! state 2 resolves a named info record and resets on any defect.
//! Position reads go through the virtual slot 0x1f4 getter each time
//! (the original re-reads it; the input supplies the successive values
//! in call order).

use super::{ev, Events, Point3};

#[derive(Default)]
pub struct UpdateSelf {
    /// Flags word at 0x08; bit 5 gates the state-1 body.
    pub flags_08: u32,
    /// State field at 0xa4.
    pub state_a4: i32,
    /// Speed field at 0x80 (multiplied by dt for the move step).
    pub speed_80: f32,
    /// Accumulated travel field at 0x84.
    pub accum_84: f32,
    /// Whether the child node pointer at 0xb8 is set.
    pub has_node_b8: bool,
}

/// Callee results and external values, consumed in call order.
pub struct UpdateInput {
    /// Height source value (the 0x3c8 field of the object returned by
    /// the 0x00764ea0 callee), scaled by 6.999040126800537.
    pub height_source: f32,
    /// Successive position-getter results, in call order.
    pub position_reads: Vec<Point3>,
    /// Result of the moved check (slot 0x30c).
    pub moved: bool,
    /// Length-callee result for the position delta.
    pub delta_length: f32,
    /// The travel limit constant the accumulator is compared against.
    pub travel_limit: f32,
    /// Successive entity-getter (slot 0x1d0) results in state 1: the
    /// original calls it twice (test, then use).
    pub state1_entity_present: Vec<bool>,
    /// State 2: the entity's 0x0c field when the entity getter returns
    /// an entity, or None for no entity (the lookup then uses 0).
    pub state2_entity_form: Option<u32>,
    /// State 2: whether the form lookup returned a record.
    pub lookup_found: bool,
    /// State 2: the named info record fields (0x30, 0x34, 0x44), or
    /// None when the record lookup returned null.
    pub info: Option<(i32, i32, i32)>,
}

fn bit5(flags: u32) -> bool {
    (flags >> 5) & 1 == 1
}

fn scale_height(v: f32) -> f32 {
    (v as f64 * 6.999040126800537) as f32
}

pub fn update_frame(me: &mut UpdateSelf, input: &UpdateInput, dt: f32, events: &mut Events) {
    if dt >= 60.0 {
        ev(events, "v0c4:1");
    }
    if dt >= 0.0 {
        match me.state_a4 {
            0 => {
                me.state_a4 = 1;
                update_state1(me, input, dt, events);
            }
            1 => update_state1(me, input, dt, events),
            2 => update_state2(me, input, dt, events),
            _ => {}
        }
    }
}

fn update_state1(me: &mut UpdateSelf, input: &UpdateInput, dt: f32, events: &mut Events) {
    if bit5(me.flags_08) {
        return;
    }
    let mut reads = input.position_reads.iter();
    let mut entities = input.state1_entity_present.iter();
    let h = scale_height(input.height_source);
    ev(events, "v1f4");
    let head = reads.next().copied().unwrap_or_default();
    if h >= head.z {
        ev(events, "v1f4");
        let pos = reads.next().copied().unwrap_or_default();
        ev(events, &format!("v304:{},{},{},0,0,1", pos.x, pos.y, pos.z));
    }
    let step = Point3::new(0.0, me.speed_80 * dt, 0.0);
    ev(events, "v1f4");
    let old = reads.next().copied().unwrap_or_default();
    ev(events, &format!("v250:{},{},{},{},0xf", dt, step.x, step.y, step.z));
    ev(events, &format!("v30c:{}", input.moved));
    if input.moved {
        ev(events, "v1f4");
        let new_pos = reads.next().copied().unwrap_or_default();
        ev(events, "v1d0");
        let tested = entities.next().copied().unwrap_or(false);
        if tested {
            ev(events, "v1d0");
            let _used = entities.next().copied().unwrap_or(false);
            ev(
                events,
                &format!("entity58={},{},{}", new_pos.x, new_pos.y, new_pos.z),
            );
        }
        let delta = Point3::new(new_pos.x - old.x, new_pos.y - old.y, new_pos.z - old.z);
        let _ = delta;
        let t = me.accum_84 + input.delta_length;
        me.accum_84 = t;
        if t > input.travel_limit {
            ev(events, "v0c4:1");
        }
        if me.has_node_b8 {
            ev(events, &format!("b8_tick:{dt}"));
        }
    }
}

fn update_state2(me: &mut UpdateSelf, input: &UpdateInput, dt: f32, events: &mut Events) {
    ev(events, "v1d0");
    let form = input.state2_entity_form.unwrap_or(0);
    ev(events, &format!("lookup:{form}"));
    if input.lookup_found {
        ev(events, "find_info:0xdc0a00");
        let bad = match input.info {
            None => true,
            Some((f30, f34, f44)) => f34 > f30 || f44 == 0,
        };
        if bad {
            ev(events, "ref_reset:0");
            ev(events, "self_260:1");
            ev(events, "v0c4:1");
        }
    } else {
        ev(events, "v0c4:1");
        ev(events, "self_260:1");
    }
    if me.has_node_b8 {
        ev(events, &format!("b8_tick:{dt}"));
    }
}
