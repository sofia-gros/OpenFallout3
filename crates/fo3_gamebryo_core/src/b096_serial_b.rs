//! Bundle B096, part 3b: stream read bodies and the extra
//! serializer of the 0x00CA staging block.

use std::ptr;

// ---------------------------------------------------------------------------
// Line 320: stream read of a field block (VA 0092ca80).
// ---------------------------------------------------------------------------

/// Read-stream seam: `read` returns the transferred count and
/// writes the actual size through the size pointer.
pub struct ReadStream {
    pub position: u32,
    pub read: fn(*mut ReadStream, *mut u8, u32, *mut u32, u32) -> u32,
}

/// Context whose stream pointer sits at offset 0x250.
#[repr(C)]
pub struct ReadContext {
    pub _pad_0x00: [u8; 0x250],
    pub stream: *mut ReadStream,
}

/// Field block read by line 320.
#[repr(C)]
pub struct ReadBlock {
    pub _pad_0x00: [u8; 0x08],
    pub link_0x08: u8,
    pub _pad_0x09: [u8; 0x03],
    pub items_0x0c: *mut u8,
    pub _pad_0x10: [u8; 0x04],
    pub count_0x14: u32,
    pub values_0x20: *mut u32,
    pub _pad_0x24: [u8; 0x08],
    pub f_0x2c: u32,
    pub f_0x30: u32,
    pub f_0x34: u32,
    pub f_0x38: u32,
    pub f_0x3c: u32,
}

/// Reads, in trace order: base call, object link write, the
/// five scalar fields at 0x2c..0x3c, the count (into a local
/// that started as the 0x14 count), each value element, then
/// the per-item virtual-0x0c calls.
pub unsafe fn read_block(
    this: *mut ReadBlock,
    context: *mut ReadContext,
    base_call: fn(*mut u8),
    write_link: fn(*mut u8, *mut u8),
    item_call: fn(*mut u8, *mut u8),
) {
    unsafe {
        base_call(context as *mut u8);
        let mut count = (*this).count_0x14;
        write_link(context as *mut u8, ptr::addr_of_mut!((*this).link_0x08));
        let size: u32 = 4;
        let fields: [*mut u8; 5] = [
            ptr::addr_of_mut!((*this).f_0x2c) as *mut u8,
            ptr::addr_of_mut!((*this).f_0x30) as *mut u8,
            ptr::addr_of_mut!((*this).f_0x34) as *mut u8,
            ptr::addr_of_mut!((*this).f_0x38) as *mut u8,
            ptr::addr_of_mut!((*this).f_0x3c) as *mut u8,
        ];
        for field in fields {
            let stream = (*context).stream;
            let mut temp = size;
            (*stream).position += ((*stream).read)(stream, field, size, &mut temp, 1);
        }
        {
            let stream = (*context).stream;
            let mut temp = size;
            (*stream).position += ((*stream).read)(
                stream,
                ptr::addr_of_mut!(count) as *mut u8,
                size,
                &mut temp,
                1,
            );
        }
        let mut i: u32 = 0;
        while i < count {
            let mut value = *(*this).values_0x20.add(i as usize);
            let stream = (*context).stream;
            let mut temp = size;
            (*stream).position += ((*stream).read)(
                stream,
                ptr::addr_of_mut!(value) as *mut u8,
                size,
                &mut temp,
                1,
            );
            i += 1;
        }
        let mut i: u32 = 0;
        while i < count {
            let item = *(*this).items_0x0c.add((i as usize) * 8) as *mut u8;
            item_call(item, context as *mut u8);
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Line 326: ragdoll template stream read (VA 0092d670).
// ---------------------------------------------------------------------------

/// Name string holder seam target.
#[repr(C)]
pub struct NameHolder {
    pub words: [u32; 4],
}

/// Ragdoll template data read by line 326.
#[repr(C)]
pub struct RagdollData {
    pub _pad_0x00: [u8; 0x2c],
    pub f_0x2c: u32,
    pub f_0x30: u32,
    pub f_0x34: u32,
    pub f_0x38: u32,
    pub f_0x3c: u32,
    pub name: NameHolder,
    pub array1: *mut u8,
    pub array2: *mut u32,
}

/// Reads the group, the name, the five scalar fields, the
/// count, sizes both arrays, then reads each element type
/// into the second array, and finishes with the cinfo call.
pub unsafe fn ragdoll_read(
    this: *mut RagdollData,
    stream: *mut u8,
    read_group: fn(*mut u8, *mut u8),
    read_name: fn(*mut u8, *mut NameHolder),
    stream_read: fn(*mut u8, *mut u8),
    set_size: fn(*mut u8, u32),
    read_cinfo: fn(*mut RagdollData, u32, *mut u8),
) {
    unsafe {
        read_group(this as *mut u8, stream);
        read_name(stream, ptr::addr_of_mut!((*this).name));
        stream_read(stream, ptr::addr_of_mut!((*this).f_0x2c) as *mut u8);
        stream_read(stream, ptr::addr_of_mut!((*this).f_0x30) as *mut u8);
        stream_read(stream, ptr::addr_of_mut!((*this).f_0x34) as *mut u8);
        stream_read(stream, ptr::addr_of_mut!((*this).f_0x38) as *mut u8);
        stream_read(stream, ptr::addr_of_mut!((*this).f_0x3c) as *mut u8);
        let mut count: u32 = 0;
        stream_read(stream, ptr::addr_of_mut!(count) as *mut u8);
        set_size((*this).array1, count);
        set_size((*this).array2 as *mut u8, count);
        let mut i: u32 = 0;
        while i < count {
            let mut ty: u32 = 0;
            stream_read(stream, ptr::addr_of_mut!(ty) as *mut u8);
            *(*this).array2.add(i as usize) = ty;
            i += 1;
        }
        read_cinfo(this, count, stream);
    }
}

// ---------------------------------------------------------------------------
// Line 331: counted object load (VA 0092dc90).
// ---------------------------------------------------------------------------

/// Loads the count, resizes the array with compact=true, then
/// runs the per-element stream call `count` times.
pub unsafe fn counted_load(
    stream: *mut u8,
    base_call: fn(*mut u8),
    load_count: fn(*mut u8, *mut u32),
    resize: fn(u32, bool),
    element_call: fn(*mut u8),
) {
    {
        base_call(stream);
        let mut count: u32 = 0;
        load_count(stream, &mut count);
        resize(count, true);
        let mut i: u32 = 0;
        while i < count {
            element_call(stream);
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Lines 337 / 339: two-block record read and write (VA 00930e00 / 009313e0).
// ---------------------------------------------------------------------------

/// Stream whose position word is advanced by its write/read
/// entry at offset 0x08.
#[repr(C)]
pub struct TransferStream {
    pub transferred: u32,
    pub _word_0x04: u32,
    pub transfer: fn(*mut TransferStream, *mut u8, u32, *mut u32, u32) -> u32,
}

/// Argument carrying the stream pointer at 0x24c and the
/// byte-order flag at 0x1e5.
#[repr(C)]
pub struct TransferArg {
    pub _pad_0x00: [u8; 0x1e5],
    pub big_endian_flag: u8,
    pub _pad_0x1e6: [u8; 0x66],
    pub stream_slot: *mut TransferStream,
}

/// One 0x40-byte record block: the swapped words sit at
/// 0x30..0x3c.
#[repr(C)]
pub struct RecordBlock {
    pub words: [u32; 16],
}

fn swap_record_tail(block: *mut RecordBlock) {
    unsafe {
        (*block).words[0x0c] = (*block).words[0x0c].swap_bytes();
        (*block).words[0x0d] = (*block).words[0x0d].swap_bytes();
        (*block).words[0x0e] = (*block).words[0x0e].swap_bytes();
        (*block).words[0x0f] = (*block).words[0x0f].swap_bytes();
    }
}

/// Line 337: reads the blocks at +0x20 and +0x60 (0x40 bytes
/// each), then — when the flag byte is not 1 — byte-swaps the
/// four tail words of each block and runs the block swap seam
/// on each, first block fully before the second.
pub unsafe fn read_record(
    owner: *mut u8,
    arg: *const TransferArg,
    base_call: fn(*mut u8),
    swap_blocks: fn(*mut u32),
) {
    unsafe {
        base_call(arg as *mut u8);
        let io = (*arg).stream_slot;
        let b = owner.add(0x20) as *mut RecordBlock;
        let mut len: u32 = 0x40;
        (*io).transferred += ((*io).transfer)(io, b as *mut u8, 0x40, &mut len, 0);
        let io = (*arg).stream_slot;
        let q = owner.add(0x60) as *mut RecordBlock;
        let mut len: u32 = 0x40;
        (*io).transferred += ((*io).transfer)(io, q as *mut u8, 0x40, &mut len, 0);
        if (*arg).big_endian_flag != 1 {
            swap_record_tail(b);
            swap_blocks(ptr::addr_of_mut!((*b).words) as *mut u32);
            swap_record_tail(q);
            swap_blocks(ptr::addr_of_mut!((*q).words) as *mut u32);
        }
    }
}

/// Line 339: writes the blocks at +0x20 and +0x60, 64 bytes
/// each, with a fresh length word of 64 for each write.
pub unsafe fn write_record(
    buffer: *const u8,
    source: *const TransferArg,
    base_call: fn(*mut u8),
) {
    unsafe {
        base_call(source as *mut u8);
        let stream = (*source).stream_slot;
        let mut length: u32 = 64;
        (*stream).transferred +=
            ((*stream).transfer)(stream, buffer.add(0x20) as *mut u8, 64, &mut length, 1);
        let stream = (*source).stream_slot;
        let mut length: u32 = 64;
        (*stream).transferred +=
            ((*stream).transfer)(stream, buffer.add(0x60) as *mut u8, 64, &mut length, 1);
    }
}

// ---------------------------------------------------------------------------
// Line 343: data-from-stream load (VA 0094f620).
// ---------------------------------------------------------------------------

/// Loaded data: value word at 0x08, vector at 0x10.
#[repr(C)]
pub struct StreamData {
    pub _pad_0x00: [u8; 0x08],
    pub value_0x08: u32,
    pub _pad_0x0c: [u8; 0x04],
    pub vector_0x10: [u8; 16],
}

/// Runs the base stream call; when the data pointer produced
/// by the seam is non-null, loads the value word, reads the
/// 16-byte vector with a size word of 4, then runs the stream
/// element call.
pub unsafe fn read_data_from_stream(
    stream: *mut u8,
    binary: *mut u8,
    get_data: fn(*mut u8) -> *mut StreamData,
    base_call: fn(*mut u8),
    load_one: fn(*mut u8, *mut u8),
    binary_read: fn(*mut u8, *mut u8, u32, *mut u32, u32),
    element_call: fn(*mut u8),
) {
    unsafe {
        let data = get_data(stream);
        base_call(stream);
        if !data.is_null() {
            load_one(binary, ptr::addr_of_mut!((*data).value_0x08) as *mut u8);
            let mut size2: u32 = 4;
            binary_read(
                binary,
                ptr::addr_of_mut!((*data).vector_0x10) as *mut u8,
                16,
                &mut size2,
                1,
            );
            element_call(stream);
        }
    }
}

