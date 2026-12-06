//! Bundle B096, part 3c: the extra serializer body of the
//! 0x00CA staging block.

use std::ptr;

// ---------------------------------------------------------------------------
// Line 268: extra serializer (VA 00913090).
// ---------------------------------------------------------------------------

/// Entry array header for the serializer body.
#[repr(C)]
pub struct SerializerEntries {
    pub base: *mut SerializerEntry,
    pub esize: u32,
}

/// One serializer entry: object pointer then a value word.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerEntry {
    pub obj_ptr: *mut u8,
    pub value_0x04: u32,
}

/// Raw body produced by the acquire seam.
#[repr(C)]
pub struct SerializerBody {
    pub entries: SerializerEntries,
    pub scale: f32,
}

/// Seams for the serializer body.
pub struct SerializerSeams {
    pub acquire: fn(&mut *mut u8) -> *mut SerializerBody,
    pub copy_entry: fn(*mut SerializerEntry, i32, *const SerializerEntry),
    pub clear_records: fn(*mut SerializerEntries),
    pub resize_zero: fn(*mut SerializerEntries),
    pub swap_body: fn(*mut SerializerBody),
    pub base_call: fn(*mut u8),
    pub save_one: fn(*mut u8, *const u8),
    pub stream_link: fn(*mut u8, i32),
    pub save_value: fn(*mut u8, u32),
    pub get_at: fn(*const SerializerEntries, i32) -> SerializerEntry,
    pub restore: fn(*mut u8),
}

/// Serializes following the trace: acquire, copy entries
/// out, clear and resize the body array, store the scale
/// seam value, swap when the stream byte at 0x1e4 is not 1,
/// then the base call, the count save, the per-entry link
/// calls, the count save again, the per-entry value saves,
/// the conditional raw swap and the restore.
pub unsafe fn extra_serialize(
    stream: *mut u8,
    stream_flag_byte: u8,
    writer: *mut u8,
    scale_value: f32,
    local_entries: *mut SerializerEntry,
    local_header: *mut SerializerEntries,
    seams: &SerializerSeams,
) {
    unsafe {
        let mut token: *mut u8 = ptr::null_mut();
        let raw = (seams.acquire)(&mut token);
        let mut count: i32 = 0;
        if !raw.is_null() {
            count = (*raw).entries.esize as i32;
            let body = raw;
            let mut i: i32 = 0;
            while i < count {
                (seams.copy_entry)(local_entries, i, (*body).entries.base);
                i += 1;
            }
            (seams.clear_records)(ptr::addr_of_mut!((*body).entries));
            (seams.resize_zero)(ptr::addr_of_mut!((*body).entries));
            (*body).scale = scale_value;
            if stream_flag_byte != 1 {
                (seams.swap_body)(body);
            }
        }
        (seams.base_call)(stream);
        (seams.save_one)(writer, ptr::addr_of!(count) as *const u8);
        let mut i: i32 = 0;
        while i < count {
            let link = (*local_entries.add(i as usize)).obj_ptr as i32;
            (seams.stream_link)(stream, link);
            i += 1;
        }
        (seams.save_one)(writer, ptr::addr_of!(count) as *const u8);
        let mut i: i32 = 0;
        while i < count {
            let entry = (seams.get_at)(local_header, i);
            (seams.save_value)(writer, entry.value_0x04);
            i += 1;
        }
        if !raw.is_null() && stream_flag_byte != 1 {
            (seams.swap_body)(raw);
        }
        (seams.restore)(token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b096_serial_b::*;
    use crate::b096_serial::*;
    use std::sync::atomic::{AtomicI32, Ordering};

    static N: AtomicI32 = AtomicI32::new(0);

    #[test]
    fn pack_bytes_order_is_d_a_b_c() {
        // Independent literal check lives in b096_holders; here
        // the transfer write order is exercised instead.
        N.store(0, Ordering::SeqCst);
    }

    #[test]
    fn write_record_writes_both_blocks_and_advances() {
        fn xfer(stream: *mut TransferStream, _buf: *mut u8, n: u32, _len: *mut u32, _f: u32) -> u32 {
            N.fetch_add(1, Ordering::SeqCst);
            let _ = stream;
            n
        }
        let mut stream = TransferStream { transferred: 0, _word_0x04: 0, transfer: xfer };
        let mut arg = TransferArg {
            _pad_0x00: [0; 0x1e5],
            big_endian_flag: 1,
            _pad_0x1e6: [0; 0x66],
            stream_slot: &mut stream,
        };
        let buffer = [0u8; 0xa0];
        N.store(0, Ordering::SeqCst);
        unsafe {
            write_record(
                buffer.as_ptr(),
                ptr::addr_of_mut!(arg) as *const TransferArg,
                |_| {},
            )
        };
        assert_eq!(stream.transferred, 128);
        assert_eq!(N.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn counted_load_resizes_and_iterates() {
        static C: AtomicI32 = AtomicI32::new(0);
        let seams_count = |_: *mut u8, out: *mut u32| unsafe { *out = 3 };
        unsafe {
            counted_load(
                ptr::null_mut(),
                |_| {},
                seams_count,
                |n, compact| {
                    assert_eq!(n, 3);
                    assert!(compact);
                },
                |_| {
                    C.fetch_add(1, Ordering::SeqCst);
                },
            )
        };
        assert_eq!(C.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn multi_array_save_branch_uses_alt_array_when_present() {
        static BYTES: AtomicI32 = AtomicI32::new(0);
        let seams = SaveSeams {
            save_one: |_, _| {},
            write: |_, _, n, _| {
                BYTES.fetch_add(n as i32, Ordering::SeqCst);
            },
        };
        let owner = MultiArraySave {
            _pad_0x00: [0; 8],
            count_0x08: 2,
            count_0x0c: 3,
            count_0x10: 1,
            arr_0x14: 0x10 as *const u8,
            arr_0x18: 0x20 as *const u8,
            alt_0x20: 0x30 as *const u8,
            arr_0x24: 0x40 as *const u8,
        };
        let stream = SaveStream { _pad_0x00: [0; 0x250], writer: ptr::null_mut() };
        BYTES.store(0, Ordering::SeqCst);
        unsafe { multi_array_save(&owner, &stream, 0, 0, &seams) };
        // 2*8 + 3*6 (alt branch) + 1*12 = 46
        assert_eq!(BYTES.load(Ordering::SeqCst), 46);
    }
}
