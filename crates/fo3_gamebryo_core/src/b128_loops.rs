// Loop, copy, init and held-getter rows. Allocator / heap operations are
// seams; element order and loop bounds follow the canon traces exactly.

// Row 007a65e0 (HELD, trivial getter): return table[idx]
// Held only for the unidentified global table; the table is a seam slice.
pub fn indexed_global_value(table: &[i32], idx: usize) -> i32 {
    table[idx]
}

pub struct ValueCell {
    pub v: i32,
}

// Row 007ab510 (HELD, trivial getter): return p->v
pub fn pointed_value(p: &ValueCell) -> i32 {
    p.v
}

// Row 007ab520 (HELD, trivial getter): return p->v
pub fn pointed_value2(p: &ValueCell) -> i32 {
    p.v
}

#[derive(Default)]
pub struct GrowArray {
    pub buffer: Vec<i32>,
}

// Row 007a1da0: dest.set_size(count); for i in 0..count { dest.buffer[i] = entries[i].value }
pub fn copy_values(entries: &[i32], dest: &mut GrowArray) {
    dest.buffer.resize(entries.len(), 0);
    for i in 0..entries.len() {
        dest.buffer[i] = entries[i];
    }
}

#[derive(Default)]
pub struct PtrGrowArray {
    pub data: Vec<usize>,
    pub zero_filled_flag: bool,
}

// Row 007a1cc0: out.set_size(count, true); for i in 0..count { out.data[i] = entries[i].item }
pub fn copy_items(entries: &[usize], out: &mut PtrGrowArray) {
    out.data.resize(entries.len(), 0);
    out.zero_filled_flag = true;
    for i in 0..entries.len() {
        out.data[i] = entries[i];
    }
}

#[derive(Clone, Default)]
pub struct DataArray {
    pub data: Vec<i32>,
}

impl DataArray {
    // Row 007a1710: dst.resize(count, 1); for i in 0..count { dst.data[i] = data[i] }
    pub fn copy_to(&self, dst: &mut DataArray) {
        dst.data.resize(self.data.len(), 0);
        for i in 0..self.data.len() {
            dst.data[i] = self.data[i];
        }
    }
}

pub struct SubOwner {
    pub sub: DataArray,
}

// Row 007a1ca0: o->sub.copy_from(&this->sub)  (receiver is o's sub, source is this sub)
pub fn copy_sub_to(source: &SubOwner, other: &mut SubOwner) {
    source.sub.copy_to(&mut other.sub);
}

// Row 007a6690: for i in 0..4 { table[i] = make(i) }
pub fn fill_handler_table(table: &mut [i32; 4], make: impl Fn(usize) -> i32) {
    for i in 0..4 {
        table[i] = make(i);
    }
}

#[derive(Default)]
pub struct ModeObj {
    pub count: usize,
    pub calls: Vec<(usize, i32)>,
}

impl ModeObj {
    fn set_mode(&mut self, index: usize, mode: i32) {
        self.calls.push((index, mode));
    }
}

// Row 007a6cf0: for i in 0..o->count { o->set(i, 2) }
pub fn set_all_modes(obj: &mut ModeObj) {
    let mut i = 0;
    while i < obj.count {
        obj.set_mode(i, 2);
        i += 1;
    }
}

// Row 007a6d20: half = count >> 1; for i in 0..half { set(i, 2) } for i in half..count { set(i, 3) }
pub fn set_split_modes(obj: &mut ModeObj) {
    let half = obj.count >> 1;
    let mut i = 0;
    while i < half {
        obj.set_mode(i, 2);
        i += 1;
    }
    let mut i = half;
    while i < obj.count {
        obj.set_mode(i, 3);
        i += 1;
    }
}

// Row 007a9440: for i in 0..count { free(data[i]) } free(data buffer seam)
pub fn free_all(items: Vec<usize>, free_one: &mut dyn FnMut(usize), free_buffer: &mut dyn FnMut()) {
    for i in 0..items.len() {
        free_one(items[i]);
    }
    free_buffer();
}

pub struct FreeObj {
    pub unk08: i32,
    pub unk0c: i32,
}

// Row 007a8ae0: p->unk08 = 0; p->unk0c = 0; free(p) seam
pub fn zero_and_free(obj: &mut FreeObj, free: impl FnOnce()) {
    obj.unk08 = 0;
    obj.unk0c = 0;
    free();
}

// Row 007a91b0: step1(); step2(); step3(); step4(); delete global; global = none
pub fn shutdown_sequence(
    step1: &mut dyn FnMut(),
    step2: &mut dyn FnMut(),
    step3: &mut dyn FnMut(),
    step4: &mut dyn FnMut(),
    global: &mut Option<i32>,
    free: &mut dyn FnMut(i32),
) {
    step1();
    step2();
    step3();
    step4();
    if let Some(value) = global.take() {
        free(value);
    }
}

// Row 007a7c60: cleanup(0)
pub fn destroy_with_zero(cleanup: &mut dyn FnMut(i32)) {
    cleanup(0);
}

// Row 007a9190: cleanup(1); build()
pub fn restart(cleanup: &mut dyn FnMut(i32), build: &mut dyn FnMut()) {
    cleanup(1);
    build();
}

#[derive(Default)]
pub struct Tally {
    pub active: i32,
    pub yes: i32,
    pub no: i32,
}

// Row 007a0bf0: for each record { p = get seam (pre-resolved by caller);
// if (p) { if (p.active) ++active; if (p.check) ++yes; else ++no } }
// (the else binds to the second if, exactly as in the trace)
pub fn tally_items(items: &[Option<(bool, bool)>], tally: &mut Tally) {
    for item in items.iter() {
        if let Some((active, check)) = item {
            if *active {
                tally.active += 1;
            }
            if *check {
                tally.yes += 1;
            } else {
                tally.no += 1;
            }
        }
    }
}

pub struct CountEntry {
    pub key: u32,
    pub count: i32,
}

pub struct ActorRef {
    pub id: u32,
    pub value: u32,
}

// Row 007a0c60: for each entry { entry->count = 0; for each actor
// { if (actor != sentinel && actor->value == entry->key) ++entry->count } }
pub fn count_matches(entries: &mut [CountEntry], actors: &[ActorRef], sentinel: u32) {
    for entry in entries.iter_mut() {
        entry.count = 0;
        for actor in actors.iter() {
            if actor.id != sentinel && actor.value == entry.key {
                entry.count += 1;
            }
        }
    }
}

pub struct TimedItem {
    pub key: i32,
    pub value: f32,
}

// Row 007ad760: for i in 0..count { item = data[i]; age = clock - item.value;
// if (age > 10.0) { remove_fast(i); --i } else if (item.key == key) return true } return false
pub fn timed_contains(items: &mut Vec<TimedItem>, key: i32, clock: f32) -> bool {
    let mut i = 0usize;
    while i < items.len() {
        let age = clock - items[i].value;
        if age > 10.0 {
            items.swap_remove(i);
            continue;
        } else if items[i].key == key {
            return true;
        }
        i += 1;
    }
    false
}

pub struct TimedPoint {
    pub time: f32,
    pub point: crate::b128_mathrows::Pt,
}

// Row 007ad810: if (radius == -1.0) radius = default seam; else radius = radius * radius;
// for i in 0..count { item = &data[i]; age = clock - item->time;
// if (age > 10.0) { remove_fast(i); i-- } else if (dist(item->point, pos) < radius) return true } return false
pub fn timed_contains_near(
    items: &mut Vec<TimedPoint>,
    pos: &crate::b128_mathrows::Pt,
    mut radius: f32,
    default_radius: f32,
    clock: f32,
    dist: impl Fn(&crate::b128_mathrows::Pt, &crate::b128_mathrows::Pt) -> f32,
) -> bool {
    if radius == -1.0 {
        radius = default_radius;
    } else {
        radius = radius * radius;
    }
    let mut i = 0usize;
    while i < items.len() {
        let age = clock - items[i].time;
        if age > 10.0 {
            items.swap_remove(i);
            continue;
        } else if dist(&items[i].point, pos) < radius {
            return true;
        }
        i += 1;
    }
    false
}

pub struct InitValues {
    pub value00: i32,
    pub value04: i32,
    pub value08: i32,
    pub value0c: i32,
    pub value10: i32,
    pub value14: i32,
}

// Row 007a9420: value00..0c = 0; value10 = -1; value14 = arg; return this
pub fn init_values(arg: i32) -> InitValues {
    InitValues { value00: 0, value04: 0, value08: 0, value0c: 0, value10: -1, value14: arg }
}

#[derive(Default)]
pub struct IndexStore {
    pub data: Vec<i32>,
}

// Row 007a3a50: i = next_index seam; data[i] = item; return i
pub fn alloc_store(store: &mut IndexStore, item: i32, next_index: impl FnOnce() -> usize) -> usize {
    let i = next_index();
    if store.data.len() <= i {
        store.data.resize(i + 1, 0);
    }
    store.data[i] = item;
    i
}

// Row 007a45a0: result = -100; lookup seam(0, value, &result, &other, &found, &value); return result
pub fn lookup_with_out_params(
    value: u32,
    seam: impl FnOnce(u32, u32, &mut i32, &mut u32, &mut bool, &mut u32),
) -> i32 {
    let mut result: i32 = -100;
    let mut other: u32 = 0;
    let mut found: bool = false;
    let mut value_mut = value;
    seam(0, value, &mut result, &mut other, &mut found, &mut value_mut);
    result
}

// Row 007b7600: read value (4) seam; read other (4) seam;
// if (value < high seam && value > low seam) value += clock seam
pub fn read_adjusted(
    values: &mut (f32, f32),
    next: &mut dyn FnMut() -> f32,
    low: f32,
    high: f32,
    clock: f32,
) {
    values.0 = next();
    values.1 = next();
    if values.0 < high && values.0 > low {
        values.0 += clock;
    }
}

// Row 007b75a0: value = first; if (first < high seam && first > low seam) value -= clock seam;
// write value (4) seam; write second (4) seam
pub fn write_adjusted(
    first: f32,
    second: f32,
    sink: &mut dyn FnMut(f32),
    low: f32,
    high: f32,
    clock: f32,
) {
    let mut value = first;
    if first < high && first > low {
        value -= clock;
    }
    sink(value);
    sink(second);
}
