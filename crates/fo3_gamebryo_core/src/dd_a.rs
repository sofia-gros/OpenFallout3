//! DD bundle drafts, core side: file-scope data layouts whose
//! elements are fully determined by the ledger traces — the sky
//! entry table, the console stream/file records, the magic emitter,
//! the telekinesis listener bases, the explosion record, the
//! archive file record, the RTTI list control records, and two
//! interface string constants. Pointer fields are 32-bit address
//! tokens, matching the canon's 32-bit layout; sizes and offsets
//! are asserted at compile time.

/// The rendered-menu burst sound name (file-scope constant).
pub const RENDERED_MENU_BURST_SOUND: &str = "UIPipBoyStatic";

/// The meshes folder name (file-scope constant).
pub const MESHES_FOLDER: &str = "Meshes";

/// One sky table entry: six floats, 24 bytes. The file-scope
/// table holds 31 entries.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct SkyEntryData {
    pub unk00: f32,
    pub unk04: f32,
    pub unk08: f32,
    pub unk0c: f32,
    pub unk10: f32,
    pub unk14: f32,
}

/// The number of entries in the sky table.
pub const SKY_ENTRY_COUNT: usize = 31;

const _: () = assert!(std::mem::size_of::<SkyEntryData>() == 24);

/// The binary stream record: table pointer, stream flags and the
/// read/write function pointers; 0x10 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BinaryStreamLayout {
    pub table: u32,
    pub stream_flags: u32,
    pub read_fn: u32,
    pub write_fn: u32,
}

const _: () = assert!(std::mem::size_of::<BinaryStreamLayout>() == 0x10);

/// The console file record (0x30 bytes): the stream base followed
/// by the buffer bookkeeping in the header's field order.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ConsoleFileLayout {
    pub table: u32,
    pub stream_flags: u32,
    pub read_fn: u32,
    pub write_fn: u32,
    pub buffer_alloc_size: u32,
    pub buffer_read_size: u32,
    pub pos: u32,
    pub total_file_size: u32,
    pub buffer: u32,
    pub file: u32,
    pub mode: u32,
    pub good: u32,
}

const _: () = assert!(std::mem::size_of::<ConsoleFileLayout>() == 0x30);
const _: () = assert!(std::mem::offset_of!(ConsoleFileLayout, buffer) == 0x20);
const _: () = assert!(std::mem::offset_of!(ConsoleFileLayout, file) == 0x24);
const _: () = assert!(std::mem::offset_of!(ConsoleFileLayout, mode) == 0x28);
const _: () = assert!(std::mem::offset_of!(ConsoleFileLayout, good) == 0x2c);

/// The file open modes.
pub const OPEN_MODE_READ_ONLY: u32 = 0;
/// The file open modes.
pub const OPEN_MODE_WRITE_ONLY: u32 = 1;
/// The file open modes.
pub const OPEN_MODE_APPEND_ONLY: u32 = 2;

/// A 16-byte vector as written in the emitter's file.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct EmitterVector {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

const _: () = assert!(std::mem::size_of::<EmitterVector>() == 16);

/// The magic bolt emitter record (0x178 bytes) as written in the
/// canon file: word slots with the named fields at their stated
/// offsets.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitterLayout {
    pub head_slots: [u32; 24],
    pub positions: u32,
    pub unk064: u32,
    pub unk068: u32,
    pub unk06c: u32,
    pub elapsed: f32,
    pub batch: i32,
    pub current: i32,
    pub emitted: i32,
    pub total: i32,
    pub mid_slots: [u32; 41],
    pub count: i32,
    pub unk12c: u32,
    pub range: f32,
    pub unk134: u32,
    pub unk138: u32,
    pub unk13c: u32,
    pub stride: i32,
    pub tail_slots: [u32; 12],
    pub active: u8,
    pub state: u8,
    pub flags: u8,
    pub centered: u8,
}

const _: () = assert!(std::mem::size_of::<EmitterLayout>() == 0x178);
const _: () = assert!(std::mem::offset_of!(EmitterLayout, positions) == 0x60);
const _: () = assert!(std::mem::offset_of!(EmitterLayout, elapsed) == 0x70);
const _: () = assert!(std::mem::offset_of!(EmitterLayout, count) == 0x128);
const _: () = assert!(std::mem::offset_of!(EmitterLayout, active) == 0x174);

/// The telekinesis listener base record: table pointer and one
/// word; 8 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TelekinesisListenerBase {
    pub table: u32,
    pub unk04: i32,
}

const _: () = assert!(std::mem::size_of::<TelekinesisListenerBase>() == 8);

/// The telekinesis listener secondary base record: a lone table
/// pointer; the derived record places this subobject at +8.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TelekinesisListenerSecondary {
    pub table: u32,
}

const _: () = assert!(std::mem::size_of::<TelekinesisListenerSecondary>() == 4);

/// The offset of the secondary base subobject in the derived
/// telekinesis listener.
pub const TELEKINESIS_SECONDARY_OFFSET: usize = 8;

/// The explosion record: 36 word fields in declaration order and
/// the object pointer at +0x90; 0x94 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplosionLayout {
    pub words: [i32; 36],
    pub unk90: u32,
}

const _: () = assert!(std::mem::size_of::<ExplosionLayout>() == 0x94);
const _: () = assert!(std::mem::offset_of!(ExplosionLayout, unk90) == 0x90);

/// The archive file record (0x158 bytes): the console file base
/// (0x30) followed by the archive fields at their stated offsets,
/// including the 260-byte file name at +0x44.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchiveFileLayout {
    pub base: ConsoleFileLayout,
    pub is_open: u8,
    pub endian_swap: u8,
    pub pad32: [u8; 2],
    pub file_buffer: u32,
    pub buffer_size: i32,
    pub file_size: u32,
    pub file_position: u32,
    pub file_name: [u8; 260],
    pub result: i32,
    pub buffer_position: u32,
    pub buffer_size2: u32,
    pub value_id: u32,
}

const _: () = assert!(std::mem::size_of::<ArchiveFileLayout>() == 0x158);
const _: () = assert!(std::mem::offset_of!(ArchiveFileLayout, is_open) == 0x30);
const _: () = assert!(std::mem::offset_of!(ArchiveFileLayout, file_buffer) == 0x34);
const _: () = assert!(std::mem::offset_of!(ArchiveFileLayout, file_name) == 0x44);
const _: () = assert!(std::mem::offset_of!(ArchiveFileLayout, result) == 0x148);
const _: () = assert!(std::mem::offset_of!(ArchiveFileLayout, value_id) == 0x154);

/// The derived archive record sizes stated in the canon header.
pub const ARCHIVE_FILE_SIZE: usize = 0x160;
/// The derived archive record sizes stated in the canon header.
pub const COMPRESSED_ARCHIVE_FILE_SIZE: usize = 0x178;
/// The offset of the second base subobject in the archive stream
/// record.
pub const ARCHIVE_STREAM_SECOND_BASE_OFFSET: usize = 0x158;

/// The RTTI record: name and base pointers; 8 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RttiLayout {
    pub name: u32,
    pub base: u32,
}

const _: () = assert!(std::mem::size_of::<RttiLayout>() == 8);

/// The list control record: table pointer, 0x2c bytes of padding
/// and the next pointer at +0x30.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListControlLayout {
    pub table: u32,
    pub pad: [u8; 0x2c],
    pub next: u32,
}

const _: () = assert!(std::mem::size_of::<ListControlLayout>() == 0x34);
const _: () = assert!(std::mem::offset_of!(ListControlLayout, next) == 0x30);

/// The list host record: 0x0c bytes of padding and the first node
/// pointer at +0x0c.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ListHostLayout {
    pub pad: [u8; 0x0c],
    pub first_node: u32,
}

const _: () = assert!(std::mem::size_of::<ListHostLayout>() == 0x10);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_present() {
        assert_eq!(RENDERED_MENU_BURST_SOUND, "UIPipBoyStatic");
        assert_eq!(MESHES_FOLDER, "Meshes");
        assert_eq!(SKY_ENTRY_COUNT, 31);
    }
}
