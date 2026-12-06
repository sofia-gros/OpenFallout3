// Reference operation drafts (part 1). Canon addresses in comments are evidence only.

// 0x004e0100: obj = flags&1 ? sub getter : global; node = field ? *field : none;
// either null -> return; else virtual call(obj,node,w), member call(w), free call(node) in order.
pub fn dispatch_node(flags: u8, sub_obj: u32, global_obj: u32, node: Option<u32>, w: u32, mut ev: impl FnMut(&str, u32, u32)) {
    let obj = if flags & 1 != 0 { sub_obj } else { global_obj };
    let Some(node) = node else { return };
    if obj == 0 { return; }
    ev("vcalls", obj, node);
    ev("member", w, 0);
    ev("freecall", node, 0);
}

// 0x004e2210: barrier; local zeroed record; sub at p+8 fills it; if p: sub release, registry free(p).
pub fn destroy_record(p_present: bool, mut ev: impl FnMut(&str)) {
    ev("barrier");
    ev("fill_local");
    if p_present {
        ev("release");
        ev("registry_free");
    }
}

// 0x004e5ea0: target present -> target slot result (seam), else 0.
pub fn target_slot(target: Option<u32>, slot: impl Fn(u32) -> u32) -> u32 {
    match target { Some(t) => slot(t), None => 0 }
}

// 0x004e62c0: self/target gates; guard, target prep, sub apply(value), guard.
pub fn guarded_apply(target: Option<u32>, value: i32, mut ev: impl FnMut(&str, i32)) {
    if let Some(t) = target {
        let _ = t;
        ev("guard", 0);
        ev("prep", 0);
        ev("apply", value);
        ev("guard", 0);
    }
}

// 0x004e65c0: cast input (seam): none -> true; pred(other) -> true; memcmp 28 bytes at +0x1c differs -> true;
// cell differs -> true; extra compare true -> true; scale differs -> true; else false.
pub fn differs_from(cast: Option<(bool, [u8; 28], u32, bool, f32)>, mine: ([u8; 28], u32, f32)) -> bool {
    let Some((pred, bytes, cell, extra_diff, scale)) = cast else { return true };
    if pred { return true; }
    if bytes != mine.0 { return true; }
    if cell != mine.1 { return true; }
    if extra_diff { return true; }
    if scale != mine.2 { return true; }
    false
}

// 0x004e66c0: form type 0x1b -> field +0x30 token; 0x2a/0x2b -> +0x64 token; else none.
pub fn form_field_by_type(form: Option<(u8, u32, u32)>) -> Option<u32> {
    let mut result = None;
    if let Some((t, f30, f64)) = form {
        match t {
            0x1b => result = Some(f30),
            0x2a | 0x2b => result = Some(f64),
            _ => {}
        }
    }
    result
}

// 0x004e66f0: value equals field1c or first getter or second getter -> true.
pub fn id_matches(value: i32, field: i32, first: i32, second: i32) -> bool {
    if field == value || first == value || second == value { return true; }
    false
}

// 0x004e6be0: scriptable cast with script -> true; else base present and container -> inventory predicate; else false.
pub fn has_script_or_inventory(scriptable_with_script: bool, base_present: bool, has_container: bool, inv_pred: impl Fn() -> bool) -> bool {
    let mut result = false;
    if scriptable_with_script {
        result = true;
    } else if base_present && has_container {
        result = inv_pred();
    }
    result
}

// 0x004e6dd0: initialise sub at +0x40 with arg, then virtual call with 0x20000000.
pub fn init_and_flag(arg: u32, mut ev: impl FnMut(&str, u32)) {
    ev("init_sub", arg);
    ev("vcall", 0x20000000);
}

// 0x004e7970: member call(a,b,c,d) then mark changed 0x800.
pub fn member_and_mark(a: i32, b: i32, c: i32, d: f32, mut ev: impl FnMut(&str, i32)) {
    let _ = (a, b, c, d);
    ev("member", a);
    ev("mark", 0x800);
}

// 0x004e7a90: item present: manager id check fails -> stop; self pred fails -> stop;
// item slot(1); item = pool next.
pub fn pool_advance(item: Option<u32>, id_ok: bool, pred_ok: bool, next: u32, mut ev: impl FnMut(&str, u32)) -> Option<u32> {
    let mut item = item;
    if let Some(it) = item {
        if !id_ok { return item; }
        if !pred_ok { return item; }
        ev("slot1", it);
        item = Some(next);
    }
    item
}

// 0x004e7cb0: gate present: node = gate(global key); node: summed position stored to global and returned;
// otherwise global default returned.
pub fn node_position(gate: Option<u32>, node: Option<([f32; 3], [f32; 3])>, default_pos: [f32; 3]) -> [f32; 3] {
    if gate.is_some() {
        if let Some((pos, off)) = node {
            return [off[0] + pos[0], off[1] + pos[1], off[2] + pos[2]];
        }
    }
    default_pos
}

// 0x004e7d80: (is_x && type != 7): query(field) as float <= 0 -> true; else bit23 -> true; else false.
pub fn actor_predicate(is_x: bool, form_type: i32, query_result: u32, bit23: bool) -> bool {
    let mut r = false;
    if is_x && form_type != 7 {
        if (query_result as f32) <= 0.0 { r = true; }
    } else if bit23 {
        r = true;
    }
    r
}

// 0x004e7f30: root present: find "##LightOff" -> cull(on); find "##LightOn" -> cull(!on).
pub fn light_cull(root: Option<u32>, off_node: Option<u32>, on_node: Option<u32>, on: bool, mut set_culled: impl FnMut(u32, bool)) {
    if root.is_some() {
        if let Some(n) = off_node { set_culled(n, on); }
        if let Some(n) = on_node { set_culled(n, !on); }
    }
}

// 0x004e7fa0: a = extra getter1 (always called); light = base type 0x1e ? base : none;
// a && light -> link(a,0); b = extra getter2; b && light -> link(b,0).
pub fn light_link(a: Option<u32>, b: Option<u32>, base_type: u8, mut link: impl FnMut(u32, i32)) {
    let light = base_type == 0x1e;
    if a.is_some() && light { link(a.unwrap(), 0); }
    if b.is_some() && light { link(b.unwrap(), 0); }
}

// 0x004e81f0: extra obtained unconditionally in canon (seam supplies it);
// a != -1 -> extra teleport(self,a,e); extra.f10 = c; extra.f14 = b; if a == -1 { a = d } extra.f18 = a; set flag 0x20000.
pub fn teleport_extra(a: i32, b: i32, c: i32, d: i32, e: i32, mut ev: impl FnMut(&str, i32)) -> (i32, i32, i32) {
    let mut a = a;
    if a != -1 { ev("teleport", a); let _ = e; }
    let f10 = c;
    let f14 = b;
    if a == -1 { a = d; }
    let f18 = a;
    ev("setflag", 0x20000);
    (f10, f14, f18)
}

// 0x004e8450: container absent -> return 1. Else context; state==0 -> notify(self,param3,8);
// call writes flag byte with (param1,param2,self,param3,0,0); return flag.
pub fn container_call(has_container: bool, state: u8, mut notify: impl FnMut(i32), call_flag: impl Fn() -> u8, param3: i32) -> u8 {
    let mut flag = 1u8;
    if has_container {
        if state == 0 { notify(param3); }
        flag = call_flag();
    }
    flag
}

// 0x004e90b0: buffer present: object = extra resolve(a,b); object ? height = object pos z
// : cell flags&2 ? height = cell value : height = global min.
// Then actor-virtual true: physics present: phys height = (buffer? height : global min) * global scale (double).
pub fn height_update(
    buffer: Option<(Option<u32>, Option<f32>)>,
    cell: Option<(u32, f32)>,
    global_min: f32,
    is_actor: bool,
    physics: Option<&mut f32>,
    scale: f64,
    object_z: impl Fn(u32) -> f32,
) -> Option<f32> {
    let mut buffer_height = None;
    if let Some((object, _)) = buffer {
        let h = if let Some(o) = object {
            object_z(o)
        } else if let Some((flags, v)) = cell {
            if flags & 2 != 0 { v } else { global_min }
        } else {
            global_min
        };
        buffer_height = Some(h);
    }
    if is_actor {
        if let Some(p) = physics {
            let h = buffer_height.unwrap_or(global_min);
            *p = (h as f64 * scale) as f32;
        }
    }
    buffer_height
}

// 0x004ea720: entry type 0xf absent -> false. result = extra cell; if none: current cell or component cell,
// its root; if root none: stored cell, else fallback (type 0x39 and flags&1 clear -> fallback root else fallback),
// no fallback -> false. Then copy entry position/rotation, return true.
pub fn teleport_resolve(
    entry: Option<([f32; 3], [f32; 3])>,
    extra_cell: Option<u32>,
    stored_cell: Option<u32>,
    component_cell: Option<u32>,
    root_of: impl Fn(u32) -> Option<u32>,
    fallback: Option<(u32, u8, u32)>,
) -> Option<(u32, [f32; 3], [f32; 3])> {
    let (pos, rot) = entry?;
    let mut result = extra_cell;
    if result.is_none() {
        let current = stored_cell.or(component_cell);
        let mut root = None;
        if let Some(c) = current { root = root_of(c); }
        result = root;
        if result.is_none() {
            if let Some(c) = stored_cell {
                result = Some(c);
            } else if let Some((fb, t, flags)) = fallback {
                if t == 0x39 && (flags & 1) == 0 {
                    result = root_of(fb).or(Some(fb));
                    if root_of(fb).is_none() { result = Some(fb); }
                } else {
                    result = Some(fb);
                }
            } else {
                return None;
            }
        }
    }
    Some((result.unwrap(), pos, rot))
}

// Gated list add shared trace (0x004ecbb0 / 0x004ed1e0): item absent OR item predicate true -> add.
pub fn should_add_gated(item_absent: bool, item_pred: bool) -> bool {
    item_absent || item_pred
}

// Correct gated-add semantics: canon is `if (!item || item->pred()) add(item)`.
pub fn gated_add(item: Option<u32>, pred: impl Fn(u32) -> bool, mut add: impl FnMut(Option<u32>)) {
    if item.is_none() || pred(item.unwrap()) {
        add(item);
    }
}

// 0x004ecb50: if other absent or other kind is a global: if self != other: sub call(other).
pub fn conditional_sub(other: Option<u32>, other_is_global: bool, self_token: u32, mut call: impl FnMut(Option<u32>)) {
    if other.is_none() || other_is_global {
        if Some(self_token) != other {
            call(other);
        }
    }
}

// 0x004ecb80: value nonzero: target predicate false -> return; then sub-at-+0x40 call(value).
pub fn gated_sub_call(value: u32, pred_of_value: Option<bool>, mut call: impl FnMut(u32)) {
    if value != 0 {
        if let Some(p) = pred_of_value {
            if !p { return; }
        }
    }
    call(value);
}

// 0x004ed210: old = extra getter; old -> old extra notify(self); parent absent or parent pred -> extra set(parent).
pub fn reparent(old: Option<u32>, parent: Option<u32>, parent_pred: bool, mut ev: impl FnMut(&str, Option<u32>)) {
    if let Some(o) = old { ev("notify_old", Some(o)); }
    if parent.is_none() || parent_pred {
        ev("set_parent", parent);
    }
}

// 0x004ede70: scoped context 0x31 (model: enter/exit events); pos != global zero point ?
// ctl call A(self,pos) : ctl call A(self, own pos); then ctl call B(self, field pos).
pub fn pos_update(pos: [f32; 3], zero_point: [f32; 3], own_pos: [f32; 3], field_pos: [f32; 3], mut ev: impl FnMut(&str, [f32; 3])) {
    ev("enter_scope", [0.0; 3]);
    if pos != zero_point {
        ev("call_a", pos);
    } else {
        ev("call_a", own_pos);
    }
    ev("call_b", field_pos);
    ev("exit_scope", [0.0; 3]);
}

// 0x004eecd0: cell present: pos = own pos; ground query(&pos,&out) true -> pos.z = out, apply(pos), true.
pub fn ground_snap(cell: Option<u32>, own_pos: [f32; 3], query: impl Fn([f32; 3]) -> Option<f32>, mut apply: impl FnMut([f32; 3])) -> bool {
    let mut result = false;
    if cell.is_some() {
        let mut pos = own_pos;
        if let Some(f) = query(pos) {
            pos[2] = f;
            apply(pos);
            result = true;
        }
    }
    result
}

// 0x004ef3e0: recursive: object null -> return; own controller chain all set value;
// extra kind5 chain all set value; children in order recurse.
pub fn set_controller_values(has_object: bool, own_chain: usize, extra_chain: usize, children: &[bool], mut set: impl FnMut(&str, usize)) {
    if !has_object { return; }
    set("own", own_chain);
    set("extra", extra_chain);
    for (i, &c) in children.iter().enumerate() {
        if c { set("child", i); }
    }
}

// 0x004ef950: inactive -> return; ref = node ? node-owner ref : none; barrier;
// ref absent or target disabled -> return; lookup(ref) true -> handler(ref,target).
pub fn task_dispatch(active: bool, ref_token: Option<u32>, target_enabled: bool, lookup: impl Fn(u32) -> bool, mut handle: impl FnMut(u32)) {
    if !active { return; }
    let Some(r) = ref_token else { return };
    if !target_enabled { return; }
    if lookup(r) { handle(r); }
}
