//! Group 2: cell root construction (0x004e31d0) and the recursive portal
//! trace (0x004e48e0).

#[derive(Default)]
pub struct RootState {
    pub cell_root: Option<i32>,
    pub new_root_id: i32,
    pub state: i32,
    pub group_b4: i32,
    pub group_b8: i32,
    pub settings_flag2: bool,
    pub settings_flag10: bool,
    pub settings_bit_set: bool,
    pub portal_present: bool,
}

/// 0x004e31d0: return the cell root node, building it on first use under a
/// TLS allocation-context guard (value 26, restored on exit). The build
/// attaches the fixed group nodes (the shift-7 and shift-8 groups are each
/// attached twice, as in the canon trace), four multibound leaves, runs a
/// zeroed update, loads refs, then applies the settings object unless its
/// flag2 is set. Finally the shared portal geometry node is created if the
/// scene graph lacks one.
pub fn build_cell_root(s: &mut RootState, log: &mut Vec<String>) -> i32 {
    log.push("tls:26".to_string());
    let mut root = s.cell_root.unwrap_or(0);
    if s.cell_root.is_none() {
        s.state = 2;
        log.push("state:2".to_string());
        log.push("field_d1:0".to_string());
        root = s.new_root_id;
        log.push("root_new".to_string());
        log.push("root_flags:10240".to_string());
        log.push("ensure_bound".to_string());
        log.push("attach_root:1".to_string());
        log.push("attach_root:2097152".to_string()); // parent group arg 0x200000, mask 1<<1
        log.push("attach_parent:512".to_string());
        s.group_b4 = 512;
        log.push("attach_parent:1024".to_string());
        s.group_b8 = 1024;
        log.push("attach_root:4".to_string());
        for _ in 0..4 {
            log.push("leaf".to_string());
        }
        log.push("attach_root:8".to_string());
        log.push("attach_root:0".to_string());
        log.push("attach_root:32".to_string());
        log.push("attach_root:64".to_string());
        log.push("attach_root:128".to_string());
        log.push("attach_root:128".to_string());
        log.push("attach_root:256".to_string());
        log.push("attach_root:256".to_string());
        log.push("root_update".to_string());
        log.push("load_refs".to_string());
        s.cell_root = Some(root);
        log.push("after_store".to_string());
        log.push("post_build".to_string());
        if !s.settings_flag2 {
            // Set(false) returns the previous IsSet value: bit clear = true.
            let old = !s.settings_bit_set;
            log.push("settings_apply".to_string());
            if !s.settings_flag10 {
                log.push("settings_cf2b0:false".to_string());
            }
            log.push(format!("settings_set:{}", old));
        }
        s.state = 3;
        log.push("state:3".to_string());
    }
    if !s.portal_present {
        log.push("portal_create".to_string());
        s.portal_present = true;
    }
    log.push("tls_restore".to_string());
    root
}

#[derive(Default, Clone, Copy)]
pub struct Link {
    pub dest: Option<usize>,
    pub src: Option<usize>,
    pub point: [f32; 3],
}

#[derive(Default, Clone)]
pub struct TraceEnt {
    pub id: i32,
    pub present: bool,
    pub ge_first: bool,
    pub ge_second: bool,
    pub dist_first: f32,
    pub dist_second: f32,
    pub base_type: u8,
    pub base_special: bool,
    pub link: Option<Link>,
}

#[derive(Default, Clone)]
pub struct TraceCell {
    pub flags24: u8,
    pub refs: Vec<TraceEnt>,
}

#[derive(Default)]
pub struct TraceCtx {
    pub depth: u32,
    pub visited: Vec<usize>,
    pub selected: Option<usize>,
    pub selected_point: [f32; 3],
    pub best: f32,
    pub default_point: [f32; 3],
    pub first_eq_second: bool,
}

fn margin_of(ctx: &TraceCtx, e: &TraceEnt, first_limit: f32, second_limit: f32) -> f32 {
    let mut margin = f32::MAX;
    if first_limit != f32::MAX {
        let remaining = first_limit - e.dist_first;
        if remaining < margin {
            margin = remaining;
        }
    }
    if second_limit != f32::MAX && second_limit != first_limit {
        let remaining = second_limit - e.dist_second;
        if remaining < margin {
            margin = remaining;
        }
    }
    let _ = ctx;
    margin
}

/// 0x004e48e0: recursive portal trace. Statics (depth, visited set,
/// selected cell/point, best margin) live in `ctx`. Returns !stopped.
/// Distance-gate results and per-point distances are seams.
#[allow(clippy::too_many_arguments)]
pub fn trace_portals(
    ctx: &mut TraceCtx,
    cells: &[TraceCell],
    cell: Option<usize>,
    _first: [f32; 3],
    first_limit: f32,
    _second: [f32; 3],
    second_limit: f32,
    callback_present: bool,
    callback: &mut dyn FnMut(i32) -> bool,
    log: &mut Vec<String>,
) -> bool {
    if cell.is_some() {
        log.push("lock".to_string());
    }
    let mut stopped = false;
    if ctx.depth == 0 {
        ctx.selected_point = ctx.default_point;
        ctx.best = f32::MAX;
        ctx.selected = None;
    }
    if let Some(ci) = cell {
        if callback_present {
            ctx.depth += 1;
            ctx.visited.push(ci);
            let mut pending: Vec<TraceEnt> = Vec::new();
            for e in &cells[ci].refs {
                if stopped {
                    break;
                }
                if !e.present {
                    continue;
                }
                if first_limit != f32::MAX && e.ge_first {
                    continue;
                }
                if second_limit != f32::MAX
                    && (second_limit != first_limit || !ctx.first_eq_second)
                    && e.ge_second
                {
                    continue;
                }
                if callback(e.id) {
                    stopped = true;
                }
                if e.base_type != 0x1c || e.base_special {
                    continue;
                }
                let link = match e.link {
                    Some(l) => l,
                    None => continue,
                };
                let mut src = link.src;
                if let Some(si) = src {
                    if cells[si].flags24 & 1 == 0 {
                        src = None;
                    }
                }
                if let Some(dest) = link.dest {
                    let margin = margin_of(ctx, e, first_limit, second_limit);
                    if ctx.selected.is_none() || margin > ctx.best {
                        ctx.best = margin;
                        ctx.selected_point = link.point;
                        ctx.selected = Some(dest);
                    }
                } else if let Some(si) = src {
                    if !ctx.visited.contains(&si) {
                        pending.push(e.clone());
                    }
                }
            }
            for e in &pending {
                if stopped {
                    break;
                }
                let margin = margin_of(ctx, e, first_limit, second_limit);
                let link = e.link.unwrap();
                let r = trace_portals(
                    ctx,
                    cells,
                    link.src,
                    link.point,
                    margin,
                    _second,
                    f32::MAX,
                    callback_present,
                    callback,
                    log,
                );
                if !r {
                    stopped = true;
                }
            }
            ctx.depth -= 1;
        }
    }
    if ctx.depth == 0 {
        ctx.visited.clear();
        if !stopped {
            if let Some(sel) = ctx.selected {
                log.push(format!("follow:{}:{}", sel, ctx.best));
                stopped = true;
            }
        }
    }
    if cell.is_some() {
        log.push("leave".to_string());
    }
    !stopped
}
