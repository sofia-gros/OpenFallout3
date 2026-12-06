// 0x0056d6f0: snap an actor to its computed position and clear a state bit.
pub fn snap_actor(has_state: bool, state_flags: u32, events: &mut Vec<String>) -> u32 {
    events.push("compute_position".into());
    events.push("set_position".into());
    if has_state {
        events.push("clear_state_bit".into());
        state_flags & !0x20
    } else {
        state_flags
    }
}
