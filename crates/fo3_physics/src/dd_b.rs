//! DD bundle drafts, physics side: file-scope data layouts whose
//! elements are fully determined by the ledger traces — the AABB
//! sort item, the stiff-spring data object, the QsTransform
//! matrix, the native type property entries, the ragdoll pose
//! records, the entity-callback array/record layouts, the three
//! constraint motor records, the physics command records, the
//! extracted base-type float table, and the animation sentinel
//! constant. Pointer fields are 32-bit address tokens; sizes and
//! offsets are asserted at compile time.

/// The animation range sentinel (the double constant used as the
/// wrapped-end fallback).
pub const ANIMATION_NEG_ONE: f64 = -3.402820018375656e+38;

/// The AABB-util sort item: an 8-byte key/filter-value pair.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct AabbSortItem {
    pub key: u32,
    pub filter_value: i32,
}

const _: () = assert!(std::mem::size_of::<AabbSortItem>() == 8);

/// The sort item comparator: by key.
pub fn aabb_sort_item_less(a: &AabbSortItem, b: &AabbSortItem) -> bool {
    a.key < b.key
}

/// The stiff-spring data object: 0x44 bytes of padding and the
/// tested float at +0x44.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StiffSpringData {
    pub pad: [u8; 0x44],
    pub f44: f32,
}

const _: () = assert!(std::mem::size_of::<StiffSpringData>() == 0x48);
const _: () = assert!(std::mem::offset_of!(StiffSpringData, f44) == 0x44);

/// The stiff-spring atom stride and data offset constants.
pub const STIFF_SPRING_ATOM_STRIDE: usize = 0x38;
/// The stiff-spring atom stride and data offset constants.
pub const STIFF_SPRING_ATOM_OFFSET: usize = 0x10;
/// The stiff-spring solver-result count.
pub const STIFF_SPRING_SOLVER_RESULTS: i32 = 8;

/// The QsTransform matrix record: twelve floats, 48 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct QsMatrix {
    pub values: [f32; 12],
}

const _: () = assert!(std::mem::size_of::<QsMatrix>() == 48);

/// One native type property entry (stride 12): type, name
/// pointer, element count and flags.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct NativeTypeProperty {
    pub type_: i32,
    pub name: u32,
    pub element_count: i16,
    pub flags: u16,
}

const _: () = assert!(std::mem::size_of::<NativeTypeProperty>() == 12);

/// One type-name entry (stride 12): name, display name and size.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TypeNameEntry {
    pub name: u32,
    pub display_name: u32,
    pub size: i32,
}

const _: () = assert!(std::mem::size_of::<TypeNameEntry>() == 12);

/// The ragdoll pose owner record.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RagdollPoseOwner {
    pub data: u32,
    pub count: i32,
    pub capacity: i32,
    pub unk0c: i32,
    pub sub: RagdollSubObject,
}

/// The ragdoll pose sub-object.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RagdollSubObject {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: i32,
    pub unk10: u32,
}

const _: () = assert!(std::mem::size_of::<RagdollPoseOwner>() == 0x24);

/// One 32-byte pose record (16-byte aligned): seven words with
/// the float at +0x14.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RagdollPose {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: i32,
    pub unk10: i32,
    pub unk14: f32,
    pub unk18: i32,
    pub unk1c: i32,
}

const _: () = assert!(std::mem::size_of::<RagdollPose>() == 0x20);

/// The 24-byte pose copy record.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct RagdollPoseCopy {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: i32,
    pub f: f32,
}

const _: () = assert!(std::mem::size_of::<RagdollPoseCopy>() == 24);

/// The small array header: data pointer, element count and
/// capacity state.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SmallArrayHeader {
    pub data: u32,
    pub count: u16,
    pub capacity_state: u16,
}

const _: () = assert!(std::mem::size_of::<SmallArrayHeader>() == 8);

/// The int-sized array header: data pointer, size and capacity.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct IntArrayHeader {
    pub data: u32,
    pub size: i32,
    pub capacity: i32,
}

const _: () = assert!(std::mem::size_of::<IntArrayHeader>() == 12);

/// The listener list header: two words, the listener array and
/// the item count.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ListenerListHeader {
    pub unk00: i32,
    pub unk04: i32,
    pub listeners: u32,
    pub item_count: u16,
    pub pad: u16,
}

const _: () = assert!(std::mem::size_of::<ListenerListHeader>() == 16);

/// A monitor-stream timer record: command name and two tick
/// words.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TimerRecord {
    pub command: u32,
    pub time0: u32,
    pub time1: u32,
}

const _: () = assert!(std::mem::size_of::<TimerRecord>() == 12);

/// The monitor stream header: a word, the end pointer, a word
/// and the capacity-end pointer.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct StreamHeader {
    pub unk00: i32,
    pub end: u32,
    pub unk08: i32,
    pub capacity_end: u32,
}

const _: () = assert!(std::mem::size_of::<StreamHeader>() == 16);

/// A profiler record: name pointer and tick.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ProfRecordLayout {
    pub name: u32,
    pub tick: u32,
    pub unk08: u32,
}

const _: () = assert!(std::mem::size_of::<ProfRecordLayout>() == 12);

/// The profiler buffer header.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ProfBufferHeader {
    pub unk00: u32,
    pub cur: u32,
    pub unk08: u32,
    pub record_end: u32,
}

const _: () = assert!(std::mem::size_of::<ProfBufferHeader>() == 16);

/// The position constraint motor record (0x24 bytes) with its
/// stated field offsets.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PositionMotor {
    pub table: u32,
    pub mem_size_and_flags: u16,
    pub reference_count: i16,
    pub motor_type: u8,
    pub reserved09: u8,
    pub reserved0a: u8,
    pub reserved0b: u8,
    pub min_force: f32,
    pub max_force: f32,
    pub tau: f32,
    pub motor_damping: f32,
    pub proportional_recovery_velocity: f32,
    pub constant_recovery_velocity: f32,
}

const _: () = assert!(std::mem::size_of::<PositionMotor>() == 0x24);
const _: () = assert!(std::mem::offset_of!(PositionMotor, motor_type) == 0x08);
const _: () = assert!(std::mem::offset_of!(PositionMotor, min_force) == 0x0c);
const _: () = assert!(std::mem::offset_of!(PositionMotor, constant_recovery_velocity) == 0x20);

/// The spring-damper motor record: the motor header (table,
/// referenced-object words, type byte and three spare bytes), the
/// limited-force pair and the spring pair; 28 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SpringDamperMotor {
    pub table: u32,
    pub mem_size_and_flags: u16,
    pub reference_count: i16,
    pub type_: u8,
    pub unk09: u8,
    pub unk0a: u8,
    pub unk0b: u8,
    pub min_force: f32,
    pub max_force: f32,
    pub spring_constant: f32,
    pub spring_damping: f32,
}

const _: () = assert!(std::mem::size_of::<SpringDamperMotor>() == 28);
const _: () = assert!(std::mem::offset_of!(SpringDamperMotor, type_) == 0x08);

/// The velocity constraint motor record (0x20 bytes): header,
/// limited-force pair, then tau, velocity target and the
/// use-target byte with its padding.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VelocityMotor {
    pub table: u32,
    pub mem_size_and_flags: u16,
    pub reference_count: u16,
    pub type_: i8,
    pub pad9: [u8; 3],
    pub min_force: f32,
    pub max_force: f32,
    pub tau: f32,
    pub velocity_target: f32,
    pub use_velocity_target: u8,
    pub pad1d: [u8; 3],
}

const _: () = assert!(std::mem::size_of::<VelocityMotor>() == 0x20);
const _: () = assert!(std::mem::offset_of!(VelocityMotor, type_) == 0x08);
const _: () = assert!(std::mem::offset_of!(VelocityMotor, use_velocity_target) == 0x1c);

/// One physics command record (16 bytes): tag byte, object
/// pointer and two words.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CommandRecord {
    pub tag: u8,
    pub pad: [u8; 3],
    pub object: u32,
    pub y: i32,
    pub unk0c: i32,
}

const _: () = assert!(std::mem::size_of::<CommandRecord>() == 16);

/// The command object: twelve words and the flags pointer at
/// +0x30.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CommandObject {
    pub words: [i32; 12],
    pub state: u32,
}

const _: () = assert!(std::mem::size_of::<CommandObject>() == 0x34);
const _: () = assert!(std::mem::offset_of!(CommandObject, state) == 0x30);

/// The command flags record: four words, a short at +0x10 and
/// the flag byte at +0x12.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CommandFlags {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: i32,
    pub unk10: i16,
    pub flags12: u8,
    pub pad: u8,
}

const _: () = assert!(std::mem::size_of::<CommandFlags>() == 0x14);

include!("dd_table.inc");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_ends() {
        assert_eq!(BASE_TYPE_TABLE.len(), 256);
        assert_eq!(BASE_TYPE_TABLE[0], 0.0);
        assert_eq!(BASE_TYPE_TABLE[255], 1000002.0);
        assert_eq!(BASE_TYPE_TABLE[1].to_bits(), 0x3c23d70a);
    }

    #[test]
    fn sort_less() {
        let a = AabbSortItem { key: 1, filter_value: 0 };
        let b = AabbSortItem { key: 2, filter_value: 0 };
        assert!(aabb_sort_item_less(&a, &b));
    }
}
