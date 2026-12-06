// Extra-list drafts (part 2).

// 0x004e6e30: fetch extras type 0x12 (a) and 0x82 (b) in order; a and base type 0x27 -> result = a.check(arg);
// b and !result and !flag -> return b.check(arg); else result.
pub fn dual_extra_check(a: Option<u32>, b: Option<u32>, base_type: u8, flag: bool, check: impl Fn(u32, i32) -> bool, arg: i32) -> bool {
    let mut result = false;
    if a.is_some() && base_type == 0x27 {
        result = check(a.unwrap(), arg);
    }
    if b.is_some() && !result && !flag {
        return check(b.unwrap(), arg);
    }
    result
}

// 0x004e73d0: cache hit (cache present, value >= 0) returns cached. Else by form type:
// 0x1e: stat + form value; 0x20: identity vs two globals (second: stat, then approx-equal test replaces
// with setting value). Store result into cache when present.
pub fn stat_value(cache: Option<f32>, form: Option<(u8, u32, u8)>, stat: impl Fn() -> f32, approx: impl Fn(f32) -> bool, setting: impl Fn() -> i32) -> (f32, Option<f32>) {
    if let Some(c) = cache {
        if c >= 0.0 { return (c, Some(c)); }
    }
    let mut result = 0.0f32;
    if let Some((t, v, which)) = form {
        match t {
            0x1e => { result = stat() + v as f32; }
            0x20 => {
                if which == 1 {
                    result = stat();
                } else if which == 2 {
                    result = stat();
                    if approx(result) { result = setting() as f32; }
                }
            }
            _ => {}
        }
    }
    let stored = if cache.is_some() { Some(result) } else { None };
    (result, stored)
}

// 0x004e8670: store form; set sub flag from check(form); if virtual pred: call slot with !(form flags bit9).
pub fn set_form(form_flags: u32, check: impl Fn() -> bool, pred: bool, mut set_sub: impl FnMut(bool), mut slot_call: impl FnMut(bool)) -> bool {
    let stored = check();
    set_sub(stored);
    if pred {
        slot_call(((form_flags >> 9) & 1) == 0);
    }
    stored
}

// 0x004e8e10: own extra present -> set changed 0x1000 on self, return. Else linked owner's extra
// present -> set changed 0x1000 on linked owner.
pub fn propagate_changed(own_extra: bool, linked: Option<(u32, bool)>, mut set_changed: impl FnMut(u32, u32)) {
    if own_extra {
        set_changed(0, 0x1000);
        return;
    }
    if let Some((owner, linked_extra)) = linked {
        if linked_extra {
            set_changed(owner, 0x1000);
        }
    }
}

// 0x004e8e80: if manager state false OR no extra object: store value into extra.
pub fn gated_store(manager_state: bool, has_extra_obj: bool, mut store: impl FnMut()) {
    if !manager_state || !has_extra_obj {
        store();
    }
}

// 0x004e8ef0: node present and active: form flag8 clear -> form call(true, self); target present ->
// global notify(target, list, 0x40000); then list reset. All inside the active gate.
pub fn activate_node(node: Option<(bool, Option<u32>, bool, Option<u32>)>, mut form_call: impl FnMut(u32), mut notify: impl FnMut(u32), mut reset: impl FnMut()) {
    if let Some((active, form, form_flag8, target)) = node {
        if active {
            if let Some(f) = form {
                if !form_flag8 { form_call(f); }
            }
            if let Some(t) = target { notify(t); }
            reset();
        }
    }
}

// 0x004e8f50: flags bit24 clear -> return; bit23 set and force byte 0 -> return; else resolved sub call.
pub fn gated_value_call(flags: u32, force: bool, mut call: impl FnMut()) {
    if ((flags >> 24) as u8) & 1 == 0 { return; }
    if ((flags >> 23) as u8) & 1 != 0 && !force { return; }
    call();
}

// 0x004e92f0: find link by key (linear walk), derive record (link minus 4 model: token), notify(record-or-none).
pub fn find_and_notify(links: &[(i32, u32)], key: i32, mut notify: impl FnMut(Option<u32>)) {
    let mut found = None;
    for &(k, rec) in links {
        if k == key { found = Some(rec); break; }
    }
    notify(found);
}

// 0x004e9a10: cast form (seam); value present -> its text; text null -> global empty string token.
pub fn form_text(value_text: Option<Option<String>>, empty: String) -> String {
    let mut text = None;
    if let Some(t) = value_text { text = t; }
    text.unwrap_or(empty)
}

// 0x004ebf30: own list push(0), pop(0), clear(-1), slot(0x40); holder absent or its node absent -> stop;
// else node list push(0), pop(0), clear(-1) (node re-fetched per call in canon), node slot(0x40).
pub fn list_push_pop(holder_node: Option<u32>, mut ev: impl FnMut(&str, Option<u32>)) {
    ev("push0", None); ev("pop0", None); ev("clear-1", None); ev("slot40", None);
    let Some(n) = holder_node else { return };
    ev("push0", Some(n)); ev("pop0", Some(n)); ev("clear-1", Some(n)); ev("slot40", Some(n));
}

// 0x004ec6c0: recursive: extra kind3 with flags & 0x20000000 -> true; else node children in order,
// first true child wins (short-circuit break).
pub fn recursive_flag_search(extra_flag: Option<u32>, children: Option<&[bool]>) -> bool {
    // children pre-evaluated by caller recursion driver below; see search_tree.
    if let Some(f) = extra_flag {
        if f & 0x2000_0000 > 0 { return true; }
    }
    if let Some(ch) = children {
        for &c in ch {
            if c { return true; }
        }
    }
    false
}

// 0x004eca60: base not one of two globals -> none; flag5 -> none; cached data else create+store.
pub fn cached_data(base_is_global: bool, flag5: bool, cached: Option<u32>, mut create: impl FnMut() -> u32, mut store: impl FnMut(u32)) -> Option<u32> {
    if !base_is_global { return None; }
    if flag5 { return None; }
    if let Some(d) = cached { return Some(d); }
    let d = create();
    store(d);
    Some(d)
}

// 0x004ecab0: same base/flag gates; list check gate; cached id wins; else compute id, store,
// walk related links: each other: other.add(self), self-list.add(other); stop at empty node/reference.
pub fn cached_id(related: &[(Option<u32>, bool)], mut ev: impl FnMut(&str, u32)) -> i32 {
    // Driver for the link walk portion; gates handled by caller composition in tests via ev log.
    let mut id = 0;
    for &(other, has_next) in related {
        let Some(o) = other else { break };
        ev("other_add_self", o);
        ev("self_add_other", o);
        id += 1;
        if !has_next { break; }
    }
    id
}

// 0x004ed080: self call first, then walk list: stop at sentinel (no next and no item);
// each item's object gets the same call.
pub fn propagate_list(nodes: &[(bool, Option<u32>)], mut call: impl FnMut(Option<u32>)) {
    call(None);
    for &(has_next, item) in nodes {
        if !has_next && item.is_none() { break; }
        call(item);
    }
}

// 0x004ed0d0: walk records: value = record-owner extra query(self); store into record;
// value <= 0: owner apply(source = alternate when self base is a global else self, 0,0,true);
// else positive = true. After loop, positive -> cell call(self). Whole body gated on first node present.
pub fn update_records(
    records: &[(u32, f32)],
    self_is_global_base: bool,
    mut store: impl FnMut(usize, f32),
    mut apply: impl FnMut(u32, bool),
    mut cell_call: impl FnMut(),
) {
    if records.is_empty() { return; }
    let mut positive = false;
    for (i, &(owner, value)) in records.iter().enumerate() {
        store(i, value);
        if value <= 0.0 {
            apply(owner, self_is_global_base);
        } else {
            positive = true;
        }
    }
    if positive { cell_call(); }
}
