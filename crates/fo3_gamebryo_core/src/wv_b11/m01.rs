//! Small field readers, flag-bit readers and gated value getters.
//! Every record below mirrors one canon body: the field layout, the
//! condition, the shift/mask order and the returned value are unchanged.

// ---- flag word at +0x1c, bit 0x8000 read as 1/0 ----

pub struct FlagWordRecord {
    pub pad_00: [u8; 0x1c],
    pub value: u32,
}

impl FlagWordRecord {
    pub fn flag_bit15_as_byte(&self) -> i8 {
        if self.value & 0x8000 != 0 {
            return 1;
        }
        0
    }
}

// ---- kind byte at +0x00 gates the value at +0x08 (kind == 4) ----

pub struct Kind4Record {
    pub kind: u8,
    pub field_04: i32,
    pub value: i32,
}

impl Kind4Record {
    pub fn value_if_kind4(&self) -> i32 {
        if self.kind == 4 {
            return self.value;
        }
        0
    }
}

// ---- kind byte at +0x00 gates the value at +0x08 (kind == 5) ----

pub struct Kind5Record {
    pub kind: u8,
    pub pad_01: [u8; 7],
    pub value: i32,
}

impl Kind5Record {
    pub fn value_if_kind5(&self) -> i32 {
        if self.kind == 5 {
            return self.value;
        }
        0
    }
}

// ---- zero byte at +0x00 gates the value at +0x04 ----

pub struct ZeroGatedValue {
    pub gate: u8,
    pub value: i32,
}

impl ZeroGatedValue {
    pub fn value_if_gate_zero(&self) -> i32 {
        if self.gate == 0 {
            return self.value;
        }
        0
    }
}

// ---- kind byte at +0x00 gates the value at +0x08 (kind == 0) ----

pub struct Kind0Record {
    pub kind: u8,
    pub field_04: i32,
    pub value: i32,
}

impl Kind0Record {
    pub fn value_if_kind0(&self) -> i32 {
        if self.kind == 0 {
            return self.value;
        }
        0
    }
}

// ---- kind byte at +0x00 gates the value at +0x04 (kind == 1) ----

pub struct Kind1Record {
    pub kind: u8,
    pub value: i32,
}

impl Kind1Record {
    pub fn value_if_kind1(&self) -> i32 {
        if self.kind == 1 {
            return self.value;
        }
        0
    }
}

// ---- flag byte at +0x00 gates the value at +0x08 (flag == 1) ----

pub struct FlagGatedValue {
    pub flag: u8,
    pub pad_04: i32,
    pub value: i32,
}

impl FlagGatedValue {
    pub fn value_if_flag_set(&self) -> i32 {
        if self.flag == 1 {
            return self.value;
        }
        0
    }
}

// ---- kind byte at +0x00 gates the value at +0x04 (kind == 2) ----

pub struct Kind2Record {
    pub kind: u8,
    pub value: i32,
}

impl Kind2Record {
    pub fn value_if_kind2(&self) -> i32 {
        if self.kind == 2 {
            return self.value;
        }
        0
    }
}

// ---- byte at +0x1c, bit 5 ----

pub struct Byte1cRecordA {
    pub pad_00: [u8; 0x1c],
    pub byte_1c: u8,
}

impl Byte1cRecordA {
    pub fn bit5_of_byte1c(&self) -> u8 {
        let mut v = self.byte_1c;
        v >>= 5;
        v &= 1;
        v
    }
}

// ---- byte at +0x1c, bit 4 ----

pub struct Byte1cRecordB {
    pub pad_00: [u8; 0x1c],
    pub byte_1c: u8,
}

impl Byte1cRecordB {
    pub fn bit4_of_byte1c(&self) -> u8 {
        let mut v = self.byte_1c;
        v >>= 4;
        v &= 1;
        v
    }
}

// ---- word at +0x1c, bit 0x4000 as bool ----

pub struct Word1cRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub word_1c: u32,
}

impl Word1cRecord {
    pub fn has_bit14(&self) -> bool {
        self.word_1c & 0x4000 != 0
    }
}

// ---- byte at +0x1c, bit 3 ----

pub struct Byte1cRecordC {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub byte_1c: u8,
}

impl Byte1cRecordC {
    pub fn bit3_of_byte1c(&self) -> u8 {
        let mut v = self.byte_1c;
        v >>= 3;
        v &= 1;
        v
    }
}

// ---- word at +0x1c, bit 8 ----

pub struct Word1cRecordB {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub word_1c: u32,
}

impl Word1cRecordB {
    pub fn bit8_of_word1c(&self) -> u8 {
        ((self.word_1c >> 8) & 1) as u8
    }
}

// ---- word at +0x1c, bit 10 ----

pub struct Word1cRecordC {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub word_1c: u32,
}

impl Word1cRecordC {
    pub fn bit10_of_word1c(&self) -> u8 {
        ((self.word_1c >> 10) & 1) as u8
    }
}

// ---- word at +0x1c, bit 11 as signed byte ----

pub struct Word1cRecordD {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub word_1c: u32,
}

impl Word1cRecordD {
    pub fn bit11_of_word1c(&self) -> i8 {
        let mut t = (self.word_1c >> 11) as u8;
        t &= 1;
        t as i8
    }
}

// ---- kind byte at +0x20 gates the value at +0x28 (kind == 0x10) ----

pub struct KindAt20Record {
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
    pub value: i32,
}

impl KindAt20Record {
    pub fn value_if_kind_0x10(&self) -> i32 {
        if self.kind == 0x10 {
            return self.value;
        }
        0
    }
    pub fn value_if_kind_0x0d(&self) -> i32 {
        if self.kind == 0x0d {
            return self.value;
        }
        0
    }
    pub fn value_if_kind_2(&self) -> i32 {
        if self.kind == 2 {
            return self.value;
        }
        0
    }
}

// ---- pair inequality: member compare first, then the float ----

pub trait MemberCompare {
    fn member_differs(&mut self, other: &mut Self) -> bool;
}

pub struct PairedFloat<T: MemberCompare> {
    pub value: f32,
    pub member: T,
}

impl<T: MemberCompare> PairedFloat<T> {
    pub fn differs_from(&mut self, other: &mut Self) -> bool {
        if self.member.member_differs(&mut other.member) {
            return true;
        }
        if self.value != other.value {
            return true;
        }
        false
    }
}

// ---- evaluated skill value: table-slot evaluate, transform, round ----

pub fn rounded_evaluated_value(
    kind: i32,
    evaluate: &mut dyn FnMut(i32) -> f32,
    transform: &mut dyn FnMut(i32, f32) -> f64,
    round: &mut dyn FnMut(f64) -> f64,
) -> i32 {
    let value = evaluate(kind);
    let rounded = round(transform(kind, value)) as f32;
    rounded as i32
}

// ---- store an evaluated value through a free-function seam ----

pub fn evaluate_and_store(
    target: i32,
    evaluate: &mut dyn FnMut(i32) -> f32,
    store: &mut dyn FnMut(i32, f32),
) {
    let value = evaluate(target);
    store(target, value);
}

// ---- counted chain walk: stop at the empty tail node ----

pub struct ChainItem;

pub struct ChainNode {
    pub item: Option<ChainItem>,
    pub next: Option<Box<ChainNode>>,
}

pub fn walk_chain(mut node: Option<&mut ChainNode>, call: &mut dyn FnMut(&mut ChainItem)) {
    while let Some(current) = node {
        if current.next.is_none() && current.item.is_none() {
            break;
        }
        if let Some(item) = current.item.as_mut() {
            call(item);
        }
        node = current.next.as_deref_mut();
    }
}

// ---- optional child data written through a writer seam ----

pub trait BlockWriter {
    fn write_block(&mut self, bytes: &[u8], count: u32, tag: i32);
}

pub trait ChildBlock {
    fn write_to(&mut self, writer: &mut dyn BlockWriter);
}

pub struct OptionalChildBlock<T: ChildBlock> {
    pub field_00: u32,
    pub data: Option<T>,
}

impl<T: ChildBlock> OptionalChildBlock<T> {
    pub fn write_presence_and_block(&mut self, writer: &mut dyn BlockWriter) {
        let present = self.data.is_some();
        writer.write_block(&(present as u8).to_le_bytes(), 1, 0);
        if present {
            self.data.as_mut().unwrap().write_to(writer);
        }
    }
}

// ---- entry array reset: first word 0, word at +0x04 = 0xffff ----

pub struct ResetEntry {
    pub first: i32,
    pub second: u16,
}

pub fn reset_entries(entries: &mut [ResetEntry], count: u32) {
    if count == 0 {
        return;
    }
    let mut remaining = count;
    let mut index = 0usize;
    loop {
        entries[index].first = 0;
        entries[index].second = 0xffff;
        index += 1;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}
