//! Module group A: eight drafted functions from the 0x005a0000 staging file.
//! Hex addresses in comments are evidence pointers to the canon bodies.

// ---- 0x005a8440: form-derived class constructor -------------------------
// Trace: base/member construction runs first (seam), then the body sets the
// type byte at +0x04 to 0x49, calls the owner init routine, sets +0x7C to 0.
pub struct FormDerived {
    pub type_byte: u8, // +0x04
    pub tail: i32,     // +0x7C
}

pub fn construct_form_derived<S: FnMut()>(mut owner_init: S) -> FormDerived {
    let mut obj = FormDerived { type_byte: 0, tail: -1 };
    obj.type_byte = 0x49;
    owner_init();
    obj.tail = 0;
    obj
}

