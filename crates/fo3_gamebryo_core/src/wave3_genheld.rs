//! Wave-3 GEN-HELD rows whose canon bodies were recovered or element-
//! confirmed in this wave.

/// Returns the address of the int field at offset 0x74.
pub unsafe fn field_address_74(owner: *mut u8) -> *mut i32 {
    owner.add(0x74) as *mut i32
}

/// Returns the pointer stored at offset 0x80.
pub unsafe fn pointer_at_80(owner: *const u8) -> *mut u8 {
    *(owner.add(0x80) as *const *mut u8)
}

/// Returns the value field at offset 0x14 of the CPU object layout (five
/// 4-byte fields precede it).
pub unsafe fn cpu_object_value(owner: *const u8) -> i32 {
    *(owner.add(0x14) as *const i32)
}

/// Returns the int field at offset 0x14 of the sub-object pointed to by the
/// pointer field at offset 0x1C.
pub unsafe fn nested_field_1c_14(owner: *const u8) -> i32 {
    let inner = std::ptr::read_unaligned(owner.add(0x1c) as *const *mut u8);
    *(inner.add(0x14) as *const i32)
}

/// Returns the address of the caller-supplied global as an int (the canon
/// body returns the address of one specific global; the global itself is a
/// caller-supplied token, per the address-seam convention).
pub fn global_address_as_int(global: *const u8) -> i32 {
    global as usize as i32
}

/// The packet handler signature stored in the handler cell: three pointer
/// arguments, no return value.
pub type PacketHandlerFn = unsafe fn(*mut u8, *mut u8, *mut u8);

/// A cell holding the currently installed packet handler.
#[repr(C)]
pub struct PacketHandlerCell {
    pub handler: Option<PacketHandlerFn>,
}

/// Stores the canonical packet handler into the handler cell.
pub fn install_packet_handler(cell: &mut PacketHandlerCell, handler: PacketHandlerFn) {
    cell.handler = Some(handler);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_reads() {
        unsafe {
            let mut buf = vec![0u8; 0x90];
            *(buf.as_mut_ptr().add(0x74) as *mut i32) = 7;
            assert_eq!(field_address_74(buf.as_mut_ptr()), buf.as_mut_ptr().add(0x74) as *mut i32);
            *(buf.as_mut_ptr().add(0x14) as *mut i32) = 9;
            assert_eq!(cpu_object_value(buf.as_ptr()), 9);
            let mut inner = vec![0u8; 0x18];
            *(inner.as_mut_ptr().add(0x14) as *mut i32) = 11;
            std::ptr::write_unaligned(buf.as_mut_ptr().add(0x1c) as *mut *mut u8, inner.as_mut_ptr());
            assert_eq!(nested_field_1c_14(buf.as_ptr()), 11);
            *(buf.as_mut_ptr().add(0x80) as *mut *mut u8) = inner.as_mut_ptr();
            assert_eq!(pointer_at_80(buf.as_ptr()), inner.as_mut_ptr());
        }
    }

    #[test]
    fn handler_install() {
        unsafe fn handler(_: *mut u8, _: *mut u8, _: *mut u8) {}
        let mut cell = PacketHandlerCell { handler: None };
        install_packet_handler(&mut cell, handler);
        assert!(cell.handler.is_some());
    }

    #[test]
    fn global_address_roundtrip() {
        let buf = vec![0u8; 4];
        assert_eq!(global_address_as_int(buf.as_ptr()), buf.as_ptr() as usize as i32);
    }
}
