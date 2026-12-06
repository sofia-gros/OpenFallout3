// Reference operation drafts (part 2). Canon addresses in comments are evidence only.

// 0x004eeb90: if container pred OR flags bit14: if no cell or cell flags&1 clear: cell = tail getter. Return cell.
pub fn persistent_cell(container_pred: bool, flags: u32, cell: Option<u32>, cell_flags: u8, tail_cell: u32) -> Option<u32> {
    let mut cell = cell;
    if container_pred || (((flags >> 14) as u8) & 1) != 0 {
        if cell.is_none() || (cell_flags & 1) == 0 {
            cell = Some(tail_cell);
        }
    }
    cell
}

// Shared context resolution (0x004eebd0 / 0x004eec50): actor gate, base gate,
// self == tls owner -> tls context else holder context (or none). Then name lookup(context, name, 1).
pub fn context_lookup(is_actor: bool, has_base: bool, is_tls_owner: bool, holder_context: Option<u32>, tls_context: u32, name_key: u8, lookup: impl Fn(Option<u32>, u8, i32) -> i32) -> i32 {
    if !is_actor { return 0; }
    if !has_base { return 0; }
    let context = if is_tls_owner { Some(tls_context) } else { holder_context };
    lookup(context, name_key, 1)
}

// 0x004f1dc0: data = self==tls owner ? tls data : holder data; barrier;
// data and its value -> id = table lookup(value); return size_convert(id) (seam composition).
pub fn data_size(is_tls_owner: bool, tls_data: Option<u32>, holder_data: Option<u32>, lookup: impl Fn(u32) -> i32, convert: impl Fn(i32) -> i32) -> i32 {
    let data = if is_tls_owner { tls_data } else { holder_data };
    let mut result = 0;
    if let Some(v) = data {
        result = lookup(v);
    }
    convert(result)
}

// 0x004f1e20: target = current-target rule; target and name -> id = lookup(name); call(id, -1.0).
pub fn target_clear(target_name: Option<String>, lookup: impl Fn(String) -> i32, mut call: impl FnMut(i32, f32)) {
    let mut id = 0;
    if let Some(name) = target_name {
        id = lookup(name);
    }
    call(id, -1.0);
}

// 0x004f2140: first call(arg); arg flag28 clear -> return; virtual pred -> return;
// rec = current-owner rule; no rec -> return; manager flag2 -> return; self pred -> return; arg clear flag28.
pub fn arg_flag_clear(
    arg_flag28: bool,
    vpred: bool,
    rec: Option<u32>,
    manager_flag2: bool,
    self_pred: bool,
    mut first_call: impl FnMut(),
    mut clear: impl FnMut(),
) {
    first_call();
    if !arg_flag28 { return; }
    if vpred { return; }
    if rec.is_none() { return; }
    if manager_flag2 { return; }
    if self_pred { return; }
    clear();
}

// 0x004f2550: value = context && context value ? lookup(value) : 0; extra = extra getter;
// stream write(extra, 0); stream call(value, stream, global float const).
pub fn stream_value(context_value: Option<u32>, lookup: impl Fn(u32) -> i32, extra: Option<u32>, global_const: f32, mut ev: impl FnMut(&str, i32, f32)) {
    let mut value = 0;
    if let Some(v) = context_value {
        value = lookup(v);
    }
    let _ = extra;
    ev("stream_write", 0, 0.0);
    ev("stream_call", value, global_const);
}

// 0x004f2df0: model = extra model; if none: base tag 0x28 ? base model : cast model;
// if still none: biped present: sex = owner tag 0x2a ? owner sex call : 0; model = biped model(sex).
pub fn resolve_model(
    extra_model: Option<u32>,
    base_tag: u8,
    base_model: impl Fn() -> Option<u32>,
    cast_model: impl Fn() -> Option<u32>,
    biped: Option<u32>,
    owner: Option<(u8, i32)>,
    biped_model: impl Fn(u32, i32) -> Option<u32>,
) -> Option<u32> {
    let mut model = extra_model;
    if model.is_none() {
        model = if base_tag == 0x28 { base_model() } else { cast_model() };
        if model.is_none() {
            if let Some(b) = biped {
                let mut sex = 0;
                if let Some((tag, s)) = owner {
                    if tag == 0x2a { sex = s; }
                }
                model = biped_model(b, sex);
            }
        }
    }
    model
}

// 0x004f2e80: allocate slot (canon dereferences it even on failure: UB out of scope; model assumes success);
// if slot pointee != a1: decref-release old when count hits 0, store a1, incref a1; slot float = 1.0; sub call(slot).
// Returns event log via closure; model returns final pointee.
pub fn smart_assign(pointee: Option<u32>, a1: Option<u32>, mut ev: impl FnMut(&str, Option<u32>)) -> (Option<u32>, f32) {
    let mut v = pointee;
    if v != a1 {
        if let Some(old) = v {
            ev("decref", Some(old));
        }
        v = a1;
        if a1.is_some() {
            ev("incref", a1);
        }
    }
    ev("sub_call", v);
    (v, 1.0)
}

// 0x004f3ae0: source with flags&1: write(source name or empty-global, 0), done.
// Else source or holder source; its actor: format call(out, position). Else write(empty-global, 0).
pub fn format_name(
    source: Option<(u8, Option<String>)>,
    holder_source: Option<(u8, Option<String>)>,
    empty: String,
    mut write: impl FnMut(String, i32),
    mut format: impl FnMut(),
) {
    let s = source;
    if let Some((flags, name)) = &s {
        if flags & 1 != 0 {
            write(name.clone().unwrap_or(empty.clone()), 0);
            return;
        }
    }
    let s2 = s.or(holder_source);
    if s2.is_some() {
        format();
        return;
    }
    write(empty, 0);
}

// 0x004f3de0: handle = current-owner rule; handle nonzero: flagged = owner ? owner flag1 : false;
// flagged -> forward(handle, arg).
pub fn handle_forward(handle: u32, flagged: bool, mut forward: impl FnMut(u32)) {
    if handle != 0 {
        if flagged {
            forward(handle);
        }
    }
}

// 0x004f5600: walk parent chain: node == self -> result 0; else mark visited;
// active node -> next via its link; inactive -> parent link resolved to node;
// visited check breaks the loop. Returns result char.
pub fn chain_has_no_cycle(self_token: u32, chain: &[Option<u32>]) -> i8 {
    let mut result: i8 = 1;
    for &node in chain {
        let Some(n) = node else { break };
        if n == self_token {
            result = 0;
            break;
        }
    }
    result
}

// Full cycle-walk driver with visited set (canon semantics).
pub fn cycle_walk(self_token: u32, mut next: impl FnMut(u32) -> Option<u32>, visited_contains: impl Fn(u32) -> bool, mut mark: impl FnMut(u32)) -> i8 {
    let mut result: i8 = 1;
    let mut node = next(self_token);
    while let Some(n) = node {
        if result == 0 { break; }
        if n == self_token {
            result = 0;
        } else {
            mark(n);
            node = next(n);
            if let Some(nn) = node {
                if visited_contains(nn) { break; }
            }
        }
        if result == 0 { break; }
    }
    result
}

// 0x004f8e00: value present: ensure state call, holder pointer assign(value). Else clear call.
pub fn assign_or_clear(value: Option<u32>, mut ensure: impl FnMut(), mut assign: impl FnMut(u32), mut clear: impl FnMut()) {
    if let Some(v) = value {
        ensure();
        assign(v);
    } else {
        clear();
    }
}

// 0x004fc970: counter==0: n = (a << 8) / b (integer); allocate grid arrays when absent (n*n).
// counter += 1; global floats copied; return self.
pub fn grid_init(counter: i32, a: i32, b: i32, has_grid1: bool, has_grid2: bool, src: (f32, f32)) -> (i32, Option<usize>, (f32, f32)) {
    let mut alloc = None;
    if counter == 0 {
        let n = ((a << 8) / b) as usize;
        if !has_grid1 || !has_grid2 {
            alloc = Some(n * n);
        }
    }
    (counter + 1, alloc, src)
}

// 0x004fca60: scoped heap context (enter/exit events); f = a >= b + 0.5 ? a + c : 0;
// m = (count << 12) as float; f = min(f, m); store f; create object(0), store global,
// init(global arg), renderer set slot 6, object activate, global bool = true.
pub fn renderer_init(a: f32, b: f32, c: f32, count: u32, mut ev: impl FnMut(&str, f32)) -> f32 {
    ev("enter_ctx", 0.0);
    let mut f = 0.0f32;
    if a >= b + 0.5 {
        f = a + c;
    }
    let m = ((count << 12) as f32) as f32;
    if f > m {
        f = m;
    }
    ev("store_f", f);
    ev("create_obj", 0.0);
    ev("renderer_set6", 0.0);
    ev("activate", 0.0);
    ev("exit_ctx", 0.0);
    f
}

// 0x004fe610: base call(p) first; if p flags (byte +0x17) top bit set: field = cast(resolve(p getter)).
pub fn water_form(p_flags: u32, resolved: Option<u32>, mut base_call: impl FnMut()) -> Option<u32> {
    base_call();
    let mut field = None;
    if p_flags & 0x8000_0000 != 0 {
        field = resolved;
    }
    field
}

// 0x004fe660: base call(arg); if arg flags & 0x80000000: value field = 0.
pub fn arg_clear_value(arg_flags: u32, value: i32, mut base_call: impl FnMut()) -> i32 {
    base_call();
    let mut value = value;
    if arg_flags & 0x8000_0000 != 0 {
        value = 0;
    }
    value
}

// 0x004fea70: cast other: none -> true; pred -> true; byte71, byte70 differ -> true;
// memcmp 0xc4 differs -> true; sub differs -> true; word differs -> true;
// name pointer compare differs -> true; field differs -> true; final memcmp 0xc -> bool.
pub fn form_differs(
    cast: Option<(bool, u8, u8, bool, bool, i32, u32, i32, bool)>,
    mine: (u8, u8, i32, u32, i32),
) -> bool {
    let Some((pred, b71, b70, block_diff, sub_diff, word, name_ptr, field, tail_diff)) = cast else {
        return true;
    };
    if pred { return true; }
    if b71 != mine.0 { return true; }
    if b70 != mine.1 { return true; }
    if block_diff { return true; }
    if sub_diff { return true; }
    if word != mine.2 { return true; }
    if name_ptr != mine.3 { return true; }
    if field != mine.4 { return true; }
    tail_diff
}
