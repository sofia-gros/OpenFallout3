//! Stateful services: weight application, geometry copy, cached result
//! lookup and the staged chain tick (addresses in MAPPING.md).
//! Callees and virtual calls are seams; nothing is invented.

// ---------- 00599550 ----------
/// Weight-application state (handle, service argument, init flag).
pub struct WeightState {
    pub handle: u32,
    pub argument: u32,
    pub initialized: bool,
}
/// 00599550: for each of 16 indices, fetch the provider (logged per
/// iteration, as the body re-fetches it) and its weight; weights in
/// (0, 1] lazily initialise the state once and are applied in order.
pub fn apply_weights(state: &mut WeightState, weight_at: &mut dyn FnMut(i32) -> f64, log: &mut Vec<String>) {
    for i in 0..16 {
        log.push("provider".to_string());
        let weight = weight_at(i) as f32;
        if weight > 0.0 && weight <= 1.0 {
            if !state.initialized {
                log.push(format!("init({})", state.handle));
                state.initialized = true;
            }
            log.push(format!("apply(0,{},{},{},{})", i, state.handle, state.argument, weight));
        }
    }
}

// ---------- 00593970 ----------
/// Holder seams: geometry/model presence and the two holder fields
/// passed to the first extra-data object.
pub struct GeomHolder {
    pub has_geom: bool,
    pub has_model: bool,
    pub field14: i32,
    pub field18: i32,
}
/// Skin seam of the cloned node: partition presence.
pub struct SkinInfo {
    pub has_partition: bool,
}
/// Result of the geometry copy build.
pub struct GeomOut {
    pub has_node: bool,
    pub model_replaced: bool,
    pub partition_set: bool,
    pub extras: Vec<String>,
}
/// 00593970: clear the output, clone the node, replace its model with a
/// copy, re-point the skin partition at a copy, and attach two extra
/// data objects (the first only when its creation seam succeeds).
pub fn build_geometry_copy(holder: Option<&GeomHolder>, skin: Option<SkinInfo>, extra_created: bool, log: &mut Vec<String>) -> GeomOut {
    let mut out = GeomOut { has_node: false, model_replaced: false, partition_set: false, extras: Vec::new() };
    log.push("out_clear".to_string());
    let holder = match holder {
        Some(h) if h.has_geom && h.has_model => h,
        _ => return out,
    };
    log.push("clone_node".to_string());
    out.has_node = true;
    log.push("copy_model".to_string());
    log.push("replace_model".to_string());
    out.model_replaced = true;
    if let Some(skin) = skin {
        if skin.has_partition {
            log.push("copy_partition".to_string());
            log.push("set_partition".to_string());
            out.partition_set = true;
        }
    }
    if extra_created {
        log.push("attach_extra1".to_string());
        out.extras.push(format!("extra1({},{})", holder.field14, holder.field18));
    }
    log.push("attach_extra2".to_string());
    out.extras.push("extra2".to_string());
    out
}

// ---------- 0059bac0 ----------
/// Input record seam: name text, stored length (0xffff = compute from
/// text) and the text's strlen.
pub struct InputInfo {
    pub name: Option<String>,
    pub length_field: u16,
    pub text_len: usize,
}
/// Actor seam: whether the actor's input is this input, its cache key
/// and its creation weight.
pub struct ActorInfo {
    pub input_matches: bool,
    pub key: u32,
    pub weight: f32,
}
/// Cache entry seam: reference count and the two callee results.
pub struct CacheEntry {
    pub ref_count: u32,
    pub init_ok: bool,
    pub clone_ok: bool,
}
/// All seams of the cached lookup in one input bundle.
pub struct LookupInput {
    pub enabled: bool,
    pub input: Option<InputInfo>,
    pub actor: Option<ActorInfo>,
    pub map_found: Option<i32>,
    pub cache_exists: bool,
    pub cache_entry: Option<CacheEntry>,
    pub create_result: Option<i32>,
}
/// Lookup result: the result id (None for the canon's null) and whether
/// the target's used-flag was set.
pub struct LookupOut {
    pub result: Option<i32>,
    pub target_marked: bool,
}
/// 0059bac0: under a scoped thread-local tag (30, restored on every
/// exit), validate, try the per-actor map (hit: remove and return),
/// then the shared cache; entries with ref count > 2 are cloned first,
/// others are initialised in place; finally create the result with the
/// actor weight (default 1) and mark the target used.
pub fn lookup_or_create_result(input: &LookupInput, log: &mut Vec<String>) -> LookupOut {
    log.push("tls_set(30)".to_string());
    let out = lookup_inner(input, log);
    log.push("tls_restore".to_string());
    out
}
fn lookup_inner(input: &LookupInput, log: &mut Vec<String>) -> LookupOut {
    let none = LookupOut { result: None, target_marked: false };
    let info = match &input.input {
        Some(i) => i,
        None => return none,
    };
    let name = match &info.name {
        Some(n) => n.clone(),
        None => return none,
    };
    let name_len = if info.length_field == 0xffff { info.text_len } else { info.length_field as usize };
    if !input.enabled || name_len == 0 {
        return none;
    }
    if let Some(actor) = &input.actor {
        if !actor.input_matches {
            return none;
        }
    }
    log.push("map_lookup".to_string());
    if let Some(found) = input.map_found {
        log.push("map_remove".to_string());
        return LookupOut { result: Some(found), target_marked: false };
    }
    let key = input.actor.as_ref().map(|a| a.key).unwrap_or(1);
    if !input.cache_exists {
        log.push("ensure_cache".to_string());
    }
    log.push(format!("cache_get({})", key));
    let entry = match &input.cache_entry {
        Some(e) => e,
        None => return none,
    };
    if entry.ref_count > 2 {
        log.push("create_clone".to_string());
        log.push("clone_init".to_string());
        if !entry.clone_ok {
            log.push("delete_clone".to_string());
            return none;
        }
    } else {
        log.push("entry_init".to_string());
        if !entry.init_ok {
            return none;
        }
    }
    let weight = input.actor.as_ref().map(|a| a.weight).unwrap_or(1.0);
    log.push(format!("create_result({})", weight));
    let result = input.create_result;
    if result.is_some() {
        log.push(format!("set_name({})", name));
    }
    log.push("mark_target".to_string());
    LookupOut { result, target_marked: true }
}

// ---------- 005880c0 ----------
/// Chain state fields read or written by the tick.
#[derive(Default)]
pub struct ChainState {
    pub flag_18e: bool,
    pub flag_18f: bool,
    pub flag_190: bool,
    pub flag_18b: i8,
    pub unk0c: i32,
    pub ba8_count: u32,
    pub ba8_hold: Option<f32>,
    pub stage_source_flag: i32,
}
/// The global settings seam (enable flag plus five float settings).
pub struct ChainSettings {
    pub enabled: bool,
    pub gb0: f32,
    pub gbc: f32,
    pub gc8: f32,
    pub gd4: f32,
    pub g864: f32,
}
/// Callee seams of the tick: unit random, the first component test, the
/// per-component ready tests (indices 0..3) and the staged chain tests
/// (target stages 1..3).
pub struct ChainSeams<'a> {
    pub unit_random: &'a mut dyn FnMut() -> f32,
    pub first_test: &'a mut dyn FnMut(f32, i32) -> bool,
    pub ready: &'a mut dyn FnMut(i32) -> bool,
    pub chain_test: &'a mut dyn FnMut(f32, i32) -> bool,
}
/// 005880c0: guarded tick. Preamble (no dt condition): when the gate
/// holds, emit three parameter pairs. With dt > 0, run the four-stage
/// attach chain and store the any-success byte. The previous-frame flag
/// is updated at the end, before the guard releases.
pub fn tick_chain(state: &mut ChainState, dt: f32, s: &ChainSettings, seams: &mut ChainSeams, log: &mut Vec<String>) -> i8 {
    log.push("guard_enter".to_string());
    let mut x = if state.ba8_count > 8 { state.ba8_hold.unwrap_or(0.0) } else { 0.0 };
    if s.enabled && !state.flag_18e && state.stage_source_flag == 0
        && s.gb0 > 0.0 && s.gbc > 0.0 && s.gc8 > 0.0
        && (s.gd4 as f64) >= (s.gc8 as f64) && x < s.g864 {
        let da = s.gd4 as f64;
        x = (da - s.gc8 as f64) as f32;
        log.push(format!("emit(0,0,{})", s.gc8 + (seams.unit_random)() * x));
        log.push(format!("emit(1,1,{})", s.gb0));
        log.push(format!("emit(0,0,{})", s.gbc));
    }
    if dt > 0.0 {
        state.flag_18b = 0;
        // Stage 0: first component test, with the early-out path.
        let a0 = (seams.first_test)(dt, state.unk0c);
        let r0;
        let forced = !state.flag_190 && state.flag_18f;
        if forced {
            attach_stage(0, a0, true, log);
            r0 = true;
        } else {
            let bl = (seams.ready)(0);
            if !bl && !a0 {
                log.push("refresh_all".to_string());
                r0 = bl;
            } else {
                attach_stage(0, a0, bl, log);
                r0 = a0 || bl;
            }
        }
        let mut any = r0;
        for stage in 1..=3i32 {
            let a = (seams.chain_test)(dt, stage);
            let bl = if !state.flag_190 && state.flag_18f { true } else { (seams.ready)(stage) };
            attach_stage(stage, a, bl, log);
            any = any || a || bl;
        }
        state.flag_18b = any as i8;
    }
    state.flag_190 = state.flag_18f;
    log.push("guard_release".to_string());
    state.flag_18b
}
fn attach_stage(stage: i32, a: bool, bl: bool, log: &mut Vec<String>) {
    if a {
        log.push(format!("attach{}_from_a", stage));
        if bl {
            log.push(format!("blend{}_from_b", stage));
        }
    } else if bl {
        log.push(format!("attach{}_from_b", stage));
    }
}
