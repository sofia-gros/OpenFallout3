//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c09.rs

#[cfg(test)]
#[path = "c09_tests.rs"]
mod tests;

/// 0x004333f0: when the object is an actor, reset it and notify the
/// manager.
pub fn reset_actor(is_actor: bool, event: &mut dyn FnMut(&str)) {
    if is_actor {
        event("reset");
        event("notify");
    }
}

#[derive(Clone, Copy)]
pub struct CellH {
    pub id: u32,
    pub interior: bool,
    pub height: f32,
    pub x: i32,
    pub y: i32,
    /// Height-probe result: Some(h) when the probe succeeds.
    pub probe: Option<f32>,
}

/// 0x00434200: water/ground height. With a cell: return its probe height
/// on success, the global sentinel when it is interior, else start from
/// its height. Without a cell: return the current cell's probe result
/// (the original returns the output variable unconditionally; a failed
/// probe leaves it undefined — modelled as 0.0 and recorded in STATUS),
/// else use the world cell at the position (its height) or the world
/// default. Finally scan the 3x3 neighbourhood (skipping the base cell
/// itself) for the first cell whose probe succeeds.
pub fn water_height(cell: Option<CellH>, current: Option<CellH>,
                    global_sentinel: f32, world_default: f32,
                    global_xy: (i32, i32),
                    world_at_pos: &mut dyn FnMut() -> Option<CellH>,
                    world_at_xy: &mut dyn FnMut(i32, i32) -> Option<CellH>) -> f32 {
    let mut rate = global_sentinel;
    let mut effective = cell;
    if let Some(c) = cell {
        if let Some(h) = c.probe { return h; }
        if c.interior { return global_sentinel; }
        rate = c.height;
    } else if let Some(cur) = current {
        return cur.probe.unwrap_or(0.0);
    } else {
        match world_at_pos() {
            Some(c) => { rate = c.height; effective = Some(c); }
            None => return world_default,
        }
    }
    let (base_x, base_y) = match effective {
        Some(c) => (c.x, c.y),
        None => global_xy,
    };
    let mut other = 0.0f32;
    for x in base_x - 1..base_x + 2 {
        for y in base_y - 1..base_y + 2 {
            if let Some(p) = world_at_xy(x, y) {
                if effective.map(|c| c.id) != Some(p.id) {
                    if let Some(h) = p.probe {
                        other = h;
                        return other;
                    }
                }
            }
        }
    }
    rate
}

pub struct WorldState {
    pub data_present: bool,
    pub interior: bool,
    pub busy: bool,
    pub grid_x: i32,
    pub grid_y: i32,
    /// The player-busy check (flag51 || flag52).
    pub player_busy: bool,
}

/// 0x00439720: world update around a position. Early-out when there is
/// no data handler, the world is interior, or an update is already
/// running. Reload path and refresh path follow the trace exactly;
/// callees are named seams recorded as events. `ground_z` is the height
/// result of the ground probe seam.
pub fn update_world(pos: (f32, f32), player_pos: (f32, f32), reload: bool,
                    st: &mut WorldState, ground_z: f32,
                    event: &mut dyn FnMut(&str)) {
    let _ = pos;
    if !st.data_present || st.interior { return; }
    if st.busy { return; }
    st.busy = true;
    if reload {
        event("grid_reset");
        event("set_f4c96c");
        event("clear_ref");
        event("terrain_clear");
        event(&format!("terrain_load:{}:{}:15", player_pos.0 as i32, player_pos.1 as i32));
        event(&format!("grid_set:{}:{}", st.grid_x, st.grid_y));
        event("step_a:false:0");
        event("step_b:false");
        event("step_c:false");
        event("step_d");
        event("mgr:4");
        event(&format!("ground_z:{ground_z}"));
        event("flag67:false");
        event("fly_to");
        event("flag67:true");
        if !st.player_busy {
            event("ui:1:false");
        }
        event("cells_apply");
        event("proc_a");
        event("proc_b");
    } else {
        event(&format!("grid_set:{}:{}", st.grid_x, st.grid_y));
        event("step_c:true");
        event("step_d");
    }
    event("step_e");
    event("root_update");
    event("step_b:false");
    event("data_update");
    st.busy = false;
}
