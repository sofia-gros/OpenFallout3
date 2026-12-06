// Drafts recovered from the canon bodies of the 00740000 block: small
// self-contained accessors, the array growth routine, the save/load entry
// pair, the remove-by-key sweep and the action reset. Callees and globals
// are received through seam parameters; the computation trace of each
// body is reproduced exactly.

// ---- simple accessors ----

/// Array holder read by index.
pub struct IndexedArray {
    pub values: [i32; 8],
}

impl IndexedArray {
    pub fn value_at(&self, index: i32) -> i32 {
        self.values[index as usize]
    }
}

/// Forwarder that passes its argument straight to the inner object.
#[derive(Default)]
pub struct InnerTarget {
    pub call_count: u32,
}

impl InnerTarget {
    pub fn refresh(&mut self) {
        self.call_count += 1;
    }
}

pub struct ForwardingOwner<'a> {
    pub inner: &'a mut InnerTarget,
}

impl ForwardingOwner<'_> {
    pub fn forward_refresh(&mut self) {
        self.inner.refresh();
    }
}

/// Holder that may point at a record carrying a single value.
pub struct ValueSlot {
    pub value: i32,
}

pub struct SlotOwner {
    pub slot: Option<ValueSlot>,
}

impl SlotOwner {
    pub fn slot_value_or_zero(&self) -> i32 {
        match &self.slot {
            Some(slot) => slot.value,
            None => 0,
        }
    }
}

/// Packed-field reader: bits 9..12 of the flag word.
pub struct NibblePacked {
    pub flags: u32,
}

impl NibblePacked {
    pub fn nibble_field(&self) -> u32 {
        (self.flags >> 9) & 15
    }
}

/// Packed-field reader: bits 13..26 of the packed word.
pub struct WidePacked {
    pub packed: u32,
}

impl WidePacked {
    pub fn wide_field(&self) -> u32 {
        (self.packed >> 13) & 0x3fff
    }
}

// ---- self destruct with conditional release ----

/// Memory manager seam: records release calls in order.
#[derive(Default)]
pub struct MemorySeam {
    pub released: Vec<usize>,
}

/// Object that initialises itself and is then released when the low
/// flag bit is set; it returns itself either way.
pub struct SelfReleasing {
    pub id: usize,
    pub init_calls: u32,
}

impl SelfReleasing {
    pub fn initialise_and_maybe_release(&mut self, flags: u32, memory: &mut MemorySeam) -> &mut Self {
        self.init_calls += 1;
        if flags & 1 != 0 {
            memory.released.push(self.id);
        }
        self
    }
}

// ---- action reset ----

/// Three-component vector with a scale-reset seam call.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn scale_reset(&mut self, factor: f32, calls: &mut Vec<f32>) {
        calls.push(factor);
        self.x *= factor;
        self.y *= factor;
        self.z *= factor;
    }
}

/// Notification target seam.
#[derive(Default)]
pub struct NotifyTarget {
    pub notifications: Vec<(u8, i32)>,
}

impl NotifyTarget {
    pub fn notify(&mut self, index: u8, mode: i32) {
        self.notifications.push((index, mode));
    }
}

/// World/menu global state received as a seam.
pub struct ResetGlobals {
    pub world_flagged: bool,
    pub menu_active: bool,
    pub default_vector: Vec3,
}

/// Owner of an in-progress action that is reset to its idle state.
pub struct ActionOwner {
    pub target: Option<NotifyTarget>,
    pub index: u8,
    pub vector: Vec3,
    pub active: u8,
    pub scale_calls: Vec<f32>,
}

impl ActionOwner {
    pub fn reset_action(&mut self, globals: &ResetGlobals) {
        if !globals.world_flagged {
            if let Some(target) = &mut self.target {
                if !globals.menu_active {
                    target.notify(self.index, 0);
                }
            }
        }
        self.index = 127;
        let mut vector = self.vector;
        vector.scale_reset(0.0, &mut self.scale_calls);
        self.vector = vector;
        self.active = 0;
        self.vector = globals.default_vector;
    }
}

// ---- array growth ----

/// Growable buffer bookkeeping: logical size, reserved size, and the
/// reallocation seam (recorded as (new capacity, old size) pairs).
#[derive(Default)]
pub struct GrowableArray {
    pub logical_size: u32,
    pub reserved_size: u32,
    pub buffer_allocated: bool,
    pub reallocations: Vec<(u32, u32)>,
}

impl GrowableArray {
    pub fn append_slot(&mut self) -> u32 {
        let full = self.logical_size == self.reserved_size;
        if full {
            if self.reserved_size == 0 {
                let cap = 4u32;
                self.buffer_allocated = true;
                self.reserved_size = cap;
            } else {
                let new_cap = if self.reserved_size > 0x400 {
                    self.reserved_size + 0x400
                } else {
                    self.reserved_size * 2
                };
                self.reallocations.push((new_cap, self.logical_size));
                self.reserved_size = new_cap;
            }
        }
        self.logical_size += 1;
        self.logical_size - 1
    }
}

// ---- save / load entry pair ----

/// Resolver seam shared by the save and load paths.
pub struct Resolver {
    pub id_by_ref: Vec<(i32, i32, i32)>,
    pub ref_by_id: Vec<(i32, i32, i32)>,
}

impl Resolver {
    pub fn id_for(&self, form: i32, reference: i32) -> i32 {
        for &(f, r, id) in &self.id_by_ref {
            if f == form && r == reference {
                return id;
            }
        }
        0
    }
    pub fn ref_for(&self, form: i32, id: i32) -> i32 {
        for &(f, i, r) in &self.ref_by_id {
            if f == form && i == id {
                return r;
            }
        }
        0
    }
}

/// Owner seam supplying the resolver, when present.
pub struct EntryOwner {
    pub resolver: Option<Resolver>,
}

/// Stream seam for the save path: records every write in order.
#[derive(Default)]
pub struct SaveStream {
    pub form_writes: Vec<(i32, i32)>,
    pub byte_writes: Vec<(i32, u32, i32)>,
    pub owner: Option<EntryOwner>,
}

impl SaveStream {
    pub fn write_form(&mut self, form: i32, flags: i32) {
        self.form_writes.push((form, flags));
    }
    pub fn write_value(&mut self, value: i32, size: u32, flags: i32) {
        self.byte_writes.push((value, size, flags));
    }
}

/// Stream seam for the load path: supplies values in order.
#[derive(Default)]
pub struct LoadStream {
    pub form_value: i32,
    pub values: std::collections::VecDeque<i32>,
    pub owner: Option<EntryOwner>,
}

impl LoadStream {
    pub fn read_form(&mut self) -> i32 {
        self.form_value
    }
    pub fn read_value(&mut self) -> i32 {
        self.values.pop_front().unwrap_or(0)
    }
}

/// One saved entry: a form, an optional resolved reference, a word and
/// six trailing bytes.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct SaveEntry {
    pub form: i32,
    pub reference: i32,
    pub word: i32,
    pub bytes: [u8; 6],
}

impl SaveEntry {
    pub fn save(&self, stream: &mut SaveStream) {
        let owner = stream.owner.as_ref();
        stream.write_form(self.form, 0);
        let mut id: i32 = -1;
        if self.reference != 0 {
            if let Some(owner) = owner {
                if let Some(resolver) = &owner.resolver {
                    id = resolver.id_for(self.form, self.reference);
                }
            }
        }
        stream.write_value(id, 4, 0);
        stream.write_value(self.word, 4, 0);
        for &byte in &self.bytes {
            stream.write_value(byte as i32, 1, 0);
        }
    }

    pub fn load(&mut self, stream: &mut LoadStream) {
        let owner = stream.owner.as_ref();
        self.form = stream.read_form();
        let mut id: i32 = -1;
        let read_id = stream.read_value();
        id = read_id;
        if id != -1 {
            if let Some(owner) = owner {
                if let Some(resolver) = &owner.resolver {
                    self.reference = resolver.ref_for(self.form, id);
                }
            }
        }
        self.word = stream.read_value();
        for byte in &mut self.bytes {
            *byte = stream.read_value() as u8;
        }
    }
}

// ---- remove-by-key sweep ----

/// Keyed record used by the sweep.
#[derive(Clone, PartialEq, Debug)]
pub struct Keyed {
    pub key: i32,
    pub id: usize,
}

/// Owner holding two single slots, a plain field and two keyed lists;
/// the sweep drops every record whose key matches.
#[derive(Default)]
pub struct SweepOwner {
    pub slot_a: Option<Keyed>,
    pub slot_b: Option<Keyed>,
    pub list_a: Vec<Keyed>,
    pub single: Option<Keyed>,
    pub list_b: Vec<Keyed>,
}

impl SweepOwner {
    pub fn remove_by_key(&mut self, key: i32, memory: &mut MemorySeam) {
        if let Some(slot) = &self.slot_a {
            if slot.key == key {
                memory.released.push(slot.id);
                self.slot_a = None;
            }
        }
        if let Some(slot) = &self.slot_b {
            if slot.key == key {
                memory.released.push(slot.id);
                self.slot_b = None;
            }
        }
        let mut index = 0;
        while index < self.list_a.len() {
            if self.list_a[index].key == key {
                let item = self.list_a.remove(index);
                memory.released.push(item.id);
                index = 0;
            } else {
                index += 1;
            }
        }
        if let Some(single) = &self.single {
            if single.key == key {
                self.single = None;
            }
        }
        let mut index = 0;
        while index < self.list_b.len() {
            if self.list_b[index].key == key {
                self.list_b.remove(index);
            } else {
                index += 1;
            }
        }
    }
}

#[cfg(test)]
mod wv_b17_tests;
