// Record lookup family: a store searched by key (the Find seam), plus
// cached-predicate and path-predicate rows. Every unidentified callee or
// global is a named seam parameter; no value is invented.

#[derive(Clone, Copy, Default)]
pub struct Output {
    pub w: i32,
    pub data: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Record {
    pub counter: i32,
    pub value: f32,
    pub output: Output,
    pub flag: u8,
    pub unk04: u32,
    pub result: u32,
}

fn find_mut<'a>(store: &'a mut [(u32, Record)], key: u32) -> Option<&'a mut Record> {
    store.iter_mut().find(|(k, _)| *k == key).map(|(_, r)| r)
}

fn find_ref<'a>(store: &'a [(u32, Record)], key: u32) -> Option<&'a Record> {
    store.iter().find(|(k, _)| *k == key).map(|(_, r)| r)
}

// Row 007a2000: found = Find(target); if (found) ++found->counter
pub fn bump_counter(store: &mut Vec<(u32, Record)>, target: u32) {
    if let Some(rec) = find_mut(store, target) {
        rec.counter += 1;
    }
}

// Row 007a2040: found = Find(target); if (found) --found->counter
pub fn drop_counter(store: &mut Vec<(u32, Record)>, target: u32) {
    if let Some(rec) = find_mut(store, target) {
        rec.counter -= 1;
    }
}

#[derive(Clone, Copy)]
pub struct ValueResult {
    pub value: f32,
}

// Row 007a2a90: record = Find(key); if (record) result = record->value
// else result.value = <default seam>; return result
pub fn lookup_value(store: &[(u32, Record)], key: u32, default_value: f32) -> ValueResult {
    match find_ref(store, key) {
        Some(rec) => ValueResult { value: rec.value },
        None => ValueResult { value: default_value },
    }
}

// Row 007a2ae0: if (found && found->output.w) { *out = found->output; return true } return false
pub fn copy_output(store: &[(u32, Record)], target: u32, out: &mut Output) -> bool {
    if let Some(found) = find_ref(store, target) {
        if found.output.w != 0 {
            *out = found.output;
            return true;
        }
    }
    false
}

// Row 007a2b40: if (found) return found->flag; return 0
pub fn lookup_flag(store: &[(u32, Record)], target: u32) -> u8 {
    match find_ref(store, target) {
        Some(found) => found.flag,
        None => 0,
    }
}

// Row 007a2da0: if (found) return found->unk04; return 0
pub fn lookup_unk04(store: &[(u32, Record)], target: u32) -> u32 {
    match find_ref(store, target) {
        Some(found) => found.unk04,
        None => 0,
    }
}

// Row 007a3360: if (found) return found->result; return 0
pub fn lookup_result(store: &[(u32, Record)], target: u32) -> u32 {
    match find_ref(store, target) {
        Some(found) => found.result,
        None => 0,
    }
}

#[derive(Clone, Copy)]
pub struct KeyedElem {
    pub key: i32,
    pub m04: i32,
}

// Row 007a2de0: iKey = arg1->m_c; pkElem = Find(this, iKey); if (pkElem) pkElem->m_04 = arg2
pub fn store_elem_value(elems: &mut [KeyedElem], key_source: i32, value: i32) {
    if let Some(elem) = elems.iter_mut().find(|e| e.key == key_source) {
        elem.m04 = value;
    }
}

#[derive(Clone, Copy, Default)]
pub struct EntryFromRef {
    pub unk60: f32,
    pub location: u32,
}

// Row 007a2b80: if (!ref) return; entry = Find(ref); if (entry)
// { converted.value = <clock seam>; entry->unk60 = converted; entry->location = ref->locate() }
pub fn update_entry_from_ref(
    store: &mut Vec<(u32, EntryFromRef)>,
    key: Option<u32>,
    clock: f32,
    locate: impl FnOnce() -> u32,
) {
    let key = match key {
        Some(k) => k,
        None => return,
    };
    if let Some((_, entry)) = store.iter_mut().find(|(k, _)| *k == key) {
        entry.unk60 = clock;
        entry.location = locate();
    }
}

// Row 007a45e0: if (!m28) return; key = actor->key; target = ev->target;
// if (target && lookup_unk04(key) == target) store_elem_value(key, 0)
pub fn event_dispatch(
    enabled: bool,
    actor_key: u32,
    target: Option<u32>,
    lookup: impl Fn(u32) -> u32,
    store: impl FnOnce(u32, i32),
) {
    if !enabled {
        return;
    }
    if let Some(target) = target {
        if lookup(actor_key) == target {
            store(actor_key, 0);
        }
    }
}

pub struct CachedCheck {
    pub cached: i32,
}

impl CachedCheck {
    // Row 007a6790: if (cached == -1) cached = provider() != 0; return cached == 1
    pub fn check(&mut self, provider: impl FnOnce() -> i32) -> bool {
        if self.cached == -1 {
            self.cached = (provider() != 0) as i32;
        }
        self.cached == 1
    }
}

// Row 007a6820: return target->check(2) != 0  (as char)
pub fn mode_check_2(check: impl FnOnce(i32) -> i32) -> i8 {
    (check(2) != 0) as i8
}

// Row 007a6840: return target->check(3) ? true : false
pub fn mode_check_3(check: impl FnOnce(i32) -> i32) -> bool {
    check(3) != 0
}

// Row 007a6860: return target->check(4) != 0  (as char)
pub fn mode_check_4(check: impl FnOnce(i32) -> i32) -> i8 {
    (check(4) != 0) as i8
}

// Row 007a8320: return callee(b, a)  (argument order swapped)
pub fn forward_swapped_a(a: i32, b: i32, callee: impl FnOnce(i32, i32) -> i32) -> i32 {
    callee(b, a)
}

// Row 007a8340: return callee(b, a)  (argument order swapped)
pub fn forward_swapped_b(a: i32, b: i32, callee: impl FnOnce(i32, i32) -> i32) -> i32 {
    callee(b, a)
}

#[derive(Clone)]
pub struct PathState {
    pub count: i32,
    pub m20: i32,
    pub state: i32,
    pub value14: f32,
    pub cached: i32,
}

// Row 007a67c0: if (p->count < 2) return false; if (!a->can(0, tag)) return false;
// if (p->value14 == 0) p->value14 = p->target->measure(); if (p->value14 > 0.33) return false; return true
pub fn path_check_two(
    p: &mut PathState,
    can: impl FnOnce(i32, i32) -> bool,
    measure: impl FnOnce() -> f32,
    tag: impl FnOnce() -> i32,
) -> bool {
    if p.count < 2 {
        return false;
    }
    if !can(0, tag()) {
        return false;
    }
    if p.value14 == 0.0 {
        p.value14 = measure();
    }
    if p.value14 > 0.33 {
        return false;
    }
    true
}

// Row 007a6e90: if (p->count < 3) return false; if (p->m20 < 1) return false;
// if (!a->can(2, tag)) return false; if (p->state == MIN) p->refresh();
// if (p->state <= 0) return false; return p->cached_check() ? false : true
pub fn path_check_six(
    p: &mut PathState,
    can: impl FnOnce(i32, i32) -> bool,
    refresh: impl FnOnce(&mut PathState),
    provider: impl FnOnce() -> i32,
    tag: i32,
) -> bool {
    if p.count < 3 {
        return false;
    }
    if p.m20 < 1 {
        return false;
    }
    if !can(2, tag) {
        return false;
    }
    if p.state == i32::MIN {
        refresh(p);
    }
    if p.state <= 0 {
        return false;
    }
    let mut cached = CachedCheck { cached: p.cached };
    let result = cached.check(provider);
    p.cached = cached.cached;
    !result
}

pub struct PathSeven {
    pub unk04: i32,
    pub unk10: i32,
    pub unk08: i32,
}

// Row 007a6ef0: if (b->unk04 < 2) return false; if (!a->can(3, tag)) return false;
// if (b->unk10 == MIN) b->refresh(); if (b->unk10 <= 0) return false;
// if (b->unk08 == -1) b->unk08 = provider() != 0; return b->unk08 != 1
pub fn path_check_seven(
    b: &mut PathSeven,
    can: impl FnOnce(i32, i32) -> bool,
    refresh: impl FnOnce(&mut PathSeven),
    provider: impl FnOnce() -> i32,
    tag: i32,
) -> bool {
    if b.unk04 < 2 {
        return false;
    }
    if !can(3, tag) {
        return false;
    }
    if b.unk10 == i32::MIN {
        refresh(b);
    }
    if b.unk10 <= 0 {
        return false;
    }
    if b.unk08 == -1 {
        b.unk08 = (provider() != 0) as i32;
    }
    b.unk08 != 1
}
