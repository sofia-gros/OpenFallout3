//! Two-part fan-out calls, save records with byte-swap guards, list
//! comparisons, growable arrays, constructor defaults and stream
//! writers with value-dependent branches.

// ---- fan-out: part B first (if present), then part A ----

pub trait FanOutPart {
    fn handle(&mut self, arg: u64);
}

pub struct FanOutRecord {
    pub field_00: i32,
    pub part_b: Option<Box<dyn FanOutPart>>,
    pub part_a: Option<Box<dyn FanOutPart>>,
}

impl FanOutRecord {
    pub fn fan_out(&mut self, arg: u64) {
        if let Some(part) = self.part_b.as_mut() {
            part.handle(arg);
        }
        if let Some(part) = self.part_a.as_mut() {
            part.handle(arg);
        }
    }
}

// ---- save record: optional byte-swap around the chunk write ----

pub struct ChunkSaveRecord {
    pub first: u32,
    pub second: u32,
}

impl ChunkSaveRecord {
    pub fn save_chunk(
        &mut self,
        big_endian: bool,
        write_chunk: &mut dyn FnMut(u32, &[u8]) -> bool,
    ) -> bool {
        if big_endian {
            self.second = self.second.swap_bytes();
        }
        let mut bytes = [0u8; 8];
        bytes[0..4].copy_from_slice(&self.first.to_ne_bytes());
        bytes[4..8].copy_from_slice(&self.second.to_ne_bytes());
        let result = write_chunk(0x5444_5350, &bytes);
        if big_endian {
            self.second = self.second.swap_bytes();
        }
        result
    }
}

// ---- linked list inequality (item handles, 0 = empty) ----

pub struct CompareNode {
    pub item: u64,
    pub next: Option<Box<CompareNode>>,
}

impl CompareNode {
    pub fn is_empty(&self) -> bool {
        self.next.is_none() && self.item == 0
    }

    pub fn differs_from(&self, rhs: &CompareNode) -> bool {
        let mut r: Option<&CompareNode> = Some(rhs);
        if !self.is_empty() {
            let mut left: Option<&CompareNode> = Some(self);
            while let Some(node) = left {
                let r_node = r;
                if node.item == 0
                    || r_node.is_none()
                    || r_node.unwrap().item == 0
                    || node.item != r_node.unwrap().item
                {
                    return true;
                }
                r = r_node.unwrap().next.as_deref();
                left = node.next.as_deref();
            }
            if r.is_some() {
                return true;
            }
        } else if !rhs.is_empty() {
            return true;
        }
        false
    }
}

// ---- pairwise list inequality using a per-value compare seam ----

pub struct ValueNode {
    pub data: u64,
    pub next: Option<Box<ValueNode>>,
}

impl ValueNode {
    pub fn is_empty(&self) -> bool {
        self.next.is_none() && self.data == 0
    }

    pub fn differs_from(
        &self,
        right: Option<&ValueNode>,
        value_differs: &mut dyn FnMut(u64, u64) -> bool,
    ) -> bool {
        let mut left: Option<&ValueNode> = Some(self);
        let mut right = right;
        while let Some(r) = right {
            if r.is_empty() {
                break;
            }
            match left {
                None => return true,
                Some(l) => {
                    if l.is_empty() {
                        return true;
                    }
                }
            }
            let l = left.unwrap();
            if value_differs(l.data, r.data) {
                return true;
            }
            right = r.next.as_deref();
            left = l.next.as_deref();
        }
        if let Some(l) = left {
            if !l.is_empty() {
                return true;
            }
        }
        false
    }
}

// ---- growable array: reserve one slot, doubling or +1024 ----

pub struct GrowArray {
    pub size: u32,
    pub capacity: u32,
}

impl GrowArray {
    pub fn reserve_one(
        &mut self,
        allocate: &mut dyn FnMut(u32),
        grow: &mut dyn FnMut(u32, u32),
    ) -> u32 {
        if self.size == self.capacity {
            if self.capacity == 0 {
                allocate(4);
                self.capacity = 4;
            } else {
                let next = if self.capacity > 1024 {
                    self.capacity + 1024
                } else {
                    self.capacity * 2
                };
                grow(next, self.size);
                self.capacity = next;
            }
        }
        self.size += 1;
        self.size - 1
    }
}

// ---- constructor defaults for a fresh owner record ----

pub struct FreshOwnerRecord {
    pub global_ref: u64,
    pub value_04: f32,
    pub field_08: i32,
    pub field_0c: i32,
    pub byte_10: u8,
    pub byte_11: u8,
    pub word_12: u16,
    pub value_14: f32,
    pub byte_18: u8,
    pub byte_19: u8,
    pub word_1a: u16,
    pub field_1c: i32,
}

impl FreshOwnerRecord {
    pub fn reset_defaults(&mut self, global_address: u64, global_value: f32) {
        self.value_04 = global_value;
        self.value_14 = 0.0;
        self.global_ref = global_address;
        self.field_08 = 0;
        self.field_0c = 0;
        self.byte_10 = 0;
        self.byte_11 = 0;
        self.byte_18 = 0;
        self.field_1c = 0;
    }
}

// ---- kind byte at +0x20 gates the value at +0x28 (kind == 0x0e) ----

pub struct Kind0eAt20Record {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub kind: u8,
    pub byte_21: i8,
    pub byte_22: i8,
    pub byte_23: i8,
    pub byte_24: i8,
    pub byte_25: i8,
    pub byte_26: i8,
    pub byte_27: i8,
    pub value: i32,
}

impl Kind0eAt20Record {
    pub fn value_if_kind_0x0e(&self) -> i32 {
        if self.kind == 0x0e {
            return self.value;
        }
        0
    }
}

// ---- mark up to (count - limit) list items, walking the global list ----

pub struct MarkItem {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub byte_20: u8,
    pub marked: bool,
}

pub struct MarkNode {
    pub field_00: i32,
    pub next: Option<Box<MarkNode>>,
    pub item: Option<MarkItem>,
}

pub fn mark_excess_items(count: u32, limit: u32, head: Option<&mut MarkNode>) {
    if count != 0 && count > limit {
        let mut remaining = (count - limit) as i32;
        let mut node = head;
        while let Some(current) = node {
            if remaining <= 0 {
                break;
            }
            if let Some(item) = current.item.as_mut() {
                item.marked = true;
                remaining -= 1;
            }
            node = current.next.as_deref_mut();
        }
    }
}

// ---- global slot values with a zeroed fallback ----

pub struct SlotValue {
    pub value: f32,
}

pub struct GlobalSlotValues {
    pub slots: [Option<SlotValue>; 16],
    pub fallback: f32,
}

impl GlobalSlotValues {
    pub fn get(&mut self, index: u32) -> f32 {
        if let Some(slot) = &self.slots[index as usize] {
            return slot.value;
        }
        self.fallback = 0.0;
        self.fallback
    }
}

pub fn forward_slot_value(
    globals: &mut GlobalSlotValues,
    index: u32,
    a2: i32,
    a3: f32,
    a4: i32,
    forward: &mut dyn FnMut(u32, f32, i32, f32, i32),
) {
    let mut value = 0.0f32;
    if index <= 15 {
        value = globals.get(index);
    }
    forward(index, value, a2, a3, a4);
}

// ---- five-field copy in order second, first, third, fourth, value ----

pub struct ByteCopyRecord {
    pub first: u8,
    pub second: u8,
    pub third: u8,
    pub fourth: u8,
    pub value: u32,
}

impl ByteCopyRecord {
    pub fn copy_from(&mut self, source: Option<&Self>) {
        if let Some(source) = source {
            self.second = source.second;
            self.first = source.first;
            self.third = source.third;
            self.fourth = source.fourth;
            self.value = source.value;
        }
    }
}

// ---- packed hash: ((value << 32) + (sub << 16)) % divisor ----

pub struct PackedPair {
    pub value: i32,
    pub sub: u16,
}

impl PackedPair {
    pub fn packed(&self) -> i64 {
        ((self.value as i64) << 32) + ((self.sub as i64) << 16)
    }
}

pub struct PackedHashTable {
    pub field_00: i32,
    pub divisor: u32,
}

impl PackedHashTable {
    pub fn hash_of(&self, value: i32, _unused: i32) -> u32 {
        let pair = PackedPair {
            value,
            sub: 0,
        };
        (pair.packed() as u64 % self.divisor as u64) as u32
    }
}

// ---- dispatch through a global handle table, slot function at +0x4c ----

#[derive(Clone, Copy)]
pub struct DispatchEntry {
    pub call: Option<fn(u64, u32) -> f32>,
}

pub fn dispatch_from_table(
    table: &[Option<DispatchEntry>],
    ctx: u64,
    index: u32,
    out: &mut f32,
) -> bool {
    *out = 0.0;
    let mut ok = false;
    if index <= 0x48 {
        if let Some(entry) = table.get(index as usize).copied().flatten() {
            if let Some(call) = entry.call {
                *out = call(ctx, index);
                ok = true;
            }
        }
    }
    ok
}

// ---- resolve the actor pointer, then touch every linked item ----

pub trait LinkedItem {
    fn touch(&mut self);
}

pub struct ItemLink {
    pub item: Option<Box<dyn LinkedItem>>,
    pub next: Option<Box<ItemLink>>,
}

pub struct ActorLinks {
    pub id_or_actor: u64,
    pub next: Option<Box<ItemLink>>,
}

impl ActorLinks {
    pub fn resolve_and_touch(
        &mut self,
        fetch: &mut dyn FnMut(u32) -> Option<u64>,
        cast_actor: &mut dyn FnMut(u64) -> u64,
    ) {
        let id = self.id_or_actor;
        self.id_or_actor = if id != 0 {
            match fetch(id as u32) {
                Some(found) => cast_actor(found),
                None => 0,
            }
        } else {
            0
        };
        let mut node = self.next.as_deref_mut();
        while let Some(link) = node {
            if let Some(item) = link.item.as_mut() {
                item.touch();
            }
            node = link.next.as_deref_mut();
        }
    }
}

// ---- table slot 4 call on the sub-object at +0x20 ----

#[derive(Clone, Copy)]
pub struct SubObject {
    pub slot4: Option<fn(&mut SubObject, i32, u32) -> u64>,
}

#[derive(Clone, Copy)]
pub struct TableObject {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub sub: SubObject,
}

pub fn call_sub_slot4(table: &[Option<TableObject>], index: u32) -> u64 {
    let object = if index <= 72 {
        table.get(index as usize).copied().flatten()
    } else {
        None
    };
    match object {
        Some(mut object) => match object.sub.slot4 {
            Some(call) => call(&mut object.sub, 0, 0x4353_4544),
            None => 0,
        },
        None => 0,
    }
}

// ---- stream write with a signed-byte-dependent tail ----

pub trait ValueStream {
    fn write_block(&mut self, bytes: &[u8]);
    fn write_string(&mut self, text: &str, flag: i32);
}

pub struct BranchedStreamValue {
    pub kind: i8,
    pub byte_01: u8,
    pub word_02: u16,
    pub field_04: i32,
    pub text: String,
}

impl BranchedStreamValue {
    pub fn write_to(&self, stream: &mut dyn ValueStream) {
        stream.write_block(&self.kind.to_le_bytes());
        stream.write_block(&self.field_04.to_le_bytes());
        if self.kind >= 0 {
            if self.kind > 4 {
                if self.kind == 5 {
                    let ptr_value = self.text.as_ptr() as u64;
                    stream.write_block(&ptr_value.to_le_bytes()[0..4]);
                }
            } else {
                stream.write_string(&self.text, 0);
            }
        }
    }
}

// ---- two-byte constructor from a small source pair ----

pub struct PatrolPair {
    pub a: i8,
    pub b: i8,
}

pub struct PatrolRecord {
    pub byte_04: i8,
    pub byte_05: i8,
}

impl PatrolRecord {
    pub fn from_pair(pair: PatrolPair) -> Self {
        Self {
            byte_04: pair.a,
            byte_05: pair.b,
        }
    }
}

// ---- entry type check in a global table of tables ----

pub struct TypeEntry {
    pub field_00: i32,
    pub kind: u32,
    pub field_08: i32,
}

pub struct TypeTable {
    pub field_00: i32,
    pub word_04: u16,
    pub count: u16,
    pub entries: Vec<TypeEntry>,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
}

pub fn entry_type_is_special(tables: &[TypeTable], object: Option<&u16>, index: u32) -> bool {
    let mut result = false;
    if let Some(object) = object {
        let id = *object as usize;
        if (index as usize) < tables[id].count as usize {
            match tables[id].entries[index as usize].kind {
                4 | 6 => result = true,
                _ => {}
            }
        }
    }
    result
}

// ---- ordered global calls around a member call ----

pub struct OrderedCallRecord {
    pub first_id: u32,
    pub last_id: u32,
}

pub trait OrderedMember {
    fn refresh(&mut self);
}

pub fn ordered_global_calls(
    first: Option<&OrderedCallRecord>,
    last: Option<&OrderedCallRecord>,
    member: Option<&mut dyn OrderedMember>,
    prepare: &mut dyn FnMut(u64),
    emit: &mut dyn FnMut(u32, u32),
) {
    prepare(0);
    emit(0x4d41_4e49, first.map_or(0, |r| r.first_id));
    let last_id = last.map_or(0, |r| r.last_id);
    if let Some(member) = member {
        member.refresh();
    }
    emit(0x4d41_4e54, last_id);
}

// ---- package flag update after the base update ----

pub struct PackageFlags {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
    pub field_14: u32,
    pub field_18: u32,
    pub flags: u32,
}

impl PackageFlags {
    pub fn update_with_mask(
        &mut self,
        mask: u32,
        context: u64,
        base_update: &mut dyn FnMut(&mut PackageFlags, u32, u64),
    ) {
        base_update(self, mask, context);
        if mask & 0x8000_0000 != 0 {
            self.flags |= 0x8000;
        }
        if mask & 0x4000_0000 != 0 {
            self.flags |= 0x10000;
        }
    }
}

// ---- inner float for kinds 15 and 28, default 1.0 ----

pub struct InnerFloat {
    pub field_00: i32,
    pub value: f32,
}

pub struct KindFloatRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub kind: u8,
    pub field_24: i32,
    pub inner: Option<Box<InnerFloat>>,
}

impl KindFloatRecord {
    pub fn inner_value(&self) -> f32 {
        let mut result = 1.0f32;
        let kind = self.kind;
        if kind == 15 || kind == 28 {
            if let Some(inner) = &self.inner {
                result = inner.value;
            }
        }
        result
    }
}

// ---- blocked output: flag bit 4 blocks, else hand out the value ----

pub struct BlockedValueRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub flags: u32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub field_28: i32,
    pub field_2c: i32,
    pub field_30: i32,
    pub field_34: i32,
    pub field_38: i32,
    pub field_3c: i32,
    pub field_40: i32,
    pub field_44: i32,
    pub field_48: i32,
    pub field_4c: i32,
    pub field_50: i32,
    pub value: Option<u64>,
}

impl BlockedValueRecord {
    pub fn blocked(&self) -> bool {
        (self.flags >> 4) & 1 != 0
    }
    pub fn take_output(&self, output: &mut Option<u64>) -> bool {
        if self.blocked() {
            *output = None;
            return false;
        }
        *output = self.value;
        self.value.is_some()
    }
}

// ---- copy an entry array into a resized destination ----

#[derive(Clone, Copy)]
pub struct SmallEntry {
    pub field_00: i32,
    pub word_04: i16,
}

pub struct SmallEntryArray {
    pub field_00: i32,
    pub entries: Vec<SmallEntry>,
    pub count: u32,
}

impl SmallEntryArray {
    pub fn copy_into(&self, dest: &mut SmallEntryArray) {
        dest.entries.resize(
            self.count as usize,
            SmallEntry {
                field_00: 0,
                word_04: 0,
            },
        );
        dest.count = self.count;
        for i in 0..self.count as usize {
            let src = self.entries[i];
            let dst = &mut dest.entries[i];
            dst.field_00 = src.field_00;
            dst.word_04 = src.word_04;
        }
    }
}

// ---- construct from a byte source: four bytes plus one word ----

pub struct ByteSourceRecord {
    pub byte_00: u8,
    pub byte_01: u8,
    pub byte_02: u8,
    pub byte_03: u8,
    pub field_04: i32,
}

impl ByteSourceRecord {
    pub fn from_source(&mut self, source: &[u8]) -> &mut Self {
        self.byte_00 = source[0];
        self.byte_01 = source[1];
        self.byte_02 = source[2];
        self.byte_03 = source[3];
        self.field_04 = i32::from_le_bytes(source[4..8].try_into().unwrap());
        self
    }
}

// ---- append to the array, returning the slot index ----

#[derive(Clone, Copy)]
pub struct TripleRecord {
    pub first: u32,
    pub second: u32,
    pub third: u32,
}

pub struct TripleArray {
    pub data: Vec<TripleRecord>,
    pub count: u32,
    pub capacity: u32,
}

pub struct TripleArrayOwner {
    pub field_00: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
    pub field_14: u32,
    pub field_18: u32,
    pub field_1c: u32,
    pub field_20: u32,
    pub field_24: u32,
    pub values: TripleArray,
}

impl TripleArrayOwner {
    pub fn append(&mut self, value: TripleRecord, reserve: &mut dyn FnMut(&mut TripleArray) -> u32) -> u32 {
        let array = &mut self.values;
        let index = reserve(array);
        array.data[index as usize] = value;
        index
    }
}
