//! A non-owning holder for a C string pointer, plus the token-reader
//! wrapper that feeds it.
//!
//! The holder is a single pointer-sized storage cell. It never copies,
//! allocates, or releases anything: assigning a C string stores the
//! pointer exactly as given, and the holder simply keeps that value
//! until it is overwritten. The stored value's lowest bit is a flag,
//! not part of the address: reading the C string back masks that bit
//! off, and copying from another holder stores the source's masked
//! pointer (so the flag never propagates through a copy). A freshly
//! created holder stores nothing — its C string is null.
//!
//! The pointer is carried as a raw pointer value and is never
//! dereferenced by this module; as in the original, keeping the
//! pointed-to bytes alive is the caller's responsibility.

use crate::token_reader::TokenReader;
use core::ptr;

/// A non-owning holder for one C string pointer, with a flag in the
/// stored value's lowest bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HkStringPtr {
    stored: *const u8,
}

impl Default for HkStringPtr {
    fn default() -> Self {
        Self::new()
    }
}

impl HkStringPtr {
    /// A holder storing nothing: its C string is null.
    pub fn new() -> Self {
        Self {
            stored: ptr::null(),
        }
    }

    /// The stored C string pointer, with the flag bit masked off.
    /// Null when nothing has been assigned.
    pub fn c_string(&self) -> *const u8 {
        (self.stored as usize & !1) as *const u8
    }

    /// Assign from a C string: store the pointer exactly as given and
    /// return this holder. No copy is made, nothing is allocated, and
    /// the previously stored value is simply replaced, never released.
    pub fn assign(&mut self, text: *const u8) -> &mut Self {
        self.stored = text;
        self
    }

    /// Copy-assign from another holder: store the source's C string
    /// pointer (already flag-masked by the read) and return this
    /// holder.
    pub fn assign_from(&mut self, other: &HkStringPtr) -> &mut Self {
        self.stored = other.c_string();
        self
    }
}

impl<'a> TokenReader<'a> {
    /// Read one token into a fresh local buffer and hand the buffer's
    /// data pointer to the target holder, then return this reader.
    /// The buffer is a local: it is created empty, filled by the token
    /// read, and gone again when this call returns — the target keeps
    /// only the pointer, exactly as the holder's non-owning assign
    /// implies.
    pub fn read_token_into(&mut self, target: &mut HkStringPtr) -> &mut Self {
        let mut buffer: Vec<u8> = Vec::new();
        self.read_token(&mut buffer);
        target.assign(buffer.as_ptr());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_holder_is_empty() {
        let holder = HkStringPtr::new();
        assert_eq!(holder.c_string(), ptr::null());
        let holder = HkStringPtr::default();
        assert_eq!(holder.c_string(), ptr::null());
    }

    #[test]
    fn assign_stores_the_exact_pointer() {
        let text = b"bone_name\0";
        let mut holder = HkStringPtr::new();
        holder.assign(text.as_ptr());
        // The store is exact; the read masks the flag bit, so the
        // pointer reads back modulo that bit (a byte-string literal
        // has alignment 1, so its address may itself carry the bit).
        assert_eq!(holder.c_string() as usize, text.as_ptr() as usize & !1);
    }

    #[test]
    fn assign_returns_the_holder_itself() {
        let text = b"abc\0";
        let mut holder = HkStringPtr::new();
        let returned = holder.assign(text.as_ptr()) as *mut HkStringPtr;
        assert_eq!(returned, &mut holder as *mut HkStringPtr);
        assert_eq!(holder.c_string(), text.as_ptr());
    }

    #[test]
    fn flag_bit_is_masked_on_read() {
        // A stored value whose lowest bit is set reads back with that
        // bit cleared; the flag itself stays in the stored value, so
        // the mask is a property of the read, not of the store.
        let text = b"flagged\0";
        let even = text.as_ptr() as usize & !1;
        let flagged = (even | 1) as *const u8;
        let mut holder = HkStringPtr::new();
        holder.assign(flagged);
        assert_eq!(holder.c_string() as usize, even);
    }

    #[test]
    fn copy_assign_stores_the_masked_pointer() {
        let text = b"source\0";
        let even = text.as_ptr() as usize & !1;
        let flagged = (even | 1) as *const u8;
        let mut source = HkStringPtr::new();
        source.assign(flagged);
        let mut target = HkStringPtr::new();
        target.assign_from(&source);
        // The copy carries the masked pointer, not the flagged value.
        assert_eq!(target.c_string() as usize, even);
        // And the source is unchanged by being copied from.
        assert_eq!(source.c_string() as usize, even);
    }

    #[test]
    fn reassign_replaces_the_stored_pointer() {
        let first = b"first\0";
        let second = b"second\0";
        let mut holder = HkStringPtr::new();
        holder.assign(first.as_ptr());
        assert_eq!(
            holder.c_string() as usize,
            first.as_ptr() as usize & !1
        );
        holder.assign(second.as_ptr());
        assert_eq!(
            holder.c_string() as usize,
            second.as_ptr() as usize & !1
        );
    }

    #[test]
    fn read_token_output_is_the_token_plus_nul() {
        // The buffer contents the wrapper dispatches: the token read
        // appends the token bytes followed by one NUL byte.
        let mut reader = TokenReader::new(b"  alpha beta");
        let mut out: Vec<u8> = Vec::new();
        reader.read_token(&mut out);
        assert_eq!(out, b"alpha\0");
    }

    #[test]
    fn read_token_into_dispatches_and_returns_the_reader() {
        let mut reader = TokenReader::new(b"  alpha beta");
        let mut target = HkStringPtr::new();
        assert_eq!(target.c_string(), ptr::null());
        // The call returns the reader itself, positioned after the
        // token it read: reading on through the returned reference
        // yields the next token.
        let mut out: Vec<u8> = Vec::new();
        reader
            .read_token_into(&mut target)
            .read_token(&mut out);
        assert_eq!(out, b"beta\0");
        // A real buffer pointer was dispatched into the target.
        assert_ne!(target.c_string(), ptr::null());
    }
}
