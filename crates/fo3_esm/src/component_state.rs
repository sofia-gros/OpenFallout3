//! Small component state rows: the saved-size flag test, the
//! zero-initialised holders, the cast float copy, the vector
//! scaling and float clamping, the sentinel and indexed
//! lookups, the shared-flags tests, the stored-value getters,
//! the reference holder replacement, the keyed virtual set,
//! the range width, the byte setter, the stream identifier
//! load, the short-key map helpers, the item update walk, the
//! first-present scan, and the paired-dword test.
//!
//! Casts appear as optional views, as in the other w01 modules:
//! each carries exactly the result the original branches on.
//! Virtual slots and host collaborators appear as traits: the
//! call is declared and made, not re-implemented.

/// The size a saved value occupies under the given flags: when
/// flag 2 is set the size is 4, otherwise it is 0.
pub fn saved_value_size(flags: u32) -> u32 {
    let mut result = 0;
    if flags & 2 != 0 {
        result = 4;
    }
    result
}

/// A holder whose dword at +0x04 starts at zero (its
/// constructor also installs its type's virtual table, which
/// the ownership model carries as the type itself).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ZeroedDwordHolder {
    /// The dword at +0x04.
    pub value: u32,
}

impl ZeroedDwordHolder {
    /// Construct the holder: the dword at +0x04 is zero.
    pub fn new() -> Self {
        ZeroedDwordHolder { value: 0 }
    }
}

/// A holder of one float at +0x04.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloatHolder {
    /// The float at +0x04.
    pub value: f32,
}

impl FloatHolder {
    /// Reset the held float: the float at +0x04 becomes 0.0.
    pub fn reset_value(&mut self) {
        self.value = 0.0;
    }
}

/// A component holding one float at +0x04, copied through a
/// cast.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CastFloatComponent {
    /// The float at +0x04.
    pub value: f32,
}

impl CastFloatComponent {
    /// Copy from a cast source: a failed cast does nothing; on
    /// success the float at the source +0x04 is copied.
    pub fn copy_value_from(&mut self, source: Option<&CastFloatComponent>) {
        if let Some(source) = source {
            self.value = source.value;
        }
    }
}

/// A holder whose float at +0x04 starts at 0.0 (its constructor
/// also installs its type's virtual table, which the ownership
/// model carries as the type itself).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZeroedFloatHolder {
    /// The float at +0x04.
    pub value: f32,
}

impl ZeroedFloatHolder {
    /// Construct the holder: the float at +0x04 is 0.0.
    pub fn new() -> Self {
        ZeroedFloatHolder { value: 0.0 }
    }
}

/// A three-float vector: the floats at +0x00, +0x04 and +0x08.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vector3 {
    /// The float at +0x00.
    pub x: f32,
    /// The float at +0x04.
    pub y: f32,
    /// The float at +0x08.
    pub z: f32,
}

impl Vector3 {
    /// Scale the vector by the reciprocal of the given scale:
    /// the reciprocal is computed once, then each component is
    /// multiplied by it in x, y, z order. Returns this vector.
    pub fn divide_by_scale(&mut self, scale: f32) -> &mut Self {
        let reciprocal = 1.0 / scale;
        self.x *= reciprocal;
        self.y *= reciprocal;
        self.z *= reciprocal;
        self
    }
}

/// A float stored at +0x1c, clamped below at zero when set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClampedFloat {
    /// The float at +0x1c.
    pub value: f32,
}

impl ClampedFloat {
    /// Set the value: the supplied float is stored, and when
    /// it is below 0.0, 0.0 is stored instead.
    pub fn set_value(&mut self, supplied: f32) {
        self.value = supplied;
        if supplied < 0.0 {
            self.value = 0.0;
        }
    }
}

/// A float at +0x00 whose unset state is the largest negative
/// finite float.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SentinelFloat {
    /// The float at +0x00.
    pub value: f32,
}

impl SentinelFloat {
    /// Whether the value is set: it differs from the unset
    /// sentinel -3.4028234663852886e38 (compared as a double,
    /// the way the original compares it).
    pub fn is_set(&self) -> bool {
        (self.value as f64) != -3.4028234663852886e38_f64
    }
}

/// A holder of a dword array beginning at +0xe0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexedDwords {
    /// The dwords of the array at +0xe0, in order.
    pub values: Vec<i32>,
}

impl IndexedDwords {
    /// Read one entry: index 0x14 is replaced by 1 and index
    /// 0x15 by 4 before the read; any other index is used as
    /// given. The entry is read unconditionally.
    pub fn value_at(&self, index: i32) -> i32 {
        let mapped = match index {
            0x14 => 1,
            0x15 => 4,
            _ => index,
        };
        self.values[mapped as usize]
    }
}

/// The shared flags source the flag tests read: each call
/// returns the source's current flag bits.
pub trait FlagSource {
    /// Read the flag bits (the source call itself).
    fn flag_bits(&mut self) -> u32;
}

/// The first flag test: the result is true exactly when a
/// first read has bit 0x400 set and a second read — made only
/// when the first passes — has bit 0x800 clear.
pub fn flag_400_set_and_800_clear(source: &mut dyn FlagSource) -> bool {
    if source.flag_bits() & 0x400 != 0 && source.flag_bits() & 0x800 == 0 {
        return true;
    }
    false
}

/// The second flag test: the result is true exactly when the
/// flag bits read has any of its low four bits set.
pub fn any_low_flag_set(source: &mut dyn FlagSource) -> bool {
    (source.flag_bits() & 0xF) != 0
}

/// A holder of one signed dword at +0x04.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredDword {
    /// The dword at +0x04.
    pub value: i32,
}

impl StoredDword {
    /// Read the stored dword. The argument the original takes
    /// is never read, so it is not carried here.
    pub fn stored_value(&self) -> i32 {
        self.value
    }
}

/// The constant lookup that always reports "not found": the
/// result is -1 whatever the argument (which is never read).
pub fn not_found_result() -> i8 {
    -1
}

/// An object held by reference count: its count is at +0x04
/// and a name token at +0x08. Decrementing and incrementing
/// are the atomic operations the original performs, and the
/// destroy call goes through the object's virtual slot.
pub trait RefCountedObject {
    /// The name token at +0x08.
    fn name_token(&self) -> u32;
    /// Decrement the reference count at +0x04; returns the new
    /// count.
    fn decrement_ref_count(&mut self) -> i32;
    /// Increment the reference count at +0x04.
    fn increment_ref_count(&mut self);
    /// Destroy the object (the virtual slot call itself).
    fn destroy_through_virtual_slot(&mut self);
}

/// The singleton the holder notifies before releasing a held
/// object: the call carries the object's name token and the
/// value 1.
pub trait RemovalNotifier {
    /// Notify the removal of the named object (the singleton
    /// call itself).
    fn notify_removed(&mut self, name_token: u32, flag: u32);
}

/// A holder of one reference-counted object at +0x04.
#[derive(Clone, Debug, Default)]
pub struct RefObjectHolder<T: RefCountedObject> {
    /// The held object at +0x04, when one is held.
    pub object: Option<T>,
}

impl<T: RefCountedObject> RefObjectHolder<T> {
    /// Replace the held object: when one is held, the notifier
    /// is called with its name token and 1 when notify is set,
    /// then its reference count is decremented and, when the
    /// decrement reaches zero, it is destroyed through its
    /// virtual slot. The new object is then stored, and when
    /// one is given its reference count is incremented.
    pub fn replace_object(
        &mut self,
        new_object: Option<T>,
        notify: bool,
        notifier: &mut dyn RemovalNotifier,
    ) {
        if let Some(object) = &mut self.object {
            if notify {
                notifier.notify_removed(object.name_token(), 1);
            }
            if object.decrement_ref_count() == 0 {
                object.destroy_through_virtual_slot();
            }
        }
        self.object = new_object;
        if let Some(object) = &mut self.object {
            object.increment_ref_count();
        }
    }
}

/// A keyed component: the key is the dword at +0x04, and its
/// set-value operation goes through the object's virtual slot
/// at +0x04.
pub trait KeyedValueSetter {
    /// Set a value through the virtual slot (the call itself):
    /// the arguments are the index and the value.
    fn set_value_through_virtual_slot(&mut self, index: u32, value: u32);

    /// The key the component matches against (the dword at
    /// +0x04).
    fn key(&self) -> u32;

    /// Set a value when the key matches: on a match the
    /// virtual slot is called with index 0 and the value, and
    /// the result is true; on a mismatch nothing is called and
    /// the result is false.
    fn set_value_if_key_matches(&mut self, match_key: u32, value: u32) -> bool {
        if self.key() == match_key {
            self.set_value_through_virtual_slot(0, value);
            return true;
        }
        false
    }
}

/// A value range: its lower bound is the float at +0x2c and
/// its upper bound the float at +0x30.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValueRange {
    /// The float at +0x2c.
    pub lower: f32,
    /// The float at +0x30.
    pub upper: f32,
}

/// The width of a range: a missing range has width 0.0;
/// otherwise the width is the upper bound minus the lower
/// bound.
pub fn range_width(range: Option<&ValueRange>) -> f32 {
    let Some(range) = range else {
        return 0.0;
    };
    range.upper - range.lower
}

/// A holder whose settable byte sits at +0xcc.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FarByteHolder {
    /// The byte at +0xcc.
    pub value: u8,
}

impl FarByteHolder {
    /// Set the byte: the argument byte is stored at +0xcc.
    pub fn set_value(&mut self, value: u8) {
        self.value = value;
    }
}

/// The global stream the identifier load reads from: it reads
/// bytes into a caller value, and loads an object for an
/// identifier.
pub trait GlobalIdStream {
    /// Read a 2-byte identifier from the stream.
    fn read_identifier(&mut self) -> u16;
    /// Load the object for the identifier into the target (the
    /// stream call itself).
    fn load_object_for_identifier(&mut self, target: &mut [u8], identifier: u16);
}

/// Load an object through the global stream: a 2-byte
/// identifier is read, and when it is non-zero the object for
/// it is loaded into the target.
pub fn load_object_by_stream_identifier(target: &mut [u8], stream: &mut dyn GlobalIdStream) {
    let identifier = stream.read_identifier();
    if identifier != 0 {
        stream.load_object_for_identifier(target, identifier);
    }
}

/// A short-key map header: its hash size is the dword at
/// +0x04.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShortKeyMap {
    /// The dword at +0x04.
    pub hash_size: u32,
}

impl ShortKeyMap {
    /// The bucket for a key: the key modulo the hash size.
    pub fn bucket_for_key(&self, key: u16) -> u32 {
        (key as u32) % self.hash_size
    }
}

/// A kind/value entry: the kind is the short at +0x04 and the
/// value the dword at +0x08.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KindValueEntry {
    /// The short at +0x04.
    pub kind: i16,
    /// The dword at +0x08.
    pub value: i32,
}

/// Set an entry's kind and value: the kind is stored at +0x04
/// and the value at +0x08, in that order.
pub fn set_entry_kind_and_value(entry: &mut KindValueEntry, kind: i16, value: i32) {
    entry.kind = kind;
    entry.value = value;
}

/// An item the update walk drives: its update goes through
/// the item's virtual slot.
pub trait UpdatableItem {
    /// Update the item (the virtual slot call itself): the
    /// arguments are the time and the flag, always false here.
    fn update_through_virtual_slot(&mut self, time: f32, flag: bool);
}

/// A holder of an item array: the array is at +0x44 and its
/// count the dword at +0x4c.
#[derive(Default)]
pub struct ItemArrayHolder {
    /// The items of the array at +0x44, in order.
    pub items: Vec<Box<dyn UpdatableItem>>,
}

impl ItemArrayHolder {
    /// Update every item in order: each item's virtual update
    /// slot is called with the time and false.
    pub fn update_all_items(&mut self, time: f32) {
        for index in 0..self.items.len() {
            self.items[index].update_through_virtual_slot(time, false);
        }
    }
}

/// A holder scanned for its first present item: the gate byte
/// is at +0x68, the item array at +0x38, its count the
/// unsigned short at +0x3e, and each item carries a value at
/// +0x60.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FirstPresentScan {
    /// The byte at +0x68.
    pub gate_open: bool,
    /// The items of the array at +0x38, in order; a missing
    /// item is an empty slot. The scan's count is the number
    /// of slots.
    pub items: Vec<Option<i32>>,
}

impl FirstPresentScan {
    /// Scan for the first present item: when the gate byte is
    /// clear the result is 0; otherwise the first present
    /// item's value at +0x60 is returned, and when no item is
    /// present the result is 0.
    pub fn first_present_value(&self) -> i32 {
        if self.gate_open {
            for item in &self.items {
                if let Some(value) = item {
                    return *value;
                }
            }
        }
        0
    }
}

/// A holder of two dwords: one at +0x104 and one at +0x108.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PairedDwords {
    /// The dword at +0x104.
    pub first: u32,
    /// The dword at +0x108.
    pub second: u32,
}

impl PairedDwords {
    /// Whether either dword is set: when both are zero the
    /// intermediate result is 1 and the answer is its
    /// negation, so the answer is true exactly when at least
    /// one dword is non-zero.
    pub fn either_is_set(&self) -> bool {
        let both_zero = self.second == 0 && self.first == 0;
        !both_zero
    }
}
