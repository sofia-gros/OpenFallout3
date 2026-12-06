// Extra-list / chain getter drafts. IDs are seam tokens for canon pointers.
// Canon addresses in comments are evidence only.

// 0x004e7580: holder -> owner -> holder -> value; any break returns the global default token.
pub fn chain_value(holder: Option<u32>, owner_of: impl Fn(u32) -> Option<u32>, holder_of: impl Fn(u32) -> Option<u32>, value_of: impl Fn(u32) -> u32, default_token: u32) -> u32 {
    if let Some(h) = holder {
        if let Some(o) = owner_of(h) {
            if let Some(h2) = holder_of(o) {
                return value_of(h2);
            }
        }
    }
    default_token
}

// 0x004e75b0: same chain shape as chain_value (position variant); identical trace.
pub fn chain_position(holder: Option<u32>, owner_of: impl Fn(u32) -> Option<u32>, holder_of: impl Fn(u32) -> Option<u32>, pos_of: impl Fn(u32) -> u32, default_token: u32) -> u32 {
    chain_value(holder, owner_of, holder_of, pos_of, default_token)
}

// 0x004e75f0: first extra getter; if null: holder -> owner (getter called twice in canon) -> parent extra getter.
pub fn extra_or_parent(first: Option<u32>, holder: Option<u32>, owner_of: impl Fn(u32) -> Option<u32>, parent_extra: impl Fn(u32) -> Option<u32>) -> Option<u32> {
    let mut result = first;
    if result.is_none() {
        if let Some(h) = holder {
            if owner_of(h).is_some() {
                let parent = owner_of(h).unwrap();
                result = parent_extra(parent);
            }
        }
    }
    result
}

// 0x004e7630: extra from own list; if none: holder->owner->owner-extra-getter; if extra: call(extra, self) else 0.
pub fn extra_call(own: Option<u32>, holder: Option<u32>, owner_of: impl Fn(u32) -> Option<u32>, owner_extra: impl Fn(u32) -> Option<u32>, call: impl Fn(u32) -> i32) -> i32 {
    let mut extra = own;
    if extra.is_none() {
        if let Some(h) = holder {
            if owner_of(h).is_some() {
                extra = owner_extra(owner_of(h).unwrap());
            }
        }
    }
    let mut result = 0;
    if let Some(e) = extra { result = call(e); }
    result
}

// 0x004e7900: holder -> form; form type == 0x41 returns form else none.
pub fn holder_form_type41(holder: Option<(u32, u8)>) -> Option<u32> {
    if let Some((form, t)) = holder {
        if t == 0x41 { return Some(form); }
    }
    None
}

// 0x004e7920: slot -> extra; extra type == 0x39 returns extra else none.
pub fn slot_extra_type39(slot: Option<Option<(u32, u8)>>) -> Option<u32> {
    if let Some(Some((extra, t))) = slot {
        if t == 0x39 { return Some(extra); }
    }
    None
}

// 0x004e7ae0: record present and record word04 == 0 -> record pointer field, else none.
pub fn record_value(record: Option<(i32, u32)>) -> Option<u32> {
    let mut result = None;
    if let Some((w04, val)) = record {
        if w04 == 0 { result = Some(val); }
    }
    result
}

// 0x004e7b00: record present and record[1]==0 -> record word0 as float bits.
pub fn record_float0(record: Option<[u32; 2]>) -> f32 {
    let mut result = 0.0f32;
    if let Some(r) = record {
        if r[1] == 0 { result = f32::from_bits(r[0]); }
    }
    result
}

// 0x004e7b30: record present and record[1]==0 -> record word2 (byte offset +8) as float bits.
pub fn record_float2(record: Option<[u32; 3]>) -> f32 {
    let mut result = 0.0f32;
    if let Some(r) = record {
        if r[1] == 0 { result = f32::from_bits(r[2]); }
    }
    result
}

// 0x004e8250: extra present -> extra call(first, second).
pub fn forward_pair(extra: Option<u32>, mut call: impl FnMut(u32, i32, i32), first: i32, second: i32) {
    if let Some(e) = extra { call(e, first, second); }
}

// 0x004e8270: flags object absent -> false; else flags bit check.
pub fn extra_bit(flags_obj: Option<u32>, bit: u32, check: impl Fn(u32, u32) -> bool) -> bool {
    match flags_obj { None => false, Some(f) => check(f, bit) }
}

// Container gate shared trace (0x004e8530 / 0x004e8d40 / 0x004e8410):
// base present and container exists -> obtain list/inventory via seam and forward.
// 0x004e8530 returns the list predicate result; default false.
pub fn container_predicate(base_type: Option<u8>, list_pred: impl Fn() -> bool) -> bool {
    let mut result = false;
    if let Some(t) = base_type {
        if crate::reatk_b1_e0000a::flags::container_offset(t).is_some() {
            result = list_pred();
        }
    }
    result
}

// 0x004e8d40: same gate; returns inventory byte result; default 0.
pub fn container_byte(base_type: Option<u8>, inv_call: impl Fn() -> u8) -> u8 {
    let mut result = 0u8;
    if let Some(t) = base_type {
        if crate::reatk_b1_e0000a::flags::container_offset(t).is_some() {
            result = inv_call();
        }
    }
    result
}

// 0x004e8410: same gate; forwards (a,b,c) to inventory call.
pub fn container_forward(base_type: Option<u8>, mut inv_call: impl FnMut(i32, i32, i32), a: i32, b: i32, c: i32) {
    if let Some(t) = base_type {
        if crate::reatk_b1_e0000a::flags::container_offset(t).is_some() {
            inv_call(a, b, c);
        }
    }
}

// 0x004e8570: form -> container by type; receiver = global when flag else per-owner; call(receiver, value).
pub fn container_dispatch(form_type: Option<u8>, flag: bool, global_recv: u32, own_recv: u32, call: impl Fn(u32, i32) -> i32, value: i32) -> i32 {
    let mut result = 0;
    if let Some(t) = form_type {
        if crate::reatk_b1_e0000a::flags::container_offset(t).is_some() {
            let receiver = if flag { global_recv } else { own_recv };
            result = call(receiver, value);
        }
    }
    result
}

// 0x004e85e0: like above but result starts -1 and returns mgr_result - 1 (so no-container yields -2).
pub fn container_dispatch_minus(form_type: Option<u8>, flag: bool, global_recv: u32, own_recv: u32, call: impl Fn(u32, i32) -> i32, value: i32) -> i32 {
    let has = form_type.map(|t| crate::reatk_b1_e0000a::flags::container_offset(t).is_some()).unwrap_or(false);
    let mut result = -1;
    if has {
        let receiver = if flag { global_recv } else { own_recv };
        result = call(receiver, value);
    }
    result - 1
}

// 0x004e8810: child field present: call it; result or the child itself. Else extra child -> its call (may be none).
pub fn child_or_extra(child: Option<u32>, extra_child: Option<u32>, call: impl Fn(u32) -> Option<u32>) -> Option<u32> {
    if let Some(c) = child {
        let result = call(c);
        if result.is_some() { return result; }
        return Some(c);
    }
    if let Some(c) = extra_child {
        return call(c);
    }
    None
}

// 0x004e8840: flags ptr present -> bit0 of byte24; else slot cell: cell and its call nonzero -> false; default true.
pub fn cell_flag(flags_byte24: Option<u8>, cell: Option<u32>, cell_call: impl Fn(u32) -> i32) -> bool {
    let mut result = true;
    match flags_byte24 {
        Some(b) => result = (b & 1) != 0,
        None => {
            if let Some(c) = cell {
                if cell_call(c) != 0 { result = false; }
            }
        }
    }
    result
}

// 0x004e8880: target field else slot target; target -> its call; else 0.
pub fn target_or_slot(target: Option<u32>, slot_target: Option<u32>, call: impl Fn(u32) -> i32) -> i32 {
    let mut result = 0;
    let t = target.or(slot_target);
    if let Some(t) = t { result = call(t); }
    result
}

// 0x004e9000: entry for type 0x6d absent -> none; else entry field 0x0c.
pub fn entry_field(entry: Option<u32>) -> Option<u32> {
    entry
}

// 0x004ec040: ext ptr present -> its call; else inner -> result -> result field; else none.
pub fn ext_or_inner(ext: Option<u32>, inner: Option<u32>, ext_call: impl Fn(u32) -> u32, inner_result: impl Fn(u32) -> Option<u32>, field_of: impl Fn(u32) -> u32) -> Option<u32> {
    if let Some(e) = ext { return Some(ext_call(e)); }
    if let Some(i) = inner {
        if let Some(r) = inner_result(i) {
            return Some(field_of(r));
        }
    }
    None
}

// 0x004ec5a0: existing extra returned; else create entry (zeroed in canon order), register it, return it.
pub fn get_or_create_entry(existing: Option<u32>, mut create: impl FnMut() -> u32, mut register: impl FnMut(u32)) -> u32 {
    if let Some(f) = existing { return f; }
    let e = create();
    register(e);
    e
}

// 0x004f9880: entry type 0x6d present -> its data; else create data (owner=self), wrap, add to list, return data.
pub fn get_or_create_data(existing: Option<u32>, mut create_data: impl FnMut() -> u32, mut add_entry: impl FnMut(u32), data_of: impl Fn(u32) -> u32) -> u32 {
    if let Some(e) = existing { return data_of(e); }
    let d = create_data();
    add_entry(d);
    d
}

// 0x004eddb0: node = first ? getter_a : getter_b; node and its value -> manager call(value).
pub fn node_value_dispatch(first: bool, node_a: Option<Option<u32>>, node_b: Option<Option<u32>>, mut mgr_call: impl FnMut(u32)) {
    let node = if first { node_a } else { node_b };
    if let Some(Some(value)) = node {
        mgr_call(value);
    }
}

// 0x004eddf0: pointer slot by flag; slot absent -> return; pointee present: manager call, clear slot;
// then flag ? release_a : release_b.
pub fn smart_slot_release(flag: bool, slot: Option<Option<u32>>, mut mgr_call: impl FnMut(u32), mut release: impl FnMut(bool)) -> Option<Option<u32>> {
    let mut slot = slot;
    if slot.is_none() { return None; }
    if let Some(Some(p)) = slot {
        mgr_call(p);
        slot = Some(None);
    }
    release(flag);
    slot
}

