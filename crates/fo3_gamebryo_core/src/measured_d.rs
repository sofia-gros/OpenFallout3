//! Sky atmosphere init, event queue handler, water record/update handlers.
//! Addresses (evidence): 0x00575790, 0x00567c60, 0x00573170, 0x00573ea0.

// ---------- 0x00575790 sky atmosphere init ----------
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }

#[derive(Default)]
pub struct SkyState {
    pub root_children: Vec<u32>,
    pub quad_selective: bool,
    pub quad_translate: Vec3,
    pub atmosphere: Option<u32>,
    pub atmosphere_selective: bool,
    pub fog: Option<u32>,
    pub fog_calls: Vec<(i32, u32)>,
    pub init_calls: u32,
}

/// Returns the atmosphere node id chosen, or None for the early return.
pub fn sky_atmosphere_init(
    st: &mut SkyState,
    sky_root: u32,
    fog: u32,
    no_sky: bool,
    camera_child0_translate: Vec3,
    stream_loads: bool,
    model_root_is_node: Option<bool>, // None = no model root
    model_root_id: u32,
    model_child0_id: u32,
    kindof_node: bool,
) -> Option<u32> {
    st.init_calls += 1; // sky-object init seam runs first, unconditionally
    let _ = sky_root;
    if !no_sky {
        // create sky quad seam: quad id represented by translate/selective effects
        st.quad_selective = true;
        st.quad_translate = camera_child0_translate;
        // new node(0), selective, attach quad, root attach node (node id = u32::MAX sentinel seam)
        st.root_children.push(u32::MAX);
    }
    let mut chosen: Option<u32> = None;
    if stream_loads {
        if let Some(is_node) = model_root_is_node {
            if is_node {
                chosen = Some(model_child0_id);
            } else if kindof_node {
                chosen = Some(model_root_id);
            }
        }
        let node = chosen?;
        st.atmosphere = Some(node);
        st.atmosphere_selective = true;
        st.root_children.push(node);
    }
    st.fog = Some(fog);
    st.fog_calls.push((0, fog));
    chosen
}

// ---------- 0x00567c60 event handler ----------
pub struct EventCtx {
    pub special: bool,
    pub parent_child_base: Option<usize>, // raw child pointer value (byte address seam)
    pub player_id: u32,
}

/// All paths return false in canon.
pub fn event_dispatch(
    ctx: &EventCtx,
    queued: bool,
    event_owner: usize,
    resolve: &dyn Fn(u32) -> Option<u32>,
    event_owner_handle: u32,
    event_payload_handle: u32,
    target_script: &dyn Fn(u32) -> u32,
    enqueue: &mut dyn FnMut(u32, i32),
    run_script: &mut dyn FnMut(u32),
) -> bool {
    let target: Option<u32>;
    if ctx.special {
        let current: usize = match ctx.parent_child_base {
            Some(base) => base + 16, // char* + 16, element size 1 byte
            None => 0,
        };
        if event_owner != current {
            return false;
        }
        target = resolve(event_payload_handle);
    } else {
        if resolve(event_owner_handle) != Some(ctx.player_id) {
            return false;
        }
        target = resolve(event_payload_handle);
    }
    if let Some(t) = target {
        if queued {
            enqueue(t, 5);
            return false;
        }
        run_script(target_script(t));
    }
    false
}

// ---------- shared water globals ----------
#[derive(Default, Clone, PartialEq, Debug)]
pub struct WaterGlobals {
    pub flag48: bool,
    pub height: f32,
    pub flag4a: bool,
    pub water_type: u32,
}

// ---------- 0x00573170 water record handler ----------
#[derive(Clone, PartialEq, Debug)]
pub struct WaterRecord {
    pub reference: u32,
    pub body: u32,
    pub water: u32,
    pub group: u32,
    pub source_handle: u32,
}

pub struct WaterEventInput {
    pub source: Option<u32>,       // resolved reference (None = unresolved)
    pub water_ref: Option<u32>,    // resolved water reference
    pub water_restricted: bool,    // seam: cast+IsRestricted result
    pub unrestricted_global: bool, // global allow flag
    pub group: Option<u32>,
    pub reference_handle: u32,
    pub player_handle: u32,
    pub player_cell_height: f32,
    pub extra_water_type: Option<u32>, // extra entry ref base water type, if entry exists
    pub player_cell_water_type: u32,
    pub source_deleted: bool,
    pub body: Option<u32>, // resolved physics body via scene chain seam
    pub process_calls: Vec<WaterRecord>,
}

pub fn water_record_handle(
    ev: &mut WaterEventInput,
    globals: &mut WaterGlobals,
    records: &mut Vec<WaterRecord>,
) -> bool {
    let water_ref = match ev.water_ref {
        None => return false,
        Some(w) => w,
    };
    if !ev.unrestricted_global && ev.water_restricted {
        return false;
    }
    let group = ev.group.unwrap_or(0);
    let source = match ev.source {
        None => {
            if ev.reference_handle == ev.player_handle {
                globals.flag48 = false;
                globals.height = ev.player_cell_height;
                globals.flag4a = false;
                globals.water_type = ev.extra_water_type.unwrap_or(ev.player_cell_water_type);
                return true;
            }
            return false;
        }
        Some(s) => s,
    };
    if ev.source_deleted {
        return false;
    }
    match ev.body {
        Some(body) => {
            if !records.iter().any(|r| r.body == body) {
                records.push(WaterRecord {
                    reference: source,
                    body,
                    water: water_ref,
                    group,
                    source_handle: ev.reference_handle,
                });
            }
        }
        None => {
            ev.process_calls.push(WaterRecord {
                reference: source,
                body: 0,
                water: water_ref,
                group,
                source_handle: ev.reference_handle,
            });
        }
    }
    true
}

// ---------- 0x00573ea0 water update handler ----------
pub struct WaterUpdateInput {
    pub destination: Option<u32>,
    pub destination_handle: u32,
    pub player_current_form: u32,
    pub player_id: u32,
    pub source: Option<u32>,
    pub water_restricted: bool,
    pub unrestricted_global: bool,
    pub source_pos_z: f32,
    pub water_type: u32,
    pub manager_flag: bool,      // global update-available flag seam
    pub queue_present: bool,     // global queue object present seam
}

#[derive(Default)]
pub struct WaterUpdateEffects {
    pub trace: Vec<&'static str>,
    pub update_arg: Option<(u32, u32, u32)>,
    pub post: Option<(u32, i32, i32)>,
}

pub fn water_update_handle(
    inp: &WaterUpdateInput,
    globals: &mut WaterGlobals,
    fx: &mut WaterUpdateEffects,
) -> bool {
    let destination = match inp.destination {
        None => {
            if inp.destination_handle == inp.player_current_form {
                let _source = match inp.source {
                    None => return false,
                    Some(s) => s,
                };
                if !inp.unrestricted_global && inp.water_restricted {
                    return false;
                }
                globals.height = inp.source_pos_z;
                globals.flag48 = true;
                globals.flag4a = true;
                globals.water_type = inp.water_type;
                return true;
            }
            return false;
        }
        Some(d) => d,
    };
    let source = match inp.source {
        None => return false,
        Some(s) => s,
    };
    if !inp.unrestricted_global && inp.water_restricted {
        return false;
    }
    if destination == inp.player_id {
        globals.water_type = inp.water_type;
    }
    fx.update_arg = Some((source, destination, 0));
    fx.trace.push("build_update");
    fx.trace.push("notify_update");
    if inp.manager_flag && inp.queue_present {
        fx.trace.push("queue_route");
    } else {
        fx.trace.push("manager_route");
    }
    fx.post = Some((destination, 0, 1));
    fx.trace.push("post");
    true
}
